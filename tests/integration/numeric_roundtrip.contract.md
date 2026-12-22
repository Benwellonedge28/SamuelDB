---
document_id: "SDB-DOC-BC8F8128E8C2E3C1657A"
title: "Rust contract: tests/integration/numeric_roundtrip.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 160
status: "draft"
implementation_status: "not-started"
component: "tests/integration/numeric_roundtrip.rs"
contract_level: 5
design_path: "tests/integration/numeric_roundtrip.contract.md"
implementation_path: "tests/integration/numeric_roundtrip.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BC8F8128E8C2E3C1657A-9E73E878F3","REQ-BC8F8128E8C2E3C1657A-53D0C7ED15","REQ-BC8F8128E8C2E3C1657A-R148-01","REQ-BC8F8128E8C2E3C1657A-R148-02","REQ-BC8F8128E8C2E3C1657A-R155-01","REQ-BC8F8128E8C2E3C1657A-R158-01","REQ-BC8F8128E8C2E3C1657A-R160-01"]
test_ids: ["TEST-BC8F8128E8C2E3C1657A-2B1D6194EB","TEST-BC8F8128E8C2E3C1657A-1865E8E7DD","TEST-BC8F8128E8C2E3C1657A-7D0995E982","TEST-BC8F8128E8C2E3C1657A-R148-01","TEST-BC8F8128E8C2E3C1657A-R148-02","TEST-BC8F8128E8C2E3C1657A-R155-01","TEST-BC8F8128E8C2E3C1657A-R158-01","TEST-BC8F8128E8C2E3C1657A-R160-01"]
referenced_requirement_ids: ["F05","F06","F07","F08","F61","P099"]
prior_document_sha256: "57e2674435d35ec8f4e35c0aa2ff04d35561372255d2805c8967eb435c95b298"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a62a1b529c417de29e21b84669687dbeb42ccaf171b687a944ded47c1a85117e"
paired_requirement_tests: [{"requirement":"REQ-BC8F8128E8C2E3C1657A-R148-01","test":"TEST-BC8F8128E8C2E3C1657A-R148-01","status":"NotRun"},{"requirement":"REQ-BC8F8128E8C2E3C1657A-R148-02","test":"TEST-BC8F8128E8C2E3C1657A-R148-02","status":"NotRun"},{"requirement":"REQ-BC8F8128E8C2E3C1657A-R155-01","test":"TEST-BC8F8128E8C2E3C1657A-R155-01","status":"NotRun"},{"requirement":"REQ-BC8F8128E8C2E3C1657A-R158-01","test":"TEST-BC8F8128E8C2E3C1657A-R158-01","status":"NotRun"},{"requirement":"REQ-BC8F8128E8C2E3C1657A-R160-01","test":"TEST-BC8F8128E8C2E3C1657A-R160-01","status":"NotRun"}]
---

# Rust contract: tests/integration/numeric_roundtrip.rs

**G1-V seam:** G1-V runs the checked N01–N10 vectors and budget/rejection cases with independent expected results. This suite is not evidence of physical durability. [Profile contract](../../docs/implementation/88-g1v-acceptance-and-release-order.md).

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/integration/numeric_roundtrip.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F05](../../docs/implementation/features/F05.md), [F06](../../docs/implementation/features/F06.md), [F07](../../docs/implementation/features/F07.md), [F08](../../docs/implementation/features/F08.md), [F61](../../docs/implementation/features/F61.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Exact numeric parsing/codec/driver comparison: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Large integer, fraction 1/3 and decimal preserving declared scale; rejected unsupported conversion stays exact.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Independent boundary fixtures (R080)

Verify that 9007199254740992 and 9007199254740993 remain distinct after full canonical round trips. Exact 1/3 must not return a rounded decimal result. A connector with no exact carrier must refuse rather than successfully return float64.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M40-001](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m40-001), [M33-005](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m33-005), [M39-022](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-022).

Run deterministic typed-profile evidence with independent exact oracle and complete failure matrix, including zero canonicalization, sign, positive/negative scale, buffer refusal and unchanged caller-owned values. Compare both supported directions and canonical bytes only when the profile admits them. Fixture encode and parse Integer −256 yields 03 03 02 01 00 in CV1; negative-zero alternate bytes and over-budget output do not produce successful round-trip claims.

Fixture includes exact integer 9007199254740993, rational 1/3 and an admitted scale-bearing decimal. Compare accepted round-trips independently by mathematical value, type identity and descriptor semantics, not by rendering alone. Unsupported finite-decimal conversion of 1/3 must not return a rounded success; proof scope excludes implicit coercions and unqualified carriers.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Independently assert G1V-N07 1/8 produces hex 04080302017d03020203 and 1/3 refuses as NonTerminating. Under demonstrably insufficient limb/work grant verify ResourceExceeded rather than an unearned arithmetic classification. Distinguish semantic oracle and encoded frame oracle; report grant, completion status and bytes or explicit absence.

## Paired interface R089 · V05

[Integration rule V05](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v05) · [Counterpart](../../fuzz/fuzz_targets/encoding_decode.contract.md).

V05 value half paired with encoding_decode: put the ten-byte qualified 1/3 carrier through authorized typed storage/query under explicit suitable profile, then retrieve exact numerator 1 denominator 3 and preserve type. Request a finite-decimal conversion and require NonTerminating under sufficient grant. Independent rational oracle must differ from codec acceptance alone; short carrier must yield no admitted write or successful no-op disposition.

## Implementation acceptance R096-TESTS-16

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C16 fixture: G1V-N04 decimal 12.30 normalizes as 12.3 and canonical bytes 04080302017b03020201; compare exact value and octets, not display scale. Variant using coefficient 1230 with exponent −2 under strict canonical decode refuses alternate byte representation. Emit strict vs explicitly supported presentation status and zero false canonical publication.

## End-to-end schedule R099-V01-3

[Implementation schedule V01](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v01) · [Step 1](../../fuzz/fuzz_targets/numeric_parse.contract.md#end-to-end-schedule-r099-v01-1) · [Step 2](../../tests/integration/numeric_extended_profiles.contract.md#end-to-end-schedule-r099-v01-2). Documentary acceptance only; not executed.

V01 independent observable: compare exact normalized pairs −3/4 and 1/8, then verified CV1 Decimal 0.125 expected 04080302017d03020203 only on sufficient-work branch. 1/3 remains exact Rational despite rejected finite conversion, while forced exhaustion yields no converted bytes. Emit scoped parse, work and mathematical outcome classes separately.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R099-V01 attach exact profile/toolchain, published expected CV1 bytes and separately implemented independent rational reduction observation. Preserve canonical 0.125 byte sequence 04080302017d03020203 only under sufficient plan; compare finite nontermination of 1/3 and charge exhaustion as different no-value outcomes. Missing grant/work instrumentation is Incomplete, not evidence of preflight refusal.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Require samueldb-numeric/src/conversion.rs and samueldb-encoding/src/numeric_encoding.rs to accept the same qualified exact-value registry before linking typed I/O. Load independent CV1 G1V-N01–N10 golden versions first, then admit pure operations before optional database integration. Numeric conformance consumes byte and mathematical evidence separately; missing precision/charge observer cannot substitute formatting or declare the exact adapter qualified.

## Failure decisions R112

[Design review rules](../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

For R099-V01-3, no observed work-budget failure hook is Incomplete, whereas a reached one-under-grant case returning rounded/canonical bytes is Fail. A missing qualified carrier is Unsupported before conversion, not a math verdict. Retain same target/fixture bytes 04080302017d03020203, exact independent 1/8 pair and typed outcomes; rerun with fresh budget and same context, not a relaxed grant relabeled as the negative branch.

## Master clause reconciliation R117 M40-010

[Pinned master clause M40-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2811-L2811) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m40-010). Reviewed-partial; design only, runtime NotRun.

Numerical round-trip owner must test normalized Decimal 12.30 and 12.3 as one value under CV1, including equal canonical bytes, versus a separately qualified scale-bearing descriptor where declared presentation scale is distinct metadata. Preserve explicit scale when qualified, or refuse before dropping it. A formatting choice cannot change the exact equality result, nor does value equality alone prove metadata round-trip parity.

## Release qualification relevance R122

[Named release boundaries](../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Required G1-V lane is exact typed arithmetic/encoding including wide Integer, canonical Decimal, exact Rational and independently checked refusal on unsupported conversion or exhausted grant. Lack of same-profile byte/value oracle blocks numeric readiness, not a license to use host approximate rounding. Advanced binary rounding, science units, portable carriers and network bindings remain separate targets.

## Dependency and authority boundary R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Use the exact conversion seam samueldb-numeric/src/conversion.rs and registered canonical encoding at samueldb-encoding/src/numeric_encoding.rs. The harness's independent rational reference cannot overwrite actual typed values or use engine encoder as sole oracle; measured 1/3→exact Decimal refusal has zero result and no memoized rounded facade. Keep numeric and carrier evidence independent so a syntactically valid payload never proves mathematical equality alone.

## Implementation evidence packet R131

[Packet instructions and review order](../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK13 inner pure reference: CV1 Rational 1/3 is 05080302010103020103; exact 1/8 Decimal is 04080302017d03020203; 1/3→finite Decimal refusal is NonTerminating only under sufficient work to establish result. Compare type/domain, canonical exact bytes and absence of converted output separately when underbudget. Retain independent expected vectors, version and same-target encoder/decoder outcome log. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-003

**Signed division wide.**

- **Input and exact expected result:** G1-V exact quotient/remainder: D=2^64+1, Q=2^128+7 and N=−(D·Q+5). Divide N by D expecting quotient −Q and remainder −5, derived from reconstruction and inequality 5<D. Include zero divisor as separate invalid case.
- **Scope, failure and reviewer evidence:** A named division grant denial is resource refusal before definitive value; a completed zero-divisor check is not made to look like exhaustion. Retain independent N=Dq+r fixture, typed sign and denominator domain outcome plus requested actual buffer trace. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L29: Independent boundary fixtures (R080) | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L1: Rust contract: tests/integration/numeric_roundtrip.rs | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L3: literal candidate | Review context |
| Determinism | L31: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L77: Failure decisions R112 | Review section |
| Serialization | L10: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R122 | Review section |
| Observability | L65: Implementation sign-off evidence R103 | Review section |
| Testing | L1: Rust contract: tests/integration/numeric_roundtrip.rs | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-BC8F8128E8C2E3C1657A-9E73E878F3 | 14 | requirement_group |
| REQ-BC8F8128E8C2E3C1657A-53D0C7ED15 | 19 | requirement_group |
| TEST-BC8F8128E8C2E3C1657A-2B1D6194EB | 24 | evidence_group |
| TEST-BC8F8128E8C2E3C1657A-1865E8E7DD | 65 | evidence_group |
| TEST-BC8F8128E8C2E3C1657A-7D0995E982 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Testkit owns independent reference input/expected value, exact CV1 bytes and scoped observations; Numeric owns arithmetic, Types owns value/type identity and Encoding owns canonical bytes. Harness supplies approved finite budget and records actual phase, output and reservation deltas; it never writes a database on behalf of a reference oracle.

Controlling and related design paths: [86-g1v-exact-numeric-kernels.md](../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [22-canonical-value-profile-draft.md](../../docs/design/22-canonical-value-profile-draft.md) · [308-numeric-error-and-scale-reconciliation.md](../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [arithmetic.contract.md](../../crates/samueldb-numeric/src/arithmetic.contract.md) · [numeric_encoding.contract.md](../../crates/samueldb-encoding/src/numeric_encoding.contract.md) · [value.contract.md](../../crates/samueldb-types/src/value.contract.md).

### Normative behaviour and paired verification

**REQ-BC8F8128E8C2E3C1657A-R148-01.** MUST compare the G1-V numeric operation and canonical typed round trip against independently recorded values/bytes in N01–N10 and extra adjacent large integers. Compare mathematical domain and type identity independently; do not use the same production encoder to create the expected bytes.

**TEST-BC8F8128E8C2E3C1657A-R148-01 (NotRun; verifies REQ-BC8F8128E8C2E3C1657A-R148-01).** N03 1361129467683753853853498429727072845947 encodes 031201040000000000000000000000000000007b; adjacent integer ends in 7c with same prefix and stays distinct. N04 12.30 coefficient 123/exponent -1 encodes 04080302017b03020201; scale 2 travels separately. Also prove Integer(3), Decimal(3), Rational(3/1) remain distinct typed fingerprints.

**REQ-BC8F8128E8C2E3C1657A-R148-02.** MUST distinguish resource refusal from proven invalidity and exact nontermination. On failed decode/operation, no successful partially normalized value may escape and scratch must close without mutating input. Fuzz/minimal-profile outcomes cannot qualify optional numeric formats.

**TEST-BC8F8128E8C2E3C1657A-R148-02 (NotRun; verifies REQ-BC8F8128E8C2E3C1657A-R148-02).** Under finite admitted budget try canonical 1/8 → 0.125 then exact 1/3 → NonTerminating after definitive denominator proof; 0 denominator → InvalidValue with division_by_zero. Under smaller grant that prevents factor proof return ResourceExhausted, not NonTerminating; compare independently held/consumed resource and unchanged inputs. Nonminimal length and alternate zero are malformed; valid oversized value is resource refusal.

### Applicability and open decisions

No production database, persistent receipt, server or ABI policy. The test consumes exact public authority inputs and captures evidence; it does not define the numeric algorithm, CV1 framing or canonical type order.

**Open before D4:** Frozen compiler/profile/dependency closure, real implementation results, independent oracle provenance and fixture logs remain NotRun. Optional BigFloat/Complex/Interval remain separate.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

### Exact value versus presentation evidence in G1-V

The G1-V N04 golden bytes encode normalized Decimal 12.3 from input 12.30, and LV3 compares normalized Decimal 12.3 at the fresh snapshot. A presentation scale hint is not part of the G1-V canonical bytes. For an explicitly different qualified carrier whose own contract preserves declared scale, verify presentation metadata independently; do not require unequal G1-V value bytes or claim carrier support from this test. Reference golden values, actual encoding and actual embedding row observations are separate evidence lanes.

Controlling design references: [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-BC8F8128E8C2E3C1657A-R155-01.** MUST compare the controlling G1-V N04 byte golden and normalized LV3 row value independently of any presentation-scale descriptor.

**TEST-BC8F8128E8C2E3C1657A-R155-01 (NotRun; verifies REQ-BC8F8128E8C2E3C1657A-R155-01).** NotRun: enter 12.30 and 12.3 in separate exact G1-V test carriers and compare canonical bytes to N04 04080302017b03020201; assert equal normalized values while separately recording any authorized presentation metadata outside CV1.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

### Exact-only test target admission
For this first native G1-V cell, interpret every preceding N01–N10 reference as the R155/R157 acceptance mapping: N01–N09 independent positive and negative evidence; N10 Unsupported with observed explicit rounding refusal and no rounded value. Positive HalfEven is a later separately admitted profile, not a first-cell requirement. Include independent strict ASCII and exact extent cases: a complete valid -0 becomes canonical zero; 01, +1 and U+2212 followed by ASCII digits are invalid under sufficient grant; a proven truncated declared payload is InvalidValue, while valid available input beyond admitted grant is ResourceExhausted. No decoding protected bytes before grant; record the scope of length proof and actual refusal.

Controlling design references: [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [parsing.contract.md](../../crates/samueldb-numeric/src/parsing.contract.md) · [decoder.contract.md](../../crates/samueldb-encoding/src/decoder.contract.md).

**REQ-BC8F8128E8C2E3C1657A-R158-01.** The exact-only numeric test target MUST independently witness rejection of explicit rounding and distinguish malformed known extent from admitted-but-over-budget input.

**TEST-BC8F8128E8C2E3C1657A-R158-01 (NotRun; verifies REQ-BC8F8128E8C2E3C1657A-R158-01).** NotRun: after independent N01–N09 goldens, request HalfEven 2.5 at quantum zero and assert Unsupported/no result. In separate encoding cases use same canonical length prefix with proven absent extent versus available extent requiring denied body grant; assert InvalidValue versus ResourceExhausted and zero unauthorized byte reads.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Mode3 canonical row/descriptor and exact request digest unchanged; mode1/2 old vectors remain independent. Compare new ID1 create descriptor and frozen request independently against exact vector, then reuse G1V numeric verification only under its own scope; mode3 rejects alternate Decimal zero/leading-zero forms as applicable. No durability from numeric equality. This is a distinct planned mode3 verification branch using existing named source target and actual public adapter; existing G1-V and mode2 observations remain independently scoped.

Controlling design references: [67-g2-durable-golden-vectors.md](../../docs/implementation/67-g2-durable-golden-vectors.md) · [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-BC8F8128E8C2E3C1657A-R160-01.** ID1 typed numeric fixture MUST compare exact canonical value and request bytes independently from physical receipt.

**TEST-BC8F8128E8C2E3C1657A-R160-01 (NotRun; verifies REQ-BC8F8128E8C2E3C1657A-R160-01).** NotRun: mode3 valid 9007199254740993 and normalized 12.3 row roundtrip under checked descriptor; malformed alternate Decimal frame rejected, digest match alone never marks durable commit.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
