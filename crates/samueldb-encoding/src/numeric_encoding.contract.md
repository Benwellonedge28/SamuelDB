---
document_id: "SDB-DOC-E943956CB73E1254E32C"
title: "Rust contract: crates/samueldb-encoding/src/numeric_encoding.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-encoding/src/numeric_encoding.rs"
contract_level: 4
design_path: "crates/samueldb-encoding/src/numeric_encoding.contract.md"
implementation_path: "crates/samueldb-encoding/src/numeric_encoding.rs"
parent_contract: "docs/implementation/crates/encoding.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E943956CB73E1254E32C-813FFB0E44","REQ-E943956CB73E1254E32C-6D2BA34116","REQ-E943956CB73E1254E32C-R148-01","REQ-E943956CB73E1254E32C-R148-02","REQ-E943956CB73E1254E32C-R161-01","REQ-E943956CB73E1254E32C-R196-01","REQ-E943956CB73E1254E32C-R229-01","REQ-E943956CB73E1254E32C-R230-01","REQ-E943956CB73E1254E32C-R235-01"]
test_ids: ["TEST-E943956CB73E1254E32C-A2E94225D0","TEST-E943956CB73E1254E32C-1865E8E7DD","TEST-E943956CB73E1254E32C-7D0995E982","TEST-E943956CB73E1254E32C-R148-01","TEST-E943956CB73E1254E32C-R148-02","TEST-E943956CB73E1254E32C-R161-01","TEST-E943956CB73E1254E32C-R196-01","TEST-E943956CB73E1254E32C-R229-01","TEST-E943956CB73E1254E32C-R230-01","TEST-E943956CB73E1254E32C-R235-01"]
referenced_requirement_ids: ["F08","F09","F61","F64","P099"]
prior_document_sha256: "08b31d17f371c7fd26aea07945aa5cfa0333ebea914d581df76b072e5bbd72f6"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a3b34e5bfa79579ba5b52f029c526ea759238675df2263ce9b475f5388eaac55"
paired_requirement_tests: [{"requirement":"REQ-E943956CB73E1254E32C-R148-01","test":"TEST-E943956CB73E1254E32C-R148-01","status":"NotRun"},{"requirement":"REQ-E943956CB73E1254E32C-R148-02","test":"TEST-E943956CB73E1254E32C-R148-02","status":"NotRun"},{"requirement":"REQ-E943956CB73E1254E32C-R161-01","test":"TEST-E943956CB73E1254E32C-R161-01","status":"NotRun"},{"requirement":"REQ-E943956CB73E1254E32C-R196-01","test":"TEST-E943956CB73E1254E32C-R196-01","status":"NotRun"},{"requirement":"REQ-E943956CB73E1254E32C-R229-01","test":"TEST-E943956CB73E1254E32C-R229-01","status":"NotRun"},{"requirement":"REQ-E943956CB73E1254E32C-R230-01","test":"TEST-E943956CB73E1254E32C-R230-01","status":"NotRun"},{"requirement":"REQ-E943956CB73E1254E32C-R235-01","test":"TEST-E943956CB73E1254E32C-R235-01","status":"NotRun"}]
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified."}
---

# Rust contract: crates/samueldb-encoding/src/numeric_encoding.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-encoding/src/numeric_encoding.rs` · **Owner:** [encoding authority](../../../docs/implementation/crates/encoding.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F09](../../../docs/implementation/features/F09.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Canonical integer, decimal or rational values yield CV1 03, 04 or 05 bodies independent of internal limb representation.

This file operates inside the encoding boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use minimal big-endian signed magnitudes and nested exact integer frames, enforcing normalized decimal or reduced rational semantics on decode.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Redundant sign/magnitude, a reducible rational or out-of-bounds payload rejects under strict codec.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Encode -256 as 03 03 02 01 00 and reject a redundant leading magnitude zero.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V canonical checked bytes (R060)

Each value has one tag, minimal unsigned LEB128 length, exact body and whole-frame consumption. Decimal and Rational require two complete integer frames; minimal magnitude/sign rules apply recursively. The strict validator rejects denominator not positive/reduced, decimal trailing coefficient factors and alternate zero. Never serialize native limbs or restore presentation scale from bytes. Use tag/length truth witnesses independent of engine: Integer −256 = `03 03 02 01 00`; Decimal 12.3450 value = `04 09 03 03 01 30 39 03 02 02 03`; Rational −3/4 = `05 08 03 02 02 03 03 02 01 04`. Negative: `05 08 03 02 01 02 03 02 01 04` (2/4); `04 07 03 01 00 03 02 01 01` (zero coefficient, exponent 1).

## Canonical codec admission and publication (R081)

Validate numeric frames structurally before budgeted semantic checks; require nonzero coefficient not divisible by ten for decimals and positive reduced denominator for rationals. For Decimal(0), the only exponent is canonical Integer(0); for Rational(0), denominator must be canonical Integer(1). Fixture: 04 06 03 01 00 03 01 00 and 05 07 03 01 00 03 02 01 01 pass as their exact zero types; replace either second value by canonical Integer(2) and reject rather than normalizing.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-016](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-016), [M10-038](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-038), [M10-067](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-067), [M11-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-006), [M40-014](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-014).

Encode Integer from normalized signed minimal big-endian magnitude with unique zero; Decimal and Rational use exact nested Integer frames. Distinguish mathematically equal values across directional typed tags, and reject reducible Rational frames in strict decode. Fixture Integer −256 encodes 03 03 02 01 00 on either host endianness; an alternative redundant leading magnitude byte cannot round-trip as accepted.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

DecodeIntegerBody takes exact tag-03 payload, body boundary and grant; require sign octet and unique zero or signed minimal magnitude, then pack big-endian octets into little-endian limbs with explicit portable shifts. DecodeDecimal/Rational consumes two complete nested tag-03 frames in the same bounded body before checking arithmetic invariants. Fixture 03 03 02 01 00 yields −256; 03 03 01 00 01 refuses the leading-zero magnitude instead of normalizing.

## Paired interface R089 · N01

[Integration rule N01](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n01) · [Counterpart](../../../crates/samueldb-numeric/src/bigrational.contract.md).

N01 ← crates/samueldb-numeric/src/bigrational.contract.md. ReadRationalFrame(bytes,profile,grant) requires two complete canonical Integer children and verifies d>0, gcd(abs(n),d)=1 and denominator exactly 1 when the numerator is zero, before constructing typed output. It cannot use the normalizing constructor as proof that the received bytes were canonical. Fixture a frame with (−2,−4) refuses even though N01 constructor legitimately yields 1/2; a GCD budget refusal emits no accepted typed value.

## Implementation acceptance R094-MODEL-17

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

CV1 Rational −5/4 is 05 08 03 02 02 05 03 02 01 04 and decodes only after both children validate and reduced positive denominator is proved. Replacing child bytes with numerator −10 and denominator 8 retains the same mathematical ratio but is noncanonical and refuses strict decode; budget exhaustion during GCD is not a normalized success.

## End-to-end schedule R098-N01-3

[Implementation schedule N01](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n01) · [Step 1](../../../crates/samueldb-numeric/src/bigint.contract.md#end-to-end-schedule-r098-n01-1) · [Step 2](../../../crates/samueldb-types/src/scalar.contract.md#end-to-end-schedule-r098-n01-2). Documentary acceptance only; not executed.

N01 role 3/3 · Encode qualified I-N01 complete CV1 Integer as 03 06 01 01 00 00 00 01 using exact minimal big-endian bytes. Reject short sink or alternative leading-zero magnitude; successful readback must restore the three-role frozen Integer identity, not unevaluated text. The premature output at either operator or encode seam cannot supply a typed result or transaction evidence.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Record full exact R098-N01 frame 03 06 01 01 00 00 00 01 and independently derive minimal big-endian magnitude for 4294967297 rather than using encoder output as the oracle. Verify decoded typed Integer identity and bounded consumed span. An alternate sign/magnitude or leading zero that decodes to the same number, or a retained prefix on truncated input, blocks strict CV1 signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Use canonical numeric values plus the explicitly admitted CV1 tag/profile. On encode derive signed minimal payload from mathematical value rather than internal limbs; on strict decode verify canonical original sign, exact child spans and reduced/normalized semantics with numeric authority before typed transfer. If validating normalization/GCD cannot be afforded, refuse unverified bytes rather than calling the tolerant constructor and returning repaired identity.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A canonical Rational frame with positive reduced denominator and exact child consumption can transfer typed value; reducible fraction or redundant magnitude bytes are invalid strict input even if constructor can normalize. GCD/resource refusal means canonicality unproved, not a repaired valid frame. Release staged children without typed output and retry complete qualified bytes, or explicitly use admitted normalizing import under a different operation.

## Master clause reconciliation R117 M11-019

[Pinned master clause M11-019](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L599-L599) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m11-019). Reviewed-partial; design only, runtime NotRun.

Cross-target Integer canonicality is checked at CV1 payload-to-limb boundary, not by comparing host memory. Use a fixture spanning a leading partial limb, e.g. positive 0x0102030405 has CV1 03 06 01 01 02 03 04 05 and little-endian u32 limbs [0x02030405,0x01]. A second host must agree on canonical bytes and exact value even if its loaded representation differs; a padded leading 00 magnitude or native byte dump fails strict decoding.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required: exact Integer/Decimal/Rational encodings are part of the narrow supported typed harness. Unproved sign/magnitude, canonical Decimal normalization, or rational denominator/GCD checks block that scoped operation rather than accepting repaired input. Exit with independent minimal-byte vectors, nested bounds and authorization/budget refusal under [g1v resources errors and cv1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md); no persistence-format qualification follows from these value bytes.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Numeric dependency provides exact values and authorized arithmetic checks such as GCD; encoding owns CV1 tag/sign/magnitude framing, not a second arithmetic implementation or type registry. Wire representation is explicit independently of kernel limb bytes. Without canonical source/strict semantic proof, release no frame/value, and do not use alternate storage codec or normalize malformed received bytes to preserve purported identity.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-RAT-FRAME: independently derive 05 08 03 02 02 03 03 02 01 07 for typed Rational −3/7 (two four-octet Integer frames). Observe complete framed bytes and normalized decoded rational identity. Feeding corresponding nonreduced −6/14 must refuse even if outer span is structurally sound; a false reduction-to-success or retained partial child value blocks qualification.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-004

**Extreme decimal without expansion.**

- **Input and exact expected result:** Under admitted exact CV1 Decimal use coefficient 7 and exponent 2^128, represented as two complete typed Integer frames inside tag 04. Expected exact pair remains (7,2^128) and short encoded tuple rather than constructing 7 times a power-of-ten digit buffer.
- **Scope, failure and reviewer evidence:** Capture independent normalized pair and consumed bytes, bounded charged work and refused expansion if requested elsewhere. CV1 framing does not promise ability to materialize all decimal digits; decimal keys still unsupported in D1C.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-PRI-004 · Primitive Decimal](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-004)
- [TYPE-PRI-005 · Primitive Rational](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-005)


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
| Scalability | L45: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R114 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-encoding/src/numeric_encoding.rs | Review section |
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
| REQ-E943956CB73E1254E32C-813FFB0E44 | 12 | requirement_group |
| REQ-E943956CB73E1254E32C-6D2BA34116 | 17 | requirement_group |
| TEST-E943956CB73E1254E32C-A2E94225D0 | 22 | evidence_group |
| TEST-E943956CB73E1254E32C-1865E8E7DD | 65 | evidence_group |
| TEST-E943956CB73E1254E32C-7D0995E982 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Canonical owning numeric values or exact validated tag-03/04/05 bytes + live bounded numeric work grant → CV1 signed-magnitude/nested Integer representation independent of internal limbs. Numeric owner proves arithmetic canonicality; encoding frames.

Controlling and related design paths: [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [numeric.md](../../../docs/implementation/crates/numeric.md) · [canonical.contract.md](canonical.contract.md) · [decoder.contract.md](decoder.contract.md).

### Normative behaviour and paired verification

**REQ-E943956CB73E1254E32C-R148-01.** MUST encode unique Integer zero as sign 00 without magnitude, nonzero sign 01 or 02 with nonempty minimal big-endian magnitude, portable across internal limb layouts. Strict decode refuses alternate sign/magnitude, no silent normalization, and does not bound mathematical integer precision by limb/physical frame representation.

**TEST-E943956CB73E1254E32C-R148-01 (NotRun; verifies REQ-E943956CB73E1254E32C-R148-01).** Golden Integer(-256) 03 03 02 01 00 and positive 256 03 03 01 01 00. Reject 03 03 01 00 01 (redundant leading magnitude zero), 03 01 02 (negative empty), 03 02 00 00 (alternate zero); never return numeric default or truncated magnitude.

**REQ-E943956CB73E1254E32C-R148-02.** MUST consume exactly two complete nested Integer frames within 04/05 payload. Decimal nonzero coefficient not divisible by ten, Decimal zero exponent zero; Rational strictly positive denominator, GCD one, Rational zero denominator one. If grant insufficient for canonicality proof, refuse resources rather than use normalization repair.

**TEST-E943956CB73E1254E32C-R148-02 (NotRun; verifies REQ-E943956CB73E1254E32C-R148-02).** Golden Decimal zero 04 06 03 01 00 03 01 00 and Rational zero 05 07 03 01 00 03 02 01 01. Replace exponent/denominator with Integer(2) and adjusted payload length: reject. Reducible Rational(2/4) 05 08 03 02 01 02 03 02 01 04 and Decimal(10,-1) 04 08 03 02 01 0A 03 02 02 01 reject in strict mode; forced GCD resource refusal yields no canonical proof.

### Applicability and open decisions

CV1 separate from arithmetic, display scale metadata, type comparator and larger-value chunking. No Float/interval/complex tag allocation or automatic extension route; those profiles remain unqualified.

**Open before D4:** Independent exact bytes and arithmetic oracle plus budgeted GCD/normalization proof and target limb portability tests remain NotRun.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

G1-V checked exact values remain identical when embedded in admitted D1C rows. Allocation counter bytes are metadata and never undergo sign/magnitude conversion; borrowing source bytes is separate from materializing a checked numeric owner.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [bigint.contract.md](../../samueldb-numeric/src/bigint.contract.md).

**REQ-E943956CB73E1254E32C-R161-01.** Numeric codec MUST not recognize a 16-byte candidate allocator cursor as a CV1 Integer or allocate a result before bounds/canonicality and resource grants.

**TEST-E943956CB73E1254E32C-R161-01 (NotRun; verifies REQ-E943956CB73E1254E32C-R161-01).** NotRun: Embed original exact Decimal zero bytes in an admitted row, then provide its place only the 16-byte metadata H=1 fragment. First keeps established CV1 value; second is invalid, no numeric zero or inferred legacy profile.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

Only canonical CV1 tag03 nonnegative bounded metadata Integer reader/writer active in this helper: zero sign 00 with no magnitude; sign01 requires minimal big-endian magnitude nonzero first byte, exact magnitude fit u32 via checked multiply-add; negative sign or alternate zero invalid in selected metadata profile. Wider CV1 numeric or arbitrary precision value route not admitted by this helper (no Numeric direct dependency). A valid metadata UInt u32 is further constrained to u8 major by Protocol-owned schema, not Encoding. Encode zero 03 01 00; positive 1024 03 03 01 04 00; no host-float conversion.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [decoder.contract.md](decoder.contract.md) · [encoder.contract.md](encoder.contract.md) · [composite_encoding.contract.md](composite_encoding.contract.md) · [validation.contract.md](validation.contract.md) · [canonical.contract.md](canonical.contract.md) · [numeric_encoding.contract.md](numeric_encoding.contract.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md).

**REQ-E943956CB73E1254E32C-R196-01.** Bounded metadata Integer helper MUST validate canonical nonnegative tag03 without coercion or narrowing overflow.

**TEST-E943956CB73E1254E32C-R196-01 (NotRun; verifies REQ-E943956CB73E1254E32C-R196-01).** HC0-03: 03 02 00 00 and negative sign invalid, 2^32 fails range before Protocol view; 1024 exact tag03 bytes.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev229 — selected typed durable value bridge

**REQ-E943956CB73E1254E32C-R229-01.** Use the one canonical Integer/Decimal/Rational minimal writer with checked callback before limb copies and around pair children. Preserve original Native Numeric owner representation, exact canonical signs and minimal magnitude, checked work and measured complete output; no new precision domain, rounding or arbitrary digit cap. Legacy synchronous caller retains previous bytes via no-op checkpoint.

**TEST-E943956CB73E1254E32C-R229-01 (NotRun in design; verifies REQ-E943956CB73E1254E32C-R229-01).** Verify exact wide signed values and prior numeric fixtures, independent mid-payload cancellation control in shared scalar writer, no complete new output returned on refusal. Actual scoped local evidence in separate register. No production qualification.


## R230 selected typed receive and retained settlement

The canonical Integer receive path MUST check cancellation before reading numeric body, during conversion per native limb and after conversion. A refused in-progress converted magnitude MUST be explicitly disposed. When the second child of a Decimal/Rational pair refuses, including a cancelled receive, the first retained child MUST be explicitly settled before returning refusal. Existing synchronous G1-V continues using the same receive logic with its no-op checkpoint; Numeric owns canonical construction and normalization, never a normalization repair of received wire. Cancellation within Numeric-owned arithmetic (e.g. gcd validation) is not claimed; the selected scalar caller checks again after the owner returns.

Acceptance: deterministic injected failure at each of nine pair checkpoints spans two native limbs per child and late cancellation after first child retention. Assert no residual retained accounting after each failure, not just when all grants drop. Verify malformed second child, all prior exact vectors and unchanged G1-V behavior.

REQ-E943956CB73E1254E32C-R230-01 / TEST-E943956CB73E1254E32C-R230-01 — runtime observation remains separate from this contract.


## R235 actual selected local owner integration

Selected metadata UInt uses strict CV1 sign zero/minimal unsigned big-endian magnitude, bounded to u32 for this approved structural role only. Negative sign, leading zero, empty or out-of-role width refuses; exact zero one-byte payload. Shared baseline arbitrary Integer/Decimal/Rational codecs remain excluded from Hello, unchanged elsewhere. Independent u32 max and malformed sign/width tests.

REQ-E943956CB73E1254E32C-R235-01 / TEST-E943956CB73E1254E32C-R235-01 — runtime observation remains separate from this contract.
