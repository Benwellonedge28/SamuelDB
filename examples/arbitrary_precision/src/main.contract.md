---
document_id: "SDB-DOC-34D53B17414A1C108430"
title: "Rust contract: examples/arbitrary_precision/src/main.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "examples/arbitrary_precision/src/main.rs"
contract_level: 4
design_path: "examples/arbitrary_precision/src/main.contract.md"
implementation_path: "examples/arbitrary_precision/src/main.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-34D53B17414A1C108430-813FFB0E44","REQ-34D53B17414A1C108430-6D2BA34116","REQ-34D53B17414A1C108430-R148-01","REQ-34D53B17414A1C108430-R148-02","REQ-34D53B17414A1C108430-R165-01","REQ-34D53B17414A1C108430-R193-01","REQ-34D53B17414A1C108430-R195-01","REQ-34D53B17414A1C108430-R196-01"]
test_ids: ["TEST-34D53B17414A1C108430-A2E94225D0","TEST-34D53B17414A1C108430-4F0E64211D","TEST-34D53B17414A1C108430-765BC025D7","TEST-34D53B17414A1C108430-R148-01","TEST-34D53B17414A1C108430-R148-02","TEST-34D53B17414A1C108430-R165-01","TEST-34D53B17414A1C108430-R193-01","TEST-34D53B17414A1C108430-R195-01","TEST-34D53B17414A1C108430-R196-01"]
referenced_requirement_ids: ["F05","F06","F07","F08","P003","P006"]
prior_document_sha256: "88ed8816013852a19f49c8faed7b2cb673e428940faac47e6fe9f378b37a1111"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e7a8fc8cbfe48c3dc9509290fe3dcc879f1eb87432ec16ec6d4fb0930ec3129b"
paired_requirement_tests: [{"requirement":"REQ-34D53B17414A1C108430-R148-01","test":"TEST-34D53B17414A1C108430-R148-01","status":"NotRun"},{"requirement":"REQ-34D53B17414A1C108430-R148-02","test":"TEST-34D53B17414A1C108430-R148-02","status":"NotRun"},{"requirement":"REQ-34D53B17414A1C108430-R165-01","test":"TEST-34D53B17414A1C108430-R165-01","status":"NotRun"},{"requirement":"REQ-34D53B17414A1C108430-R193-01","test":"TEST-34D53B17414A1C108430-R193-01","status":"NotRun"},{"requirement":"REQ-34D53B17414A1C108430-R195-01","test":"TEST-34D53B17414A1C108430-R195-01","status":"NotRun"},{"requirement":"REQ-34D53B17414A1C108430-R196-01","test":"TEST-34D53B17414A1C108430-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Exact constructors, rendering and legal conversion path under an approved host example target."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"Public rounded/complex/interval types and wire encodings remain outside exact example; private Rev194 numeric cells do not expose public examples"}
approved_design_scopes: ["EXAMPLE-ARBITRARY_PRECISION-G1V: D4 scoped; runtime NotRun"]
---

# Rust contract: examples/arbitrary_precision/src/main.rs

**Status:** proposed design; source not included. **Target type:** Synthetic example.  
**Source:** `examples/arbitrary_precision/src/main.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F05](../../../docs/implementation/features/F05.md), [F06](../../../docs/implementation/features/F06.md), [F07](../../../docs/implementation/features/F07.md), [F08](../../../docs/implementation/features/F08.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Portable arbitrary-precision demonstration: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Render and round-trip typed exact values, refuse 1/3 decimal when exact finite decimal required.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Executable examples and independent proof boundaries (R081)

Demonstrate exact round-trip of 10^40+1 and 1/3 with admitted canonical representations. Compare exact finite decimal conversion of 1/8 with refusal for 1/3. Never route through host float or report rounded conversion as exact success.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Under exact typed profile demonstrate 9007199254740993 + 2 = 9007199254740995 without host floating-point or machine-width overflow. In separate case request 1/6 as exact finite decimal and display typed NonTerminating instead of a string suggesting rounded correctness. Record mathematical result and displayed representation separately.

## Paired interface R090 · E01

[Integration rule E01](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#e01) · [Counterpart](../../../crates/samueldb-testkit/src/fixtures.contract.md).

E01 consumer half paired with testkit/fixtures: render observed typed result n/d, require n×24=d×23 and independently require reduced pair (23,24), and refuse exact finite-decimal conversion under sufficient grant. Print unsuccessful conversion as NonTerminating independent of successful rational calculation; short grant control may fail earlier as resource refusal, not falsely prove arithmetic nontermination.

## Implementation acceptance R097-TESTS-01

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D01 positive: add exact Rational 5/12+1/8=13/24 using common denominator 24, then render typed reduced pair; keep exact outcome independent of any requested display scale. Negative: request exact finite Decimal conversion, require NonTerminating rather than a rounded surrogate. Close owned buffers and show no database/provider action; label both the arithmetic and separately admitted conversion result.

## End-to-end schedule R100-V07-1

[Implementation schedule V07](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v07) · [Step 2](../../../tests/integration/rounded_symbolic_and_ad.contract.md#end-to-end-schedule-r100-v07-2) · [Step 3](../../../crates/samueldb-testkit/src/property.contract.md#end-to-end-schedule-r100-v07-3). Documentary acceptance only; not executed.

V07 setup: qualify documentary rational arithmetic fixture x=1/3, polynomial x², exact value 1/9 and derivative 2/3 under separate optional P006. Provide G1-V exact numeric carrier demonstration independently, without suggesting derivatives are built-in by base profile. Expected values are reduced pairs not display-driven. Scenario NotRun.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R100-V07 bind demonstrated profile and exact input 1/3 to independent reduced pair witness, and request P006 only if its own qualified target exists. Expected 1/9 and 2/3 are separate primal/tangent evidence, not rounded strings; failed tangent cannot yield complete gradient. Missing capability or instrumentation explicitly records unqualified/Incomplete as appropriate instead of printing a simulated pass.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build after exact typed arithmetic and conversion owners samueldb-numeric/src/arithmetic.rs and samueldb-numeric/src/conversion.rs admit the selected rational/decimal context. Supply independent reduced expected pairs before invoking only public exact operations; developer-facing example output distinguishes value from conversion outcome. Missing exact carrier or arithmetic profile leaves the case unsupported, never activates P006 or calls native fallback.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R100-V07-1: P006 unadmitted must show Unsupported; rational arithmetic alone does not qualify derivative output. Reached eligible x² control giving a wrong pair, or derivative display after unsupported selection, is Fail. Missing signed-off profile/context/run evidence is Incomplete or NotRun as applicable. Keep typed oracle and target tuple; rerun exact qualified context, freeing private buffers instead of recycling undisclosed partial results.

## Master clause reconciliation R118 M40-008

[Pinned master clause M40-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2809-L2809) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m40-008). Reviewed-partial; design only, runtime NotRun.

Give GCD a separate exact demonstration under admitted integer operators, with 84/−30 yielding gcd 6 and explicit sign-independent divisibility checks 84=14×6 and −30=−5×6. Use independent Euclidean reference remainders 84 mod 30=24, 30 mod 24=6, 24 mod 6=0; show zero input control gcd(0,30)=30 only under declared contract. Example owner differentiates valid operation, unsupported precision context and observed grant refusal.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

The G1-V exact arithmetic example can illustrate signed Integer/Rational/Decimal under qualified selected context; admission owner supplies independent typed value and conversion/refusal evidence. If exact context/carrier unavailable, example remains Unsupported/NotRun, not host-rounding fallback. P003/006, scale-bearing metadata and advanced kernels need own numeric qualification; regenerate observed example evidence when context/profile or public adapter changes.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Call only approved public exact-value operators whose owner semantics are samueldb-numeric/src/arithmetic.rs and samueldb-numeric/src/conversion.rs; a local independent reference calculation may explain expected values but must not masquerade as actual operator output. If exact conversion/context unsupported, display refusal rather than string/host float fallback. No example-defined rounding authority, descriptor registry or unmanaged native path.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP02 exact-number worksheet: independently compute (2^53+1)−2^53=1 and 1/3+1/6=1/2 in named exact types, with finite Decimal conversion of 1/2 producing 0.5. Separate representable conversion from 1/3 nontermination. Retain admitted profile, canonical typed outputs vs formatted messages and observed external-call count, not present reference values as run results. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-004

**Gcd and rational cancel.**

- **Input and exact expected result:** G1-V rational product (2^128/3)·(3/2^128) gives canonical 1/1; each input denominator is positive and individually reduced. Construct independent integer cross-product equality and canonical reduced-pair witness, not output of same multiplying engine.
- **Scope, failure and reviewer evidence:** Too-small GCD/limb grant can refuse but never return rounded 1 or unchecked unreduced bytes. Example records admitted arithmetic context, post-normalization pair and separate exact versus display status; no optional arbitrary rounding or benchmark claim. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-34D53B17414A1C108430-813FFB0E44 | 12 | requirement_group |
| REQ-34D53B17414A1C108430-6D2BA34116 | 17 | requirement_group |
| TEST-34D53B17414A1C108430-A2E94225D0 | 22 | evidence_group |
| TEST-34D53B17414A1C108430-4F0E64211D | 55 | evidence_group |
| TEST-34D53B17414A1C108430-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Public synthetic example drives G1-V exact scalar construction and operations only, displays typed values plus qualified refusal. No actual storage, app or remote deployment is required; example never acts as independent numeric or type authority.

Controlling and related design paths: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [conversion.contract.md](../../../crates/samueldb-numeric/src/conversion.contract.md).

### Normative behaviour and paired verification

**REQ-34D53B17414A1C108430-R148-01.** MUST demonstrate exact adjacent wide integer distinction and explicit typed decimal/rational paths without host float conversions or hidden precision ceiling. Print mathematical and declared presentation metadata separately; output is example evidence, not storage proof.

**TEST-34D53B17414A1C108430-R148-01 (NotRun; verifies REQ-34D53B17414A1C108430-R148-01).** Construct 9007199254740992 and 9007199254740993, subtract to get 1; build Decimal 12.30 normalized as 123×10^-1 with explicit scale 2 outside CV1; Rational 6/-8 reduces -3/4. Round-trip using admitted exact types and compare independent expected value.

**REQ-34D53B17414A1C108430-R148-02.** MUST show unsupported/exhausted/exact-nonterminating outcomes explicitly and avoid activating optional profile, durability or remote listener just to run sample. Cleanup finite scratch on failure without truncating values.

**TEST-34D53B17414A1C108430-R148-02 (NotRun; verifies REQ-34D53B17414A1C108430-R148-02).** Request exact decimal 1/3 and observe NonTerminating when proof completes; then restrict a finite grant to force ResourceExhausted when expansion cannot be admitted. Explain typed refusal rather than substituting float. No data path writes or network calls.

### Applicability and open decisions

Only example presentation and test invocation; no currency/accounting-specific semantics, provider or runtime authority.

**Open before D4:** Actual public Rust API, build manifest dependencies and output status details await implementation and profile fixture qualification.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 165 — Parallel owner-contract reconciliation

Scope is documentary only. Preserve the existing dependency graph, active typed Rust cell, exact scalar owner semantics, all prior modes and companion IDs. This does not enable SQL0, SDL0 or any optional numerical profile.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md).

**REQ-34D53B17414A1C108430-R165-01.** Example descriptions MUST separate exact integer/decimal/rational reference values from optional-profile unsupported, checked grant refusal and exact nontermination. No demonstration may imply automated execution by parser, newly enabled engine profile or optional precision backend.

**TEST-34D53B17414A1C108430-R165-01 (NotRun; verifies REQ-34D53B17414A1C108430-R165-01).** NotRun: Use design-only fixtures for huge exact decimal, Rational 1/3, insufficient work grant and optional BigFloat without qualification; state the four different outcomes and mark each fixture NotRun.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Use only the admitted exact Integer/Decimal/Rational value constructors; the demonstration owns rendering and fixture identity rather than type conversion or numeric authority. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. The synthetic example is not evidence of a production guarantee.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [F05.md](../../../docs/implementation/features/F05.md) · [F06.md](../../../docs/implementation/features/F06.md) · [F07.md](../../../docs/implementation/features/F07.md) · [F08.md](../../../docs/implementation/features/F08.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../../docs/implementation/421-r090-paired-interface-boundary-review.md).

**REQ-34D53B17414A1C108430-R193-01.** For each supported exact value the transcript MUST preserve its type and magnitude and distinguish nonterminating decimal conversion from a rounded result.

**TEST-34D53B17414A1C108430-R193-01 (NotRun; verifies REQ-34D53B17414A1C108430-R193-01).** Render Integer 9007199254740993, Rational 1/3, and Decimal 1.25; compare against handwritten numerator/denominator or digits, not the renderer's own parse output. Attempt 1/3 to exact finite Decimal; no approximate value or result success on failure. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Exact constructors, rendering and legal conversion path under an approved host example target..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Use owner public checked constructors and parsing/arithmetic/conversion, not an invented numeric carrier or an arbitrary precision CLI. Fixed synthetic typed output record contains case label, exact digit/component text and disposition; no database or provider, no external input. Use independently expected literal values and stage complete result before emitting the synthetic report. Cancel/refusal reports no valid partial calculation. Proposed exact package samueldb-example-arbitrary-precision, existing binary name arbitrary_precision, path src/main.rs in examples/arbitrary_precision/Cargo.toml, native x86_64-unknown-linux-gnu, edition2021, workspace resolver2, feature g1-v defaults off forwarded precisely to each selected owner. Normal direct edges numeric, resource, error; no dev, build, external or macro edges, no auto-discovery or new source path. All transitive roles inherit the already approved G1-V owner graph, no workspace feature union or testkit runtime reachability. A new example package is a distinct selected build cell, not a dependency of the existing embedded runtime.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [lib.contract.md](../../../crates/samueldb-numeric/src/lib.contract.md) · [parsing.contract.md](../../../crates/samueldb-numeric/src/parsing.contract.md) · [conversion.contract.md](../../../crates/samueldb-numeric/src/conversion.contract.md).

**REQ-34D53B17414A1C108430-R195-01.** The selected exact example MUST preserve signed magnitude and rational/decimal identities and report nonterminating decimal conversion distinctly, not silently round.

**TEST-34D53B17414A1C108430-R195-01 (NotRun; verifies REQ-34D53B17414A1C108430-R195-01).** NotRun: parse ASCII -0 and 1361129467683753853853498429727072845947, verify expected zero and exact magnitude; use owner Rational 6/-8 -> -3/4 and exact finite conversion 1/8 -> 0.125; 1/3 -> NonTerminating. Compare digits and rational components to independent constants and expected result boundaries, inspect exact owner charges disposed on refusal. No CV1 transport or wider numeric type activation.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** Public rounded/complex/interval types and wire encodings remain outside exact example; private Rev194 numeric cells do not expose public examples.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion examples/arbitrary_precision/src/main.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): EXAMPLE-ARBITRARY_PRECISION-G1V. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-34D53B17414A1C108430-R196-01.** Preserve exact approved role examples/arbitrary_precision/src/main.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-34D53B17414A1C108430-R196-01 (NotRun; verifies REQ-34D53B17414A1C108430-R196-01).** RV196-APPROVAL: compare exact examples/arbitrary_precision/src/main.contract.md membership and scope EXAMPLE-ARBITRARY_PRECISION-G1V with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 233 — Isolated exact numerical example implementation candidate

The existing registered source is now present and compiles in the separately selected exact EXAMPLE-ARBITRARY_PRECISION-G1V fixture. The synthetic entry delegates parsing, canonical arithmetic and conversion to Numeric with actual Resource custody, comparing independently fixed limb vectors and checking zero outstanding held quantities before any transcript. The seven fixed lines are fixture evidence, not a general-purpose formatter. No provider, external data, new semantic limit, public BigFloat, rounded result or live service is selected. A default-off invocation refuses. The scratch manifest identifies the exact three approved owner edges; workspace/lock changes are not admitted in this revision.

Selected evidence: the actual isolated binary emitted canonical zero, 2^130+123, 2^53+1, normalized -3/4 and finite 0.125; 1/3 returned NonTerminating and a one-unit-work parse returned ResourceExhausted. The registered inline oracle, strict Clippy and default-off compilation passed. Wider R195 target integration remains NotRun (no active repository example manifest).
