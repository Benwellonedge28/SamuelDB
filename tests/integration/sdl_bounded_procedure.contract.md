---
document_id: "SDB-DOC-D98927E45CB2886F69B3"
title: "Contract: tests/integration/sdl_bounded_procedure.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "tests/integration/sdl_bounded_procedure.rs"
contract_level: 5
design_path: "tests/integration/sdl_bounded_procedure.contract.md"
implementation_path: "tests/integration/sdl_bounded_procedure.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D98927E45CB2886F69B3-R154-01","REQ-D98927E45CB2886F69B3-R154-02"]
test_ids: ["TEST-D98927E45CB2886F69B3-17CB705FB6","TEST-D98927E45CB2886F69B3-9A4EC0A2BE","TEST-D98927E45CB2886F69B3-E92D4DB7BD","TEST-D98927E45CB2886F69B3-R154-01","TEST-D98927E45CB2886F69B3-R154-02"]
referenced_requirement_ids: ["P052"]
prior_document_sha256: "46f2c8801aeab6632dd4761414e5d5c76cd0777ee53054c52ebf80b3d04ee8b5"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9ff1ad06f9270f83d9c15631152d6cef3e14b343c41908d81c309e7cfe510176"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-D98927E45CB2886F69B3-E92D4DB7BD"],"verification":["TEST-D98927E45CB2886F69B3-E92D4DB7BD"]}}
paired_requirement_tests: [{"requirement":"REQ-D98927E45CB2886F69B3-R154-01","test":"TEST-D98927E45CB2886F69B3-R154-01","status":"NotRun"},{"requirement":"REQ-D98927E45CB2886F69B3-R154-02","test":"TEST-D98927E45CB2886F69B3-R154-02","status":"NotRun"}]
---

# Contract: tests/integration/sdl_bounded_procedure.rs

**Proposed Safe Rust test source, not implemented.** Owner: testkit. [Controlling acceptance](../../docs/implementation/207-p052-bounded-sdl-pure-procedures.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Independent fixtures
Check bounded pure lowering, stale dependency, capability exclusion and cancellation before output. Include negative, interruption and recovery cases in the controlling design; assert no unauthorized output, duplicate effect or unaccounted resource where relevant.

## Independent integration oracles (R082)

Register pure H@1 and caller pinning the digest. Replace H by same-name H@2 without rebinding; caller cannot execute H@2. Measure transitive expansion before execution, and cancel after computing but before authorized release; no typed value or ambient effect escapes.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Register a static pure exact helper and two call sites. Under upper expansion work equal to first complete inlined count, admitted execution may return exact value. At one less grant, refuse before interpretation rather than partial return. Two calls stay separately charged even if results coincide; emit resolved immutable dependency and preflight vs execution evidence.

## Paired interface R091 · L07

[Integration rule L07](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l07) · [Counterpart](../../tests/integration/typed_language_effects.contract.md).

L07 pure half paired with typed_language_effects: approved bounded p(x)=x+1 pinned to e1 returns 3 for x=2. Replace required dependency or revoke runtime authorization before release; no public 3 or implicit latest rebinding. Emit dependency identity, admitted invocation and release separately.

## Implementation acceptance R096-TESTS-21

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C21 fixture: static exact pure helper H@1 consumes one inlined invocation and returns Rational 2/3 for x=1/3 under approved work and dependency context. Force partial graph construction to exhaust grant before interpreter entry; reject without returning 2/3 or binding H@2. Clean private compilation state and emit preflight budget, dependency witness and actual invocation count separately.

## End-to-end schedule R102-L06-3

[Implementation schedule L06](../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l06) · [Step 1](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#end-to-end-schedule-r102-l06-1) · [Step 2](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#end-to-end-schedule-r102-l06-2). Documentary acceptance only; not executed.

L06 · Step 3 of 3. In a third and independent fixture, explicitly qualify P052 over PEX1, bind a pure exact helper doubling an input Rational with pinned dependency H@1, and observe an authorized return of 2/3 for 1/3. Replace the installed H@1 proof with only H@2 while leaving the invocation unchanged; refuse without interpreter entry or rebinding. Also run with only G1-V qualified; require unsupported with zero procedure dispatch. Compare profile disposition, dependency proof, invocation and public release counts independently of the SDL-TS1 and SDL-V1 syntax controls.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R102-L06-3 retain exact P052/PEX1 interpreter target, canonical H@1 proof and typed input Rational 1/3. Independent expected return 2/3 only on fully qualified authorized path; H@2 substitution and G1-V-only controls each produce zero interpreter entry. Missing entry or publication witness is Incomplete, and accepted SDL grammar cannot fill either hook.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Wire after samueldb-extension-api/src/pure_validation.rs and samueldb-extension-api/src/pure_eval.rs accept exact qualified PEX1 dependency/expansion context and SDL procedure profile explicitly delegates to that path. Load independent expected Rational and stale digest cases before interpreter entry. Qualification consumes classification, execution and release counts separately; missing profile, digest admission or entry witness blocks signoff, not fallback into G1-V or arbitrary host evaluation.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R102-L06-3: exact H@1 approved e1 calling with 1/3 yields 2/3; H@2 substitution, revoked proof or G1-V-only unsupported control must not enter interpreter. Reached implicit rebind/dispatch is Fail; missing call/deny output counter is Incomplete. Keep typed argument and dependency fingerprints, drain owned interpreter resources, rerun in exact admitted P052/PEX1 mode rather than enabling procedure in pilot.

## Master clause reconciliation R120 M40-015

[Pinned master clause M40-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2816-L2816) · [Reconciliation register](../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m40-015). Reviewed-partial; design only, runtime NotRun.

Under independently admitted P052/PEX1 exact helper evaluating (1/3)+(1/3), instrument arithmetic/application grants separately from graph expansion. Allow full-reference control ending in 2/3, then one-under operational grant after approved expansion must produce typed ResourceExhausted with no successful return. Missing supported procedure/profile refuses earlier; no exponent expansion or ambient compute may satisfy the exhausted operation.

## Release qualification relevance R123

[Named release boundaries](../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later explicit P052/PEX1 invocation profile, not implied by SDL parse or G1-V typed operations. Need exact pure compile/effect scope, immutable dependency and qualified budgets and final authority. Missing any means zero interpreter dispatch or result release, with no ambient callable or default latest dependency. Procedure proof cannot establish authorization for other effects.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Exercise declared P052 only through admitted pure validation/evaluation in samueldb-extension-api/src/pure_validation.rs and samueldb-extension-api/src/pure_eval.rs, using fixture-owned exact typed args and approved pinned helper digest. Runner cannot substitute an evaluator, inject arbitrary host callable or relink stale H@1 to H@2. Missing qualified profile or entry/release witness stops as Unsupported/Incomplete with no eligible output.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR21 fixture: qualified P052/PEX1 H@1 doubles Rational 1/3 to expected 2/3, with independently bounded transitive expansion. Same-signature H@2-only registry or one-short verified admission grant causes zero interpreter entry. Retain lowering/effect register, pinned profile and helper digest, fuel/accounting and actual release counter; G1-V without P052 is separately unsupported. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L64: literal candidate | Review context |
| Ownership | L66: Dependency and authority boundary R130 | Review section |
| Does not own | L66: Dependency and authority boundary R130 | Review section |
| Requirements | L22: literal candidate | Review context |
| Invariants | L52: literal candidate | Review context |
| Dependencies | L42: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R087 | Review section |
| Behaviour | L16: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/sdl_bounded_procedure.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L3: literal candidate | Review context |
| Determinism | L40: literal candidate | Review context |
| Resource safety | L6: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R116 | Review section |
| Recovery | L48: Failure decisions R116 | Review section |
| Serialization | L46: literal candidate | Review context |
| Compatibility | L60: Release qualification relevance R123 | Review section |
| Observability | L36: Implementation sign-off evidence R104 | Review section |
| Testing | L1: Contract: tests/integration/sdl_bounded_procedure.rs | Review section |
| Acceptance criteria | L24: Implementation acceptance R096-TESTS-21 | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-D98927E45CB2886F69B3-17CB705FB6 | 5 | evidence_group |
| TEST-D98927E45CB2886F69B3-9A4EC0A2BE | 36 | evidence_group |
| TEST-D98927E45CB2886F69B3-E92D4DB7BD | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–18, Implementation handoff R087; L17: Register a static pure exact helper and two call sites. Under upper expansion work equal to first complete inlined count, admitted execution may return exact value. At one less grant, refuse before interpretation rather than partial return. Two calls stay separately charged even if results coincide; emit resolved immutable dependency and preflight vs execution evidence. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L67–72, Dependency and authority boundary R130; L71: Exercise declared P052 only through admitted pure validation/evaluation in samueldb-extension-api/src/pure_validation.rs and samueldb-extension-api/src/pure_eval.rs, using fixture-owned exact typed args and approved pinned helper digest. Runner cannot substitute an evaluator, inject arbitrary host callable or relink stale H@1 to H@2. Missing qualified profile or entry/release witness stops as Unsupported/Incomplete with no eligible output.; existing IDs TEST-D98927E45CB2886F69B3-E92D4DB7BD | Review applicability and completeness |
| Failure/recovery | L49–54, Failure decisions R116; L53: R102-L06-3: exact H@1 approved e1 calling with 1/3 yields 2/3; H@2 substitution, revoked proof or G1-V-only unsupported control must not enter interpreter. Reached implicit rebind/dispatch is Fail; missing call/deny output counter is Incomplete. Keep typed argument and dependency fingerprints, drain owned interpreter resources, rerun in exact admitted P052/PEX1 mode rather than enabling procedure in pilot. | Review applicability and completeness |
| Acceptance evidence | L73–79, Implementation evidence packet R134; L77: WR21 fixture: qualified P052/PEX1 H@1 doubles Rational 1/3 to expected 2/3, with independently bounded transitive expansion. Same-signature H@2-only registry or one-short verified admission grant causes zero interpreter entry. Retain lowering/effect register, pinned profile and helper digest, fuel/accounting and actual release counter; G1-V without P052 is separately unsupported. NotRun.; existing IDs TEST-D98927E45CB2886F69B3-E92D4DB7BD | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

SDL bounded procedure fixture tests static pure lowering, exact pinned helper dependency, pre-dispatch expansion accounting and current release.

Controlling and related design paths: [207-p052-bounded-sdl-pure-procedures.md](../../docs/implementation/207-p052-bounded-sdl-pure-procedures.md).

### Normative behaviour and paired acceptance

**REQ-D98927E45CB2886F69B3-R154-01.** Pinned helper digest MUST NOT be replaced by same-name new helper without revalidation.

**TEST-D98927E45CB2886F69B3-R154-01 (NotRun; verifies REQ-D98927E45CB2886F69B3-R154-01).** NotRun: Register H@1 digest A and caller referencing A; replace H with H@2 digest B; assert old caller never runs B and refuses if A unavailable.

**REQ-D98927E45CB2886F69B3-R154-02.** Transitive expansion MUST be admitted before execution and cancelled private result MUST NOT publish.

**TEST-D98927E45CB2886F69B3-R154-02 (NotRun; verifies REQ-D98927E45CB2886F69B3-R154-02).** NotRun: Use one exact pure helper invoked twice; set expansion grant one below required count and assert no runner; with sufficient grant cancel after value computation, assert no result or ambient effect.

### Applicability and remaining decisions

Pure bounded SDL harness drives official qualified interfaces; no general execution permission.

**Open before D4:** Lowering, resource accounting, cancellation and provider qualification remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
