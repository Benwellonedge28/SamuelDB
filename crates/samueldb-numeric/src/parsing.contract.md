---
document_id: "SDB-DOC-DC0BF077DEB4CE316096"
title: "Rust contract: crates/samueldb-numeric/src/parsing.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 156
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/parsing.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/parsing.contract.md"
implementation_path: "crates/samueldb-numeric/src/parsing.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DC0BF077DEB4CE316096-813FFB0E44","REQ-DC0BF077DEB4CE316096-6D2BA34116","REQ-DC0BF077DEB4CE316096-R148-01","REQ-DC0BF077DEB4CE316096-R148-02","REQ-DC0BF077DEB4CE316096-R155-01","REQ-DC0BF077DEB4CE316096-R156-01"]
test_ids: ["TEST-DC0BF077DEB4CE316096-A2E94225D0","TEST-DC0BF077DEB4CE316096-1865E8E7DD","TEST-DC0BF077DEB4CE316096-7D0995E982","TEST-DC0BF077DEB4CE316096-R148-01","TEST-DC0BF077DEB4CE316096-R148-02","TEST-DC0BF077DEB4CE316096-R155-01","TEST-DC0BF077DEB4CE316096-R156-01"]
referenced_requirement_ids: ["F05","F06","F07","F44","P099"]
prior_document_sha256: "95b87b783a0e114a02e1feb53f0792e4cee83f55d3fdf6e54330eb4c827eff87"
source_revision: "Rev145"
coverage_status: "R156 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8c2fc501bf31d52335c7809bd27b59c309b2099c51d2addac0796144a7717a3a"
paired_requirement_tests: [{"requirement":"REQ-DC0BF077DEB4CE316096-R148-01","test":"TEST-DC0BF077DEB4CE316096-R148-01","status":"NotRun"},{"requirement":"REQ-DC0BF077DEB4CE316096-R148-02","test":"TEST-DC0BF077DEB4CE316096-R148-02","status":"NotRun"},{"requirement":"REQ-DC0BF077DEB4CE316096-R155-01","test":"TEST-DC0BF077DEB4CE316096-R155-01","status":"NotRun"},{"requirement":"REQ-DC0BF077DEB4CE316096-R156-01","test":"TEST-DC0BF077DEB4CE316096-R156-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-numeric/src/parsing.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/parsing.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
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

NUMTEXT1 takes an explicit Integer, Decimal or Rational type and one complete ASCII token, no whitespace. Integer atom is zero or optional minus and nonzero first digit followed by digits. Decimal is two atoms joined by lowercase e; Rational is two atoms joined by slash, denominator strictly positive. No plus, negative zero, leading zeros, Unicode digits or alternate exponent spelling. Reject noncanonical decimal coefficients divisible by ten (zero must be 0e0) and unreduced rationals. Preserve distinction from explicitly normalizing import. Truncated input or valid prefix with excess bytes is not a value; charge token, digit and limb work before accepting.

## Numeric façade, canonical text and expression boundaries (R082)

Separate canonical decoder from import normalizer. Reject invalid token tails before successful result publication; do not accept a prefix exact integer while ignoring later bytes. In canonical mode verify representation after checking lexical domain and resource budget; in explicitly admitted normalization mode normalize alternative spellings (including signed zero where accepted) without conflating null/missing or changing exact value.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-017](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-017), [M39-062](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-062), [M39-067](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-067), [M39-073](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-073), [M40-004](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-004).

Charge accepted ASCII digit input and projected limbs before retention; use strict or tolerant mode only where declared. Independent decimal fixture generators may produce 10,000 and 100,000 digit inputs within test budgets; demonstrate identical parsed values on duplicate equivalent qualified inputs, and reject invalid embedded characters as grammar errors. Numeric workloads are fixture sizes, never semantic limits.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ParseIntegerText takes exact authorized byte extent, declared lexical entry and grant. In the G1-V integer entry consume ASCII digits after optional adjacent minus and require EOF; when NUMTEXT1 is selected, use its separately qualified normal-form rules, never inherit import tolerances. Group or accumulate digits under charged limb growth, releasing scratch on late invalid byte. Fixture −00 normalizes only in a lexical entry that permits that shape, strict NUMTEXT1 refuses alternate zero, and Unicode numeral bytes cannot enter either via locale fallback.

## Paired interface R090 · A01

[Integration rule A01](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a01) · [Counterpart](../../../crates/samueldb-numeric/src/formatting.contract.md).

A01 ← crates/samueldb-numeric/src/formatting.contract.md. RestoreStrictText(fullToken,declaredType,NUMTEXT1,grant) validates complete type-selected grammar and canonical numeric invariants before returning owned value, independent of presentation metadata. Fixture 3e0 and 3/1 restore their own types; 3e0 under Rational, 30e-1 under Decimal and a valid prefix with extra bytes each reject rather than coerce or normalize.

## Implementation acceptance R094-MODEL-14

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

For NUMTEXT1 Rational payload 8/11 with declared Rational yields exact 8/11 after consuming all bytes; 16/22 rejects unreduced and 8/11 followed by space rejects trailing bytes. Preserve decoder strictness rather than accepting a valid token prefix as typed value. Scratch for a late GCD/grammar failure is released, and over-budget digit input is not diagnosed as invalid if content was not examined.

## End-to-end schedule R100-N01-3

[Implementation schedule N01](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n01) · [Step 1](../../../crates/samueldb-types/src/value.contract.md#end-to-end-schedule-r100-n01-1) · [Step 2](../../../crates/samueldb-numeric/src/formatting.contract.md#end-to-end-schedule-r100-n01-2). Documentary acceptance only; not executed.

N01 role 3/3 · Under exact declared NUMTEXT1 Decimal route, -37e4 restores (−37,4) after EOF and canonicality. Reject -370e3 despite mathematical equality, or -37e4 with an appended newline; do not call tolerant import or recover a prefix. Report distinct reservation/refusal and retain no parsed number for either rejected token.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For qualified NUMTEXT1 collect exact source bytes, requested type and observed result/stop category for R100-N01 token -37e4. Independently derive coefficient −37 and exponent 4, then validate separate refusals for canonical-equivalent -370e3 and accepted-prefix plus LF. Signoff requires zero retained validated values per refusal and original input untouched; parse success from a tolerant import route is not sufficient.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume exact byte extent, declared expected numeric domain, qualified lexical grammar and resource evidence. Validate envelope/ASCII grammar, reserve required magnitude growth, account for complete suffix/EOF and canonicality, then hand owned exact value to types/caller. Alternate tolerant-import behavior is a separate admitted route, not retry after strict refusal. Unknown grammar edition or insufficient bounded work cannot produce a prefix numeric identity.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

NUMTEXT1 strict complete canonical input can become an exact typed value; alternate grammatical representations such as leading zeros or an unreduced rational belong only to a separately admitted normalizing import, if qualified. Strict refusal leaves no numeric value and releases parse/magnitude scratch. If budget stops before lexical inspection, resource refusal is not evidence of malformed spelling; retry with qualified grant retains declared grammar and type.

## Master clause reconciliation R119 M10-017

[Pinned master clause M10-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L487-L487) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m10-017). Reviewed-partial; design only, runtime NotRun.

Treat strict tagged NUMTEXT1 parsing as inverse only within its explicitly selected type/domain. Integer 3, Decimal 3e0 and Rational 3/1 are not alternate spellings interchangeable in that profile; normalized semantic equality cannot justify accepted alternate syntax. Require exact end of token under grant and separate explicitly tolerant import from canonical parser; reject excess whitespace before typed admission, not as an ignored presentation detail.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later NUMTEXT1 strict exact lexical profile: first G1-V scalar support is not this separately qualified text route. Wrong typed grammar, noncanonical rational/decimal or incomplete EOF blocks parsed value rather than trying tolerant import or accepting prefix. Exit with exact full-token and canonicality/refusal evidence according to [308 numeric error and scale reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md); resource denial isn't proof of malformed unexamined input.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Numeric owns named exact lexical kernels with resource/error; pass explicit type/grammar choice and bounded bytes into caller interface. No direct SQL/SDL/encoding dependency to accept general language token, stream carrier or unqualified tolerant import. Malformed or unexamined suffix blocks exact parsed result, and unavailable grammar cannot use locale or host numeric conversion fallback.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-ASCII-INT, for the admitted exact integer lexical entry rather than NUMTEXT1: parse entire token -4294967297 with ASCII minus and digits, independent expected magnitude [1,1] and negative sign. Reject token with ASCII trailing space if the named entry does not admit whitespace, rather than accepting prefix. Keep target/profile and precise observed consumed extent, typed refusal and retained-value count; nothing here enables SQL/SDL parsers or tolerant import.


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
| Dependencies | L71: Build prerequisites and handoff R109 | Review section |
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
| Recovery | L77: Failure decisions R113 | Review section |
| Serialization | L99: literal candidate | Review context |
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
| REQ-DC0BF077DEB4CE316096-813FFB0E44 | 12 | requirement_group |
| REQ-DC0BF077DEB4CE316096-6D2BA34116 | 17 | requirement_group |
| TEST-DC0BF077DEB4CE316096-A2E94225D0 | 22 | evidence_group |
| TEST-DC0BF077DEB4CE316096-1865E8E7DD | 65 | evidence_group |
| TEST-DC0BF077DEB4CE316096-7D0995E982 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Caller-supplied bounded token bytes and explicitly named numeric lexical profile → exact normalized scalar or typed refusal, no language binding.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [bigint.contract.md](bigint.contract.md) · [sign.contract.md](sign.contract.md) · [formatting.contract.md](formatting.contract.md).

### Normative behaviour and paired verification

**REQ-DC0BF077DEB4CE316096-R148-01.** MUST consume the entire qualified input, validate ASCII digits and explicit sign grammar, and charge checked incremental magnitude growth. G1-V normalized constructor path and optional strict NUMTEXT1 are distinct; no locale fallback.

**TEST-DC0BF077DEB4CE316096-R148-01 (NotRun; verifies REQ-DC0BF077DEB4CE316096-R148-01).** NotRun: G1-V integer token -120003 accepted exactly, suffix -120003x refused with no value; Unicode full-width numeral bytes refused. In qualified NUMTEXT1 alternate zero -0 rejected instead of normalized.

**REQ-DC0BF077DEB4CE316096-R148-02.** MUST distinguish budget refusal before suffix inspection from proved lexical invalidity, and release only candidate scratch. An unqualified tolerant import cannot be substitute for strict parse.

**TEST-DC0BF077DEB4CE316096-R148-02 (NotRun; verifies REQ-DC0BF077DEB4CE316096-R148-02).** NotRun: token 91 followed by 500 ASCII digits and an invalid final symbol: with insufficient byte/limb grant return resource refusal without claiming invalid suffix; with grant examine suffix and refuse, no partial 91 or retained candidate.

### Applicability and open decisions

SQL/SDL syntax and external streaming/byte provenance belong to callers; numeric lexical parser does not authorize an input token or commit row.

**Open before D4:** Finalize lexical profile version table and exact charging of input bytes/digits, bounded error localization and runtime parser checks.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

### G1-V lexical fixture reconciliation
N01 negative-zero text denotes two ASCII octets 2D 30 (literal -0), constructing the unique zero. UTF-8 E2 88 92 30 is not ASCII minus. Consume entire token; no suffix value escapes. Broad digit grammar and separate import tolerances have not uniquely settled G1-V 00/-00; retain as explicit owner decision. NUMTEXT1 remains separately qualified and refuses alternate -0.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md).

**REQ-DC0BF077DEB4CE316096-R155-01.** MUST distinguish ASCII G1-V negative-zero input from Unicode minus and optional NUMTEXT1 grammar.

**TEST-DC0BF077DEB4CE316096-R155-01 (NotRun; verifies REQ-DC0BF077DEB4CE316096-R155-01).** ASCII 2D30 produces canonical 030100; E2889230 and 2D3020 refuse without value. Separately qualified NUMTEXT1 rejects 2D30; observe full-token consumption and scratch release (NotRun).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

### Approved G1-V strict Integer lexical profile
Scope: the first explicitly admitted volatile Integer text entry only. Supersede the unresolved leading-zero clause of R155 lexical fixture reconciliation, and any older wording implying leading-zero acceptance in this entry. REQ-DC0BF077DEB4CE316096-R155-01, its paired test and prior IDs retain their identity; the following defines its exact accepted language.

Grammar over the complete admitted immutable octet token, not locale characters:
- sign := empty or byte 2D; magnitude := byte 30 alone, or byte 31..39 followed by zero or more bytes 30..39.
- token := sign followed by magnitude, immediately followed by the authorized token end.
- ASCII 0 and -0 both produce sign zero and empty magnitude; nonzero results preserve their mathematical sign. Other leading-zero tokens (00, -00, 001, -001), plus, whitespace, Unicode minus/digits, empty/sign-only and all suffixes refuse InvalidValue if inspected and proved disallowed. NUMTEXT1 continues to refuse -0; tolerant normalization of alternate spellings is a distinct explicitly qualified import, never automatic retry.

After prior handle/scope/profile and cancel gates, obtain checked input span and reserve/charge actual lexical inspection by supplied owner grant. A complete lexical pass consumes each observed byte exactly once as lexical work, determines magnitude span and normalized sign, and rejects a proved invalid token without allocation of a mathematical result. It must not inspect an ungranted suffix; if work/input budget stops before required inspection, return ResourceExhausted, not an assumed lexical verdict. Then multiply-by-ten/add each ASCII digit under incremental checked limb growth/work reservations or equivalent independent proven bound; a second pass is charged arithmetic work rather than double counting retained input bytes. Output is owned only after complete consumption and normalization; on cancellation, resource failure or domain refusal release scratch, preserve operands and no partial value reaches caller. Token length is bounded by the actual authorized input extent, deadline and policy grants, not an arbitrary semantic integer digit cap. No new parser route, implicit conversion, numeric error code or public ABI invented.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [bigint.contract.md](bigint.contract.md).

**REQ-DC0BF077DEB4CE316096-R156-01.** MUST accept exactly the complete G1-V ASCII -?(0|[1-9][0-9]*) token language, with 0 and -0 canonical zero, and refuse alternate leading zeros without normalization fallback.

**TEST-DC0BF077DEB4CE316096-R156-01 (NotRun; verifies REQ-DC0BF077DEB4CE316096-R156-01).** NotRun: independently classify byte tokens 30 and 2D30 as Integer zero; 3030, 2D3030, 303031, 2D303031, 2B31, 2D, 31 20, E2889231 and empty extent as InvalidValue. 2D313030 yields -100. Supply 31 then a hundred digits and bad suffix; under a grant stopping before that suffix return ResourceExhausted, no numeric prefix; with adequate grant reject InvalidValue. Optional NUMTEXT1 -0 remains rejected. Prior N01 ASCII/Unicode pair remains the corresponding existing golden, not a new runtime result.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.
