---
document_id: "SDB-DOC-8BDD32F23419A8F38E85"
title: "Rust contract: crates/samueldb-numeric/src/formatting.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 158
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/formatting.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/formatting.contract.md"
implementation_path: "crates/samueldb-numeric/src/formatting.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8BDD32F23419A8F38E85-813FFB0E44","REQ-8BDD32F23419A8F38E85-6D2BA34116","REQ-8BDD32F23419A8F38E85-R148-01","REQ-8BDD32F23419A8F38E85-R148-02"]
test_ids: ["TEST-8BDD32F23419A8F38E85-A2E94225D0","TEST-8BDD32F23419A8F38E85-880BE89DB8","TEST-8BDD32F23419A8F38E85-E7C1DD2897","TEST-8BDD32F23419A8F38E85-R148-01","TEST-8BDD32F23419A8F38E85-R148-02"]
referenced_requirement_ids: ["F05","F06","F07","F44","P099"]
prior_document_sha256: "8e7f16d224bdc7c3f75080bae2f5555c7944d5aa515dcb8f2b19c9618039ce33"
source_revision: "Rev145"
coverage_status: "R158 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2c69d02f76d4bcd49b8ac38405c1325f98f6471a212319131fb8d9cc47e4cce2"
paired_requirement_tests: [{"requirement":"REQ-8BDD32F23419A8F38E85-R148-01","test":"TEST-8BDD32F23419A8F38E85-R148-01","status":"NotRun"},{"requirement":"REQ-8BDD32F23419A8F38E85-R148-02","test":"TEST-8BDD32F23419A8F38E85-R148-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-numeric/src/formatting.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/formatting.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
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

Emit the inverse NUMTEXT1 grammar with no locale or grouping; do not allocate powers merely to print exponent notation. Keep logical type in the envelope: 3, 3e0 and 3/1 round-trip as distinct typed values. Count and reserve output, then stage complete result before success; a sink lacking staged publication is not qualified for this API.

## Numeric façade, canonical text and expression boundaries (R082)

Canonical exact text uses the qualified descriptor and can retain a large decimal exponent in its named canonical grammar without expanding zeros. Display-scale presentation is a different bounded request. On width/resource refusal return no seemingly valid truncated numeric token, and ensure parse(format(v)) preserves exact value for every admitted canonical value under sufficient resources.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M39-063](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-063), [M39-071](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-071).

Emit invariant digits and sign from exact magnitude; normalized decimal format reconstructs arithmetic exponent but not absent display scale. Check complete output reservation or an explicitly negotiated stream before emitting success. Fixture parse(format(n)) round-trips across limb boundaries, and a single missing output byte does not authorize successful partial formatting.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

FormatIntegerText takes canonical Integer, authorized numeric-text profile and sink grant. Determine exact sign and digit length before complete-buffer success; produce invariant ASCII most significant digits first, padding interior base-10^9 groups to nine digits when that algorithm is used. Fixture 1000000002 emits those ten digits (not 12); missing final-byte capacity refuses full output and cannot substitute empty Text.

## Paired interface R090 · A01

[Integration rule A01](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a01) · [Counterpart](../../../crates/samueldb-numeric/src/parsing.contract.md).

A01 → crates/samueldb-numeric/src/parsing.contract.md. FormatStrictText(canonicalValue,type,NUMTEXT1,outputGrant) validates exact type and reserve, emits its inverse canonical token without normalizing through an untyped decimal or locale, and returns only completed bytes with type context. Fixture Decimal coefficient 3/exponent 0 emits 3e0, Rational 3/1 emits 3/1; a short output grant cannot yield a trailing-prefix success.

## Paired interface R093 · N08

[Integration rule N08](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n08) · [Counterpart](../../../crates/samueldb-numeric/src/digit_count.contract.md).

N08 ← crates/samueldb-numeric/src/digit_count.contract.md. ReserveCanonicalIntegerText consumes exact digit count pinned to the same immutable magnitude, accounts separately for minus and destination grant, then emits complete owned output. Fixture −1000 has four magnitude digits but needs five bytes, and canonical zero is exactly '0'. A four-byte reservation for −1000 refuses success rather than publishing '1000' or a truncated prefix.

## Implementation acceptance R094-MODEL-13

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

For NUMTEXT1 exact Decimal (−31,−12), input type and context must yield complete ASCII -31e-12 (7 bytes) without allocating numeric powers. Fixture six-byte output grant refuses with no accepted prefix and no completed retained output. Quantity scale metadata cannot change those token bytes under the strict profile.

## End-to-end schedule R100-N01-2

[Implementation schedule N01](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n01) · [Step 1](../../../crates/samueldb-types/src/value.contract.md#end-to-end-schedule-r100-n01-1) · [Step 3](../../../crates/samueldb-numeric/src/parsing.contract.md#end-to-end-schedule-r100-n01-3). Documentary acceptance only; not executed.

N01 role 2/3 · With N01 Decimal type preserved, emit exactly ASCII -37e4 (five bytes) from frozen coefficient/exponent; first reserve full output, then transfer only on completion. Inject four-byte grant or cancel after writing prefix to private staging: no complete encoded token and no partial owned value; original number remains unchanged.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Record exact NUMTEXT1 emitted bytes for R100-N01 Decimal(−37,4), independently expected ASCII -37e4 length 5. Capture output reservation and completed transfer; a four-byte capacity is refusal before any successful token is exposed even if internal staging contains a prefix. Locale output, optional display scale changing canonical bytes, or a valid-looking partial token treated as complete blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Take canonical typed operand, explicit applicable text profile and granted output route; derive exact sign/digit extent with checked counting before composing the immutable token. Transfer only complete bytes to the allowed caller and keep format/display qualification separate from data identity. No dependency on codec internals, ambient locale or destination database; incomplete sink qualification cannot yield a valid-looking prefix as successful owned output.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Under NUMTEXT1 a complete reserved token can transfer to output; destination one byte short or canceled after only coefficient digits does not produce a successful token or alternate type. Release untransferred private buffer, not caller’s retained operand. Retry with new qualified full-output grant and same requested text profile, not a shorter locale-dependent formatting scheme or borrowed prefix.

## Master clause reconciliation R117 M10-026

[Pinned master clause M10-026](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L501-L501) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m10-026). Reviewed-partial; design only, runtime NotRun.

Run canonical text and significant trailing-zero rendering as separate operations. Under admitted display metadata, normalized (1,1) may render as 10.00 for explicitly supplied scale 2, but NUMTEXT1 uses 1e1 and D1C does not reconstruct a durable display scale from CV1. Validate authorization, display policy and full resulting output size before transferring rendered text; on unavailable presentation text, keep source Decimal and return no partial display or invented scale.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later NUMTEXT1 exact numeric text role: typed first G1-V value/codec support does not prove this strict lexical profile. Missing exact output extent or qualification blocks the route; refuse instead of using locale/default text or emitting a partial successful token. Exit with inverse parsing/format bytes for each admitted type and unsupported/resource/negative input controls in [ numeric error and scale reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md).

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Numeric/resource/error own invariant exact token generation and checked output budget; admitted lexical profile is a scoped input, not license to call encoding or SQL adapters. The semantic caller selects typed profile/locale-independent format and receives staged complete text; packaging and any typed row effect stay with later layers. Missing qualified sink/extent refuses without using a partial token or transferring formatting work to an external runtime.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-NUMTEXT-EXP: under separately admitted NUMTEXT1, canonical Decimal pair (7,−1000000000) yields the exact ASCII token 7e-1000000000, thirteen bytes, without expanding a power of ten. Retain independent literal-vector and observed output-byte ledger; a twelve-byte grant refuses complete token and transfers no retained ownership. This evidence does not qualify JSON-number conversion, display scale retention or streaming partial success.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L33: literal candidate | Review context |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L83: Failure decisions R115 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-numeric/src/formatting.rs | Review section |
| Compatibility | L95: Release qualification relevance R123 | Review section |
| Observability | L71: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8BDD32F23419A8F38E85-813FFB0E44 | 12 | requirement_group |
| REQ-8BDD32F23419A8F38E85-6D2BA34116 | 17 | requirement_group |
| TEST-8BDD32F23419A8F38E85-A2E94225D0 | 22 | evidence_group |
| TEST-8BDD32F23419A8F38E85-880BE89DB8 | 71 | evidence_group |
| TEST-8BDD32F23419A8F38E85-E7C1DD2897 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Exact normalized stored numeric value, authorized text profile and scoped output hold → complete invariant token, or typed refusal.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [digit_count.contract.md](digit_count.contract.md) · [parsing.contract.md](parsing.contract.md) · [bigdecimal.contract.md](bigdecimal.contract.md).

### Normative behaviour and paired verification

**REQ-8BDD32F23419A8F38E85-R148-01.** MUST derive exact output extent before whole-token success; ASCII decimal digits and sign are locale-independent. Emit internal zero groups with correct padding, use only declared profile, and never infer display scale from normalized Decimal.

**TEST-8BDD32F23419A8F38E85-R148-01 (NotRun; verifies REQ-8BDD32F23419A8F38E85-R148-01).** NotRun: format Integer -2000000000000000003 to exactly that signed ASCII token; optional matching parser round-trips value. Formatting normalized Decimal (12,-1) must not infer historical display 1.200 from value alone.

**REQ-8BDD32F23419A8F38E85-R148-02.** MUST require sufficient bytes for complete transfer of the chosen token and preserve operand on failure; cancellation or short sink cannot be replaced by a prefix, empty token or lossy locale format.

**TEST-8BDD32F23419A8F38E85-R148-02 (NotRun; verifies REQ-8BDD32F23419A8F38E85-R148-02).** NotRun: format -120 requiring four bytes under a three-byte complete-token grant; refusal with no token transfer, all owned temporary buffer retired; four-byte grant returns exactly -120.

### Applicability and open decisions

Text formatting is not CV1 byte encoding, schema presentation metadata or external transport; caller owns sink and scoped disclosure.

**Open before D4:** Exact NUMTEXT1 profile format for all supported scalar shapes and target allocator/work proof require independently run cases.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

G1-V first-cell module presence allows only bounded invariant digit work needed by the exact numeric kernels; no full NUMTEXT1 presentation API or automatic locale conversion is enabled by build. Internal coefficient digit helper uses the exact 10^9 groups from digit_count; most significant group emits unpadded digits, subsequent groups are padded to exactly nine positions including zero groups. If a signed Integer token is selected under a separately qualified formatting entry, negative emits ASCII minus, zero exactly '0', and entire token grant must cover sign and digits before public transfer. Do not infer original display scale, emit huge exponent-expanded Decimal merely for comparison or introduce a new public formatting role. Charge all caller-authorized rendered work/capacity, no successful prefix on short grant.

Controlling design references: [digit_count.contract.md](digit_count.contract.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [parsing.contract.md](parsing.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.
