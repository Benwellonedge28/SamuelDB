---
document_id: "SDB-DOC-C5A6166FAEAAD37D50E2"
title: "Rust contract: fuzz/fuzz_targets/numeric_parse.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "fuzz/fuzz_targets/numeric_parse.rs"
contract_level: 5
design_path: "fuzz/fuzz_targets/numeric_parse.contract.md"
implementation_path: "fuzz/fuzz_targets/numeric_parse.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C5A6166FAEAAD37D50E2-813FFB0E44","REQ-C5A6166FAEAAD37D50E2-6D2BA34116","REQ-C5A6166FAEAAD37D50E2-R148-01","REQ-C5A6166FAEAAD37D50E2-R148-02","REQ-C5A6166FAEAAD37D50E2-R193-01","REQ-C5A6166FAEAAD37D50E2-R195-01","REQ-C5A6166FAEAAD37D50E2-R196-01","REQ-C5A6166FAEAAD37D50E2-R237-01"]
test_ids: ["TEST-C5A6166FAEAAD37D50E2-A2E94225D0","TEST-C5A6166FAEAAD37D50E2-1559B87472","TEST-C5A6166FAEAAD37D50E2-988B5DEC8E","TEST-C5A6166FAEAAD37D50E2-R148-01","TEST-C5A6166FAEAAD37D50E2-R148-02","TEST-C5A6166FAEAAD37D50E2-R193-01","TEST-C5A6166FAEAAD37D50E2-R195-01","TEST-C5A6166FAEAAD37D50E2-R196-01","TEST-C5A6166FAEAAD37D50E2-R237-01"]
referenced_requirement_ids: ["F02","F05","F06","F07","P099"]
prior_document_sha256: "785e33c0aa4d619691a81bacd4d420fbe276bb9e28846aca5cc3a897e7f5f0d2"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b6b12ef9f7bce4e362a634e9664f0cb3091efc7a3b293c2ed80ad3ae13c2a019"
paired_requirement_tests: [{"requirement":"REQ-C5A6166FAEAAD37D50E2-R148-01","test":"TEST-C5A6166FAEAAD37D50E2-R148-01","status":"NotRun"},{"requirement":"REQ-C5A6166FAEAAD37D50E2-R148-02","test":"TEST-C5A6166FAEAAD37D50E2-R148-02","status":"NotRun"},{"requirement":"REQ-C5A6166FAEAAD37D50E2-R193-01","test":"TEST-C5A6166FAEAAD37D50E2-R193-01","status":"NotRun"},{"requirement":"REQ-C5A6166FAEAAD37D50E2-R195-01","test":"TEST-C5A6166FAEAAD37D50E2-R195-01","status":"NotRun"},{"requirement":"REQ-C5A6166FAEAAD37D50E2-R196-01","test":"TEST-C5A6166FAEAAD37D50E2-R196-01","status":"NotRun"},{"requirement":"REQ-C5A6166FAEAAD37D50E2-R237-01","test":"TEST-C5A6166FAEAAD37D50E2-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified numeric parser, grammar/lexical policy, bounded host and fuzz runner."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"NUMTEXT1, decimal/rational textual grammar and private rounded/complex/interval cells"}
approved_design_scopes: ["FUZZ-NUMERIC_PARSE: D4 scoped; runtime NotRun"]
---

# Rust contract: fuzz/fuzz_targets/numeric_parse.rs

**Status:** proposed design; source not included. **Target type:** Bounded fuzz target.  
**Source:** `fuzz/fuzz_targets/numeric_parse.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../docs/implementation/features/F02.md), [F05](../../docs/implementation/features/F05.md), [F06](../../docs/implementation/features/F06.md), [F07](../../docs/implementation/features/F07.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Exact numeric spelling and bounded parse fuzz entry point: consume declared scoped synthetic inputs and return a typed "fuzz target" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Check digit-length budget, signs, fractions and lexical normalization against exact oracle or authorized error.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Defensive scope and parser properties (R082)

Generate bounded signed integer and rational text plus exact budget frontier. Compare successful parses against independent small integer numerator/denominator oracle and reduced sign convention. A zero denominator or unsupported lexical form never normalizes into a number; over-budget admission remains a distinct nonvalue.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M45-001](../../docs/implementation/414-r083-master-clause-contract-audit.md#m45-001), [M45-002](../../docs/implementation/414-r083-master-clause-contract-audit.md#m45-002).

Generate canonical integer and exact rational strings, with small values independently checked by sign-normalized rational pairs and larger cases tied to published golden vectors. Vary configured digit budget to compare admission and no-value refusal; log seed, grant and grammar profile for every minimized disagreement. Do not infer exactness from text roundtrip through a host float.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Use a deterministic bounded integer oracle for decimal text such as +0007, -0 and repeated sign, conditional on the exact reader grammar under test. Verify supported spellings map to canonical value only where syntax explicitly admits them. Run text and canonical byte-decoder checks as separate tests; presentation allowances cannot make alternate canonical encodings valid.

## Paired interface R091 · L05

[Integration rule L05](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l05) · [Counterpart](../../tests/integration/exact_units_and_comparison.contract.md).

L05 lexical half paired with exact_units_and_comparison: parse bounded approved Rational 100/1 and 1/1 against independent numerator/denominator pairs. Numeric magnitudes differ; lexical acceptance supplies no unit descriptor. Malformed token yields no quantity value. Report representation and budget separate from physical conversion status.

## Implementation acceptance R096-TESTS-25

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C25 fixture: deterministic small rational tokens 3/4, 6/8 and −9/12 compare reduced exact pairs under accepted text grammar; strict CV1 remains distinct. Stop negative token with denominator zero before typed completion: no Rational value, no numeric dispatch, freed decoder buffers. Emit exact accepted token profile and error classification; over-budget input is a separate case.

## End-to-end schedule R099-V01-1

[Implementation schedule V01](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v01) · [Step 2](../../tests/integration/numeric_extended_profiles.contract.md#end-to-end-schedule-r099-v01-2) · [Step 3](../../tests/integration/numeric_roundtrip.contract.md#end-to-end-schedule-r099-v01-3). Documentary acceptance only; not executed.

V01 setup: bounded SDL exact rational text seeds 6/−8 and 1/8, using lexical spelling admitted by chosen registry. Independent rational oracle gives reduced −3/4 and 1/8, with explicit denominator sign normalization; a zero denominator fixture has no admitted value. Record seed, grant and expected pairs, no evaluator or storage in parser.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R099-V01-1 retain precise lexer/profile, reproducible text seeds and independent reduced pairs −3/4 and 1/8 from admitted syntax. Zero denominator must yield no numerical value, and separately under-budget case cannot be relabelled a definitive arithmetic verdict. Missing consumption/grant observer means Incomplete; purely lexical outcome proves neither runtime storage nor typed unit compatibility.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Compile against samueldb-numeric/src/parsing.rs and its approved versioned input/grant contexts from samueldb-numeric/src/precision.rs and samueldb-resource/src/budget.rs. Fix seed list and independent small-integer/rational oracle before calling pure parser, then offer canonical/error evidence to numerical qualification. Missing registered lexeme policy, charge witness or seed metadata blocks corpus coverage; no typed expression evaluator should be linked in to rescue parse behavior.

## Failure decisions R113

[Effect, cleanup and retry rules](../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R099-V01-1: zero-denominator fixture expected typed nonvalue; acceptance as a numeric zero or automatic decimal under reached strict grammar fails. Unobserved lexer boundary or fixture not generated means Incomplete, not more coverage. Preserve deterministic seed and input/profile/grant digests without using real inputs; rerun same selected grammar and bounded work, not repaired invalid text counted as the original case.

## Master clause reconciliation R117 M40-009

[Pinned master clause M40-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2810-L2810) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m40-009). Reviewed-partial; design only, runtime NotRun.

The numeric parser harness owns an independent small signed numerator/denominator table: where admitted, 0/−9 canonicalizes to 0/1 and 12/−18 to −2/3, while denominator zero refuses. Verify positive denominator, gcd one, canonical zero, and algebraic cross-product equality with original under bounded fixture arithmetic. Label lexical versus normalization refusal separately; a tolerant textual spelling does not qualify alternate canonical typed bytes.

## Release qualification relevance R123

[Named release boundaries](../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

This target supports G1-V numerical text/typed parser assurance only for explicitly admitted exact domains and grammar. Without fixture-version, signal of bounded grant, or independently checked result/refusal, the named parser profile is unproven. Keep unsupported rounding and alternate language syntax disabled and preserve separation between numeric text qualification and later SDL/SQL adapter conformance.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Test-only corpus drives bounded public numeric parser defined by samueldb-numeric/src/parsing.rs, using independent small signed-rational oracle and configured work frontier. Corpus cannot change supported grammar, feed live provider handles or invoke numeric conversion to salvage rejected input. Unknown grammar/context or missing exact parse-consumption observation blocks this fixture verdict, retaining only reproducible synthetic seed.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP06 deterministic seed worksheet: where plain rational spelling is registered, use −6/8 and 6/−8 as equal exact normalized pairs −3/4, plus independent malformed denominator-zero and one-under-grant cases. Count actual permitted consumed tokens and track distinct InvalidValue versus resource refusal. Retain seed/grammar/charging scope and fixture-only verdict; no storage/dispatch attached. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-005

**Strict decimal digits.**

- **Input and exact expected result:** G1-V strict ASCII Integer seed 1 followed by 1000 zeros parses to 10^1000, independently checked by decimal-length and exact factor witness, no native integer intermediate. Positive validity separate from sign, policy and canonical width checks; trailing outside declared syntax refuses.
- **Scope, failure and reviewer evidence:** With cap on input or planning work below fixture demand classify ResourceExhausted when validation is not completed, not InvalidValue based on unseen contents. Retain seed/digest, actual consumed digit/span and grant/events; bounded pure offline target only. NotRun.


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
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C5A6166FAEAAD37D50E2-813FFB0E44 | 12 | requirement_group |
| REQ-C5A6166FAEAAD37D50E2-6D2BA34116 | 17 | requirement_group |
| TEST-C5A6166FAEAAD37D50E2-A2E94225D0 | 22 | evidence_group |
| TEST-C5A6166FAEAAD37D50E2-1559B87472 | 61 | evidence_group |
| TEST-C5A6166FAEAAD37D50E2-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Bounded testkit target takes explicit numeric carrier and parse mode, seeded synthetic bytes, encoded length and work grant. Numeric owner parses; test oracle checks exact values, normalization and typed refusal independently.

Controlling and related design paths: [86-g1v-exact-numeric-kernels.md](../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [22-canonical-value-profile-draft.md](../../docs/design/22-canonical-value-profile-draft.md) · [parsing.contract.md](../../crates/samueldb-numeric/src/parsing.contract.md) · [308-numeric-error-and-scale-reconciliation.md](../../docs/implementation/308-numeric-error-and-scale-reconciliation.md).

### Normative behaviour and paired verification

**REQ-C5A6166FAEAAD37D50E2-R148-01.** MUST distinguish strict typed canonical text from explicit import normalization mode; do not let the fuzz target normalize itself before invoking parser, substitute floating point or change the carrier on parse failure. Expected exact values must be generated independently of production parser.

**TEST-C5A6166FAEAAD37D50E2-R148-01 (NotRun; verifies REQ-C5A6166FAEAAD37D50E2-R148-01).** For strict canonical text, reject -0, 6/8, 120e-2 in applicable canonical typed entry. Explicit authorized import mode may normalize alternate spellings under its own contract. For G1-V ASCII integer lexical path, -0 normalizes as specified by 86; do not confuse this with canonical text profile. Test carrier 3, 3e0 and 3/1 independently.

**REQ-C5A6166FAEAAD37D50E2-R148-02.** MUST verify safe bounded refusal from digit/work grants and preserve missing/error distinctions. A fuzz case refused for budget is not a correctness failure or proof of invalid value; minimize/replay same profile and budget.

**TEST-C5A6166FAEAAD37D50E2-R148-02 (NotRun; verifies REQ-C5A6166FAEAAD37D50E2-R148-02).** Construct 201-digit integer with one less admitted digit/work capacity, then sufficient grant: first explicit exhausted, second exact independent integer. Input 1/0 yields InvalidValue plus appropriate numeric reason if typed domain admitted; cancelled parser relinquishes scratch without returning partial number.

### Applicability and open decisions

No persistent values or schema registration, network, runtime deployment or numeric semantics ownership. Fuzzer verifies owner methods through reviewed public interface.

**Open before D4:** Freeze exact parse-mode grammar/version, selected Safe Rust fuzz target and corpus provenance when executable; no arbitrary default semantic digit ceiling.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

The fuzzer separates lexical admission, exact mathematical value, and budget refusal; it never derives expected value via the parser under test. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F02.md](../../docs/implementation/features/F02.md) · [F05.md](../../docs/implementation/features/F05.md) · [F06.md](../../docs/implementation/features/F06.md) · [F07.md](../../docs/implementation/features/F07.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md).

**REQ-C5A6166FAEAAD37D50E2-R193-01.** Accepted Integer spellings MUST preserve exact signed digits and never wrap to fixed precision.

**TEST-C5A6166FAEAAD37D50E2-R193-01 (NotRun; verifies REQ-C5A6166FAEAAD37D50E2-R193-01).** Seed 9007199254740993, -1, empty, and digit sequence one longer than granted length. Compare valid values to independent decimal digit accumulation; malformed or over-budget runs retain distinct disposition and no partially constructed value. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified numeric parser, grammar/lexical policy, bounded host and fuzz runner..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Use public strict ASCII G1-V Integer parser, no unqualified numeric text parser or host fixed width. For independently generated alphabet tokens over bytes [2d,2b,30,31,39,20] of lengths 0 through 3, expected syntax accepts exactly -?(0|[1-9][0-9]*); oracle direct checked base-ten arithmetic up to three digits, not parser under test. Separate published long tokens with independent expected digit strings. Exact proposed isolated standard test target numeric_parse at fuzz_targets/numeric_parse.rs in samueldb-reference-fuzz; feature fuzz-g1v-numeric only, normal optional edges numeric, resource, error with g1-v; zero dev/build/external and no product reachability. Use bounded synthetic deterministic seed/mutation corpus, actual owner public entry and independent oracle. No full-mode execution or live data. Source, defined seed iteration order, budget and selected graph immutable in one evidence run.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [parsing.contract.md](../../crates/samueldb-numeric/src/parsing.contract.md).

**REQ-C5A6166FAEAAD37D50E2-R195-01.** The parser MUST classify full authorized numeric spelling exactly and refuse partial-prefix success; uninspected work-limited suffix cannot be declared malformed.

**TEST-C5A6166FAEAAD37D50E2-R195-01 (NotRun; verifies REQ-C5A6166FAEAAD37D50E2-R195-01).** NotRun: generate all 259 alphabet tokens of lengths 0..3; compare accepted exact signed values (including -0 = 0) and invalidity. Published wide token exact value; leading zero 303031 and Unicode minus E2889231 refuse with full grant, same bad suffix beyond inspected work => ResourceExhausted. No partial owner value and dispose measured scratch.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** NUMTEXT1, decimal/rational textual grammar and private rounded/complex/interval cells.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion fuzz/fuzz_targets/numeric_parse.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): FUZZ-NUMERIC_PARSE. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C5A6166FAEAAD37D50E2-R196-01.** Preserve exact approved role fuzz/fuzz_targets/numeric_parse.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C5A6166FAEAAD37D50E2-R196-01 (NotRun; verifies REQ-C5A6166FAEAAD37D50E2-R196-01).** RV196-APPROVAL: compare exact fuzz/fuzz_targets/numeric_parse.contract.md membership and scope FUZZ-NUMERIC_PARSE with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — Local selected verification source

A finite native test target now executes strict ASCII G1-V parser through the exact Numeric/Resource/Error graph. exhaustive_259_small_tokens independently evaluates the approved 259 short spellings via checked base-ten arithmetic; exact sign and limbs, including canonical -0, are compared. wide_exact_and_resource_precedence compares the literal 4*2^128+123 limb oracle and malformed leading zero/Unicode minus/invalid suffix, and proves an uninspected suffix returns ResourceExhausted. Every attempt releases its owner grant and retained value; fixed verification extent and independent generation/oracle work are bounded. Both tests and strict Clippy passed locally. No general numeric-grammar, fuzzer, provider, or production claim.


## Revision 237 — Exact CV1 verification graph

**REQ-C5A6166FAEAAD37D50E2-R237-01.** Extend existing selected-test compile refusal to reject activation together with the newly approved fuzz-g1v-cv1 selector. Existing finite parser oracle unchanged.

**TEST-C5A6166FAEAAD37D50E2-R237-01 (NotRun in design; verifies REQ-C5A6166FAEAAD37D50E2-R237-01).** Selected native compiler graph, independent fixtures and budgets, negative feature composition, no runtime authority. Actual local evidence indexed separately.
