---
document_id: "SDB-DOC-8B0B57B49BE21B7439E7"
title: "Contract: tests/integration/rounded_symbolic_and_ad.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "tests/integration/rounded_symbolic_and_ad.rs"
contract_level: 5
design_path: "tests/integration/rounded_symbolic_and_ad.contract.md"
implementation_path: "tests/integration/rounded_symbolic_and_ad.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8B0B57B49BE21B7439E7-R154-01","REQ-8B0B57B49BE21B7439E7-R154-02","REQ-8B0B57B49BE21B7439E7-R193-01","REQ-8B0B57B49BE21B7439E7-R196-01","REQ-8B0B57B49BE21B7439E7-R197-01","REQ-8B0B57B49BE21B7439E7-R234-01"]
test_ids: ["TEST-8B0B57B49BE21B7439E7-440AC05233","TEST-8B0B57B49BE21B7439E7-88F5CC3D8B","TEST-8B0B57B49BE21B7439E7-EE18F1FF61","TEST-8B0B57B49BE21B7439E7-R154-01","TEST-8B0B57B49BE21B7439E7-R154-02","TEST-8B0B57B49BE21B7439E7-R193-01","TEST-8B0B57B49BE21B7439E7-R196-01","TEST-8B0B57B49BE21B7439E7-R197-01","TEST-8B0B57B49BE21B7439E7-R234-01"]
referenced_requirement_ids: ["P003","P005","P006","P099"]
prior_document_sha256: "cf9a275abbfe6061f6caa275b77aeb09c8cb092727eec72cf07eaf9563a7f400"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "93c72dbf961cdaf1968617a44f1668217879a935ba21c89e16518c32012cd4aa"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-8B0B57B49BE21B7439E7-EE18F1FF61"],"verification":["TEST-8B0B57B49BE21B7439E7-EE18F1FF61"]}}
paired_requirement_tests: [{"requirement":"REQ-8B0B57B49BE21B7439E7-R154-01","test":"TEST-8B0B57B49BE21B7439E7-R154-01","status":"NotRun"},{"requirement":"REQ-8B0B57B49BE21B7439E7-R154-02","test":"TEST-8B0B57B49BE21B7439E7-R154-02","status":"NotRun"},{"requirement":"REQ-8B0B57B49BE21B7439E7-R193-01","test":"TEST-8B0B57B49BE21B7439E7-R193-01","status":"NotRun"},{"requirement":"REQ-8B0B57B49BE21B7439E7-R196-01","test":"TEST-8B0B57B49BE21B7439E7-R196-01","status":"NotRun"},{"requirement":"REQ-8B0B57B49BE21B7439E7-R197-01","test":"TEST-8B0B57B49BE21B7439E7-R197-01","status":"NotRun"},{"requirement":"REQ-8B0B57B49BE21B7439E7-R234-01","test":"TEST-8B0B57B49BE21B7439E7-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P003/P005/P006 qualified precision/rounding, symbolic canonicalization and forward AD."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"broader public rounded/symbolic carriers and independent BF selector not implied."}
approved_design_scopes: ["VERIFY-ROUNDED_SYMBOLIC_AND_AD: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/rounded_symbolic_and_ad.rs

**Proposed test source, design only.** Owner: testkit. [P003](../../docs/implementation/230-p003-rounded-binary-float.md) · [P005](../../docs/implementation/231-p005-symbolic-canonicalization.md) · [P006](../../docs/implementation/232-p006-exact-forward-ad.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

At p=3, ties-even maps 9/8→1 and 11/8→3/2; −9/8 rounds to −1 toward zero and −5/4 toward negative. Compare exact context along with output. Distinguish division by zero from specifically exhausted limb work with no output for either.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M10-061](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m10-061), [M40-001](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m40-001).

Use an independent exact rational oracle to compare [value,tangent] under frozen P006 rule identity, testing shared edges, zero denominator, unsupported rounded operator and insufficient budget. No runtime parity credit from a matching primal alone. Fixture x*x at 1/3 and 1/x at 2 demonstrate multiplication and division without host finite differencing.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Under qualified p=3 ties-even P003 context, multiply 5/4×5/4=25/16 exactly then round once to 3/2. Contrast separately admitted exact rational lane retaining 25/16. Missing context or exhausted bounded intermediate work gives no profile result, never implicit rounding in exact lane. Output expected/actual typed mode, reduced value and context fingerprint.

## Paired interface R093 · V03

[Integration rule V03](../../docs/implementation/424-r093-complete-cross-module-handoff.md#v03) · [Counterpart](../../crates/samueldb-testkit/src/property.contract.md).

V03 optional arithmetic half paired with testkit/property: qualify P003 p=3 finite binary with ties-even and P006 rational AD as separate named profiles. P003 rounds exact 9/8 to 1 while x² at P006 x=1/3 yields exact (value=1/9, tangent=2/3). A rounded operation inserted into exact AD refuses prior to emitting any gradient, even when value looks comparable. Compare independent pair and operation tags rather than formatted decimals.

## Implementation acceptance R094-TESTS-22

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A22 condition: exact P006 derivative x² at x=1/3 yields (1/9,2/3), with grant covering both first-order terms. Interrupt after primal staged and refuse tangential work grant; primary must not escape as a successful AD result. Discard both buffers, retain exact context/cost observations. Emit ResourceExhausted vs full qualified value/derivative, no rounded fallback.

## End-to-end schedule R100-V07-2

[Implementation schedule V07](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v07) · [Step 1](../../examples/arbitrary_precision/src/main.contract.md#end-to-end-schedule-r100-v07-1) · [Step 3](../../crates/samueldb-testkit/src/property.contract.md#end-to-end-schedule-r100-v07-3). Documentary acceptance only; not executed.

V07 controlled fault: stage primal computation and substitute a rounded binary node in exact P006 operator graph or exhaust tangent grant in separate cloned runs. Refuse without returning primal-only success or approximate gradient. Positive qualified exact graph traverses both repeated-factor contributions. Free private intermediates once and record failure reason category separate from numeric oracle. Scenario NotRun.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-V07-2 bind exact P006 target/operator set and independent 1/9 primal and 2/3 tangent. Rounded-node substitution and interrupted tangent work are distinct no-complete-output controls; no partial primal qualifies gradient. Missing operation classification or final result/charge observer leaves Incomplete, not correct AD inferred from primal agreement.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require samueldb-numeric/src/bigfloat.rs and samueldb-numeric/src/expression.rs or separately admitted exact derivative profile owners for their respective cases. Freeze distinct P003 rounded context and P006 exact expression/reference traces, then compare named exact operation family, typed results and incomplete-work status. Numeric readiness consumes method/context separately; missing AD graph support or phase hook cannot be filled by plausible primal or rounded derivative.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R100-V07-2: rounded-node-in-exact-AD and separate tangent-budget cutoff must not release even a successful-looking primal as complete output. Reached partial/wrong pair is Fail; absent classification/phase/grant observation is Incomplete, absent profile explicitly Unsupported. Preserve independent 1/9 and 2/3 oracle, clean owned intermediates after stop, then rerun exact same context under controlled clone or documented independent full-grant control.

## Master clause reconciliation R118 M40-012

[Pinned master clause M40-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2813-L2813) · [Reconciliation register](../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m40-012). Reviewed-partial; design only, runtime NotRun.

For finite P003 p=3, run exact −11/8 independently under toward-zero and toward-negative, expecting −5/4 and −3/2 respectively, and ties-even expecting −3/2. Bind rounding mode and format together before comparison and qualify equality against integer/rational oracle, not displayed decimal. Keep separate exact AD control so passing explicit rounding does not admit rounded evaluation inside P006.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later P003/P005/P006 each own qualified numerical semantics and admission; exact base arithmetic does not prove rounded calculus or symbolic evaluation. Numeric owner verifies rounding context, canonical symbolic result or complete exact gradient independently. Unknown mode or incomplete work refuses without primal-only or approximate success. Requalify changed precision, rewrite rules, operator set or carrier before advertising that specific profile.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use exact profile context via samueldb-numeric/src/bigfloat.rs for finite explicit rounding and samueldb-numeric/src/expression.rs for admitted exact symbolic/derivative operation. Test arithmetic oracle cannot evaluate unsupported host effects, replace rounded node in production or publish primal-only AD output. Missing typed context/operator or observed work phase refuses profile or marks Incomplete; mathematical example is no execution permission.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR20 fixture: P006 exact x=1/3, x² primal 1/9 tangent 2/3 independently via repeated factors. Partial tangent grant or inserted rounded node must not emit primal-only completed result. Keep operator graph/context and work evidence, reduced expected pair and zero-output refusal as different artifacts. Separate P003 rounded context evidence never authorizes exact derivative. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-016

**Qcontext rounding wide.**

- **Input and exact expected result:** Later P003 finite rounded binary explicitly select p=3 and exponent range covering 100. Rational (9/8)·2^100 is tie between 1·2^100 and (5/4)·2^100; nearest-even chooses 1·2^100 by even lattice index. Negative directed-mode control toward negative magnitude is −(5/4)·2^100 for negative input.
- **Scope, failure and reviewer evidence:** Keep declared rounding exact context, exponent qualification and rational oracle independent. Unsupported P003 or exhausted shift grant is not a permitted substitution into G1-V exact arithmetic or P006 AD; no measured performance. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L72: Dependency and authority boundary R129 | Review section |
| Does not own | L72: Dependency and authority boundary R129 | Review section |
| Requirements | L12: P099 · Contract-level requirement audit (R084) | Review section |
| Invariants | L22: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R111 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R086 | Review section |
| Behaviour | L34: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/rounded_symbolic_and_ad.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L16: literal candidate | Review context |
| Determinism | L70: literal candidate | Review context |
| Resource safety | L16: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L54: Failure decisions R116 | Review section |
| Recovery | L54: Failure decisions R116 | Review section |
| Serialization | L64: literal candidate | Review context |
| Compatibility | L66: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/rounded_symbolic_and_ad.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L12: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-8B0B57B49BE21B7439E7-440AC05233 | 5 | evidence_group |
| TEST-8B0B57B49BE21B7439E7-88F5CC3D8B | 42 | evidence_group |
| TEST-8B0B57B49BE21B7439E7-EE18F1FF61 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R086; L23: Under qualified p=3 ties-even P003 context, multiply 5/4×5/4=25/16 exactly then round once to 3/2. Contrast separately admitted exact rational lane retaining 25/16. Missing context or exhausted bounded intermediate work gives no profile result, never implicit rounding in exact lane. Output expected/actual typed mode, reduced value and context fingerprint. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R129; L77: Use exact profile context via samueldb-numeric/src/bigfloat.rs for finite explicit rounding and samueldb-numeric/src/expression.rs for admitted exact symbolic/derivative operation. Test arithmetic oracle cannot evaluate unsupported host effects, replace rounded node in production or publish primal-only AD output. Missing typed context/operator or observed work phase refuses profile or marks Incomplete; mathematical example is no execution permission.; existing IDs TEST-8B0B57B49BE21B7439E7-EE18F1FF61 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R116; L59: R100-V07-2: rounded-node-in-exact-AD and separate tangent-budget cutoff must not release even a successful-looking primal as complete output. Reached partial/wrong pair is Fail; absent classification/phase/grant observation is Incomplete, absent profile explicitly Unsupported. Preserve independent 1/9 and 2/3 oracle, clean owned intermediates after stop, then rerun exact same context under controlled clone or documented independent full-grant control. | Review applicability and completeness |
| Acceptance evidence | L79–84, Implementation evidence packet R134; L83: WR20 fixture: P006 exact x=1/3, x² primal 1/9 tangent 2/3 independently via repeated factors. Partial tangent grant or inserted rounded node must not emit primal-only completed result. Keep operator graph/context and work evidence, reduced expected pair and zero-output refusal as different artifacts. Separate P003 rounded context evidence never authorizes exact derivative. NotRun.; existing IDs TEST-8B0B57B49BE21B7439E7-EE18F1FF61 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Rounded float, symbolic and exact forward AD fixture compares exact independent oracles and context, with distinct numeric errors and work exhaustion.

Controlling and related design paths: [230-p003-rounded-binary-float.md](../../docs/implementation/230-p003-rounded-binary-float.md) · [231-p005-symbolic-canonicalization.md](../../docs/implementation/231-p005-symbolic-canonicalization.md) · [232-p006-exact-forward-ad.md](../../docs/implementation/232-p006-exact-forward-ad.md).

### Normative behaviour and paired acceptance

**REQ-8B0B57B49BE21B7439E7-R154-01.** Round ties MUST retain pinned precision and requested rounding context.

**TEST-8B0B57B49BE21B7439E7-R154-01 (NotRun; verifies REQ-8B0B57B49BE21B7439E7-R154-01).** NotRun: Under p=3 ties-even compare exact 9/8→1 and 11/8→3/2, then negative -9/8 toward negative→-5/4; assert context included with values.

**REQ-8B0B57B49BE21B7439E7-R154-02.** Resource exhaustion MUST remain distinguishable from mathematical invalidity; neither yields partial authorized output.

**TEST-8B0B57B49BE21B7439E7-R154-02 (NotRun; verifies REQ-8B0B57B49BE21B7439E7-R154-02).** NotRun: Evaluate exact division by zero under sufficient budget, then a valid symbolic/AD expression with one-short required limb work; assert distinct failure causes and zero published result.

### Applicability and remaining decisions

Golden numeric oracles are independent references, not actual runtime proof.

**Open before D4:** Exact AD, symbolic canonicalization and arithmetic provider qualification remain unverified.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use independent exact arithmetic and separately pinned rounding profile; symbolic and AD results require explicit supported expression semantics. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [230-p003-rounded-binary-float.md](../../docs/implementation/230-p003-rounded-binary-float.md) · [231-p005-symbolic-canonicalization.md](../../docs/implementation/231-p005-symbolic-canonicalization.md) · [232-p006-exact-forward-ad.md](../../docs/implementation/232-p006-exact-forward-ad.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [424-r093-complete-cross-module-handoff.md](../../docs/implementation/424-r093-complete-cross-module-handoff.md) · [property.contract.md](../../crates/samueldb-testkit/src/property.contract.md).

**REQ-8B0B57B49BE21B7439E7-R193-01.** Rounded result MUST respect selected precision and tie rule, not ambient machine rounding; unsupported symbolic/AD operation cannot silently approximate.

**TEST-8B0B57B49BE21B7439E7-R193-01 (NotRun; verifies REQ-8B0B57B49BE21B7439E7-R193-01).** If selected policy is nearest-even, exact rational 5/4 at binary precision 2 ties to 1; separately canonicalize x+x under admitted symbolic rules (equivalence 2x, representation owner-defined), differentiate x*x at x=3 -> 6. Compare independent exact arithmetic and descriptors. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P003/P005/P006 qualified precision/rounding, symbolic canonicalization and forward AD..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

DAG-AD-LOCAL1 exact private canonical graph and forward AD only. New independently proposed verification-only attachment: existing source tests/integration/rounded_symbolic_and_ad.rs as one private child module of crates/samueldb-numeric/src/expression.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector numeric-dag-ad-local1 (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/rounded_symbolic_and_ad.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-numeric/Cargo.toml.contract.md) · [expression.contract.md](../../crates/samueldb-numeric/src/expression.contract.md).

**REQ-8B0B57B49BE21B7439E7-R196-01.** Dual value and derivative MUST be returned wholly as an exact rational pair, preserve repeated edge contribution.

**TEST-8B0B57B49BE21B7439E7-R196-01 (NotRun; verifies REQ-8B0B57B49BE21B7439E7-R196-01).** NotRun: AD01 x*x at1/3 gives (1/9,2/3); 1/x at2 gives (1/2,-1/4); x*y+x at3,2 wrt x gives (9,3). x=0 reciprocal fails. Deny second component hold and no pair. Independent symbolic differentiation and rational arithmetic. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** broader public rounded/symbolic carriers and independent BF selector not implied..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/rounded_symbolic_and_ad.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-ROUNDED_SYMBOLIC_AND_AD. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8B0B57B49BE21B7439E7-R197-01.** Preserve exact approved role tests/integration/rounded_symbolic_and_ad.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-8B0B57B49BE21B7439E7-R197-01 (NotRun; verifies REQ-8B0B57B49BE21B7439E7-R197-01).** RV197-APPROVAL: compare exact tests/integration/rounded_symbolic_and_ad.contract.md membership and scope VERIFY-ROUNDED_SYMBOLIC_AND_AD with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R234 actual private selected candidate boundary

Implemented approved private DAG01/AD01 fixture at exact registered path, selected only expression.rs cfg(test) child under DAG-AD-LOCAL1 scratch graph. Exact independent integer-key/commutative symbol structural bytes, flatten and idempotence, repeated edges, inert division, graph refusals and exact primal/tangent fixtures; complete scoped late-work and cancel refusal, no retained result. No rounded public numeric operation, independent Cargo target, graph or production dispatch.

REQ-8B0B57B49BE21B7439E7-R234-01 / TEST-8B0B57B49BE21B7439E7-R234-01 — runtime observation remains separate from this contract.
