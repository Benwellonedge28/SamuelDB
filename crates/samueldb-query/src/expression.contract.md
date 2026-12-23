---
document_id: "SDB-DOC-E5964F022C9083F64D51"
title: "Rust contract: crates/samueldb-query/src/expression.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 221
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/expression.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/expression.contract.md"
implementation_path: "crates/samueldb-query/src/expression.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E5964F022C9083F64D51-813FFB0E44","REQ-E5964F022C9083F64D51-6D2BA34116","REQ-E5964F022C9083F64D51-R153-01","REQ-E5964F022C9083F64D51-R153-02","REQ-E5964F022C9083F64D51-R164-01","REQ-E5964F022C9083F64D51-R192-01","REQ-E5964F022C9083F64D51-R194-01","REQ-E5964F022C9083F64D51-R215-01","REQ-E5964F022C9083F64D51-R216-01","REQ-E5964F022C9083F64D51-R221-JOIN-01"]
test_ids: ["TEST-E5964F022C9083F64D51-A2E94225D0","TEST-E5964F022C9083F64D51-25FC8B2EAD","TEST-E5964F022C9083F64D51-D7459C4D65","TEST-E5964F022C9083F64D51-R153-01","TEST-E5964F022C9083F64D51-R153-02","TEST-E5964F022C9083F64D51-R164-01","TEST-E5964F022C9083F64D51-R192-01","TEST-E5964F022C9083F64D51-R194-01","TEST-E5964F022C9083F64D51-R215-01","TEST-E5964F022C9083F64D51-R216-01","TEST-E5964F022C9083F64D51-R221-JOIN-01"]
referenced_requirement_ids: ["F17","F59","F62","F66","P099"]
prior_document_sha256: "417ea4f828087f3c27ec9718c071269eb7cb5953fefbd5538cea49ff86f21a88"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1909fe9d80cdb03121f7764365f6ec4f40b18fb178b34078650efa91708a50eb"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E5964F022C9083F64D51-813FFB0E44","REQ-E5964F022C9083F64D51-6D2BA34116"],"dependency":["TEST-E5964F022C9083F64D51-D7459C4D65"],"verification":["TEST-E5964F022C9083F64D51-D7459C4D65"]}}
paired_requirement_tests: [{"requirement":"REQ-E5964F022C9083F64D51-R153-01","test":"TEST-E5964F022C9083F64D51-R153-01","status":"NotRun"},{"requirement":"REQ-E5964F022C9083F64D51-R153-02","test":"TEST-E5964F022C9083F64D51-R153-02","status":"NotRun"},{"requirement":"REQ-E5964F022C9083F64D51-R164-01","test":"TEST-E5964F022C9083F64D51-R164-01","status":"NotRun"},{"requirement":"REQ-E5964F022C9083F64D51-R192-01","test":"TEST-E5964F022C9083F64D51-R192-01","status":"NotRun"},{"requirement":"REQ-E5964F022C9083F64D51-R194-01","test":"TEST-E5964F022C9083F64D51-R194-01","status":"NotRun"},{"requirement":"REQ-E5964F022C9083F64D51-R215-01","test":"TEST-E5964F022C9083F64D51-R215-01","status":"Pass"},{"requirement":"REQ-E5964F022C9083F64D51-R216-01","test":"TEST-E5964F022C9083F64D51-R216-01","status":"Pass"},{"requirement":"REQ-E5964F022C9083F64D51-R221-JOIN-01","test":"TEST-E5964F022C9083F64D51-R221-JOIN-01","status":"Pass"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r215_evidence: {"scope":"independent private Q0 structural source fixture; no active Query package","status":"Pass","live_Q0_runtime":"NotRun","broader_maturity":"unchanged"}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
---

# Rust contract: crates/samueldb-query/src/expression.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/expression.rs` · **Owner:** [query authority](../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../docs/implementation/features/F17.md), [F59](../../../docs/implementation/features/F59.md), [F62](../../../docs/implementation/features/F62.md), [F66](../../../docs/implementation/features/F66.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Registered component fields/operators and numeric context → checked combined value or typed operation

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify component compatibility, preserve multiplicity/order policy and check work before combination

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue or Unsupported before materializing huge result

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Mismatched dimensions/default contexts reject while exact shape remains equal
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact binary SQL set operations (R077)

Set tuple classes compare ordered exact typed fields with registered comparator; two NULLs in corresponding typed slot belong to one class, one NULL and one non-NULL do not. Denied/Missing are not values in this profile. Require projection compatibility before using hash; always refine collisions.

## Exact observations and bounded native execution (R082)

Authorize and type-check both operands before evaluation, then respect the admitted profile's evaluation schedule and exact numeric context. In SQL0 UNKNOWN AND FALSE is FALSE, while FALSE AND a runtime comparator step never executes that step; denied or ill-typed operand still fails in binding. An optimizer must not move a runtime failure into a branch the reference would not evaluate.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M15-036](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m15-036).

Bind an explicit numeric conversion to source/target descriptor and exactness contract during analysis; application either yields exact converted value, qualified rounded value with status, or typed refusal. A bound exact Rational→Integer operation cannot accept 3/2 by truncation; a separately registered rounded operation does not inherit permission to appear in an exact sort key.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input FullyBoundPredicate and AuthorizedTypedRow; output TRUE/FALSE/UNKNOWN or evaluation failure under SQL0. Bind all branches first, then evaluate left-to-right with FALSE AND and TRUE OR skips only; UNKNOWN still evaluates the right. Drop temporary intermediate on error, never reinterpret a malformed stored cell as Null. Fixture: UNKNOWN OR TRUE gives TRUE; a malformed evaluated comparator input gives error.

## Paired interface R093 · Q16

[Integration rule Q16](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q16) · [Counterpart](../../../crates/samueldb-query/src/execution/document_path.contract.md).

Q16 consumer of qualified document-path values. Only selected document expressions can consume Missing explicitly; absence cannot default through ordinary SQL Null behavior. Validate input role and authorized evaluation before returning derived predicate truth. Fixture: IS MISSING distinguishes absent from present Null; unexpected cross-profile Missing refuses rather than evaluating as SQL UNKNOWN.

## Implementation acceptance R094-QUERY-12

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A12 bind all, evaluate only qualified branches. Use SQL0 FALSE AND expression whose typed comparison will consume work, and UNKNOWN AND same expression under matching authorized context. Both branches must bind at admission; false left skips runtime right, UNKNOWN evaluates it. Negative control remove right field-use grant: both bind attempts refuse despite any apparent short-circuit. Record branch evaluation count, not private operand.

## End-to-end schedule R101-Q03-2

[Implementation schedule Q03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q03) · [Step 1](../../../crates/samueldb-query/src/parameter.contract.md#end-to-end-schedule-r101-q03-1) · [Step 3](../../../crates/samueldb-query/src/execution/filter.contract.md#end-to-end-schedule-r101-q03-3). Documentary acceptance only; not executed.

Q03 role 2. Under bound admitted expression use SQL0 left-to-right short circuit: FALSE flag skips exact comparison; UNKNOWN flag needs right side and exact typed calculation, never floating coercion. Control malformed evaluated right operand is failure rather than Null; a genuinely skipped evaluated-side error is not invented. Keep truth/error and attempted comparison count private to scoped fixture.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Record qualified branch evaluation count, typed operands, exact result truth state and error disposition for SQL0 short-circuit. Independent three-valued oracle skips right operand when FALSE determines AND but evaluates when UNKNOWN leaves outcome undecided. Binding must authorize both roles first; invented unknown from malformed evaluated input or hidden-role shortcut blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Accept fully bound typed operands and exact operator/short-circuit rules from admitted frontend/binder plus qualified numeric/types dependencies. Evaluate only authorized role views, keeping typed error distinct from legitimate unknown and handing scalar outcome privately to owner. Unsupported conversion/comparator or role mismatch refuses before evaluating affected operand; no execution through parser, host floats, ambient collation or runtime extension fallback.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Qualified SQL0 FALSE AND can short-circuit runtime right only after full typed/authorized bind, while UNKNOWN AND may require right evaluation. Actual comparator corruption or invalid typed operand is not FALSE or UNKNOWN; discard expression scratch and private envelope according to owner. Retry requires corrected qualified input under same cut/scope or explicit fresh request, never implicit smoothing invalid value to Null or skipping required checks.

## Master clause reconciliation R119 M39-147

[Pinned master clause M39-147](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2652-L2652) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-147). Reviewed-partial; design only, runtime NotRun.

Qualified SQL0 expression evaluation separates true typed UNKNOWN from a missing mandatory operand or malformed stored cell. Full typing and field-use checks apply even when selected short-circuit skips runtime branch. Refuse a required failed computation rather than flattening it into ordinary predicate false or returning a result ordered under guessed context.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified SQL0/SDL-0 expression semantics over independently admitted typed source; G1-V exact type operations do not require frontend expression execution. Runtime truth table, authorized short-circuit with all roles bound and typed error-vs-UNKNOWN controls block release until independently witnessed. While unqualified no adapter filter evaluation or substituted implicit casts; typed baseline remains separate.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use bound exact types/numeric contexts and authorized model role access through approved query interfaces; neither syntax parser nor extension/provider direct edge can grant operators semantic meaning. Query evaluation owns private truth/value result but not mutation or visibility grant. Missing qualified comparator or failed exact calculation refuses according to profile rather than 'unknown' substituted for an error or approximate host computation.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Qualified SQL0 parse/bind of FALSE AND exact-comparison and UNKNOWN AND same-comparison against compatible authorized row. Independent three-valued oracle demands no right runtime evaluation for false left and appropriate right evaluation for UNKNOWN. Hard bind still checks denied operand use in both forms. Retain actual evaluation counters, safe predicate/state outcome and no dynamic unsupported conversion.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-012

**Sparse decimal comparison query.**

- **Input and exact expected result:** Later qualified SQL0 Decimal predicate with E=10^45 compares 123×10^(E−2) < 124×10^(E−2) true by identical exponent and smaller coefficient; negate both, comparison reverses. Neither operand string is expanded; bound typed Decimal args preserve exact order
- **Scope, failure and reviewer evidence:** E outside admitted work/representation proof may refuse, not become equal via overflow or lose sign. Require exact comparator context and actual outcome, no implicit SQL exponent literal grammar, no Integer/Decimal promotion.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R124 | Review section |
| Observability | L65: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E5964F022C9083F64D51-813FFB0E44 | 12 | requirement_group |
| REQ-E5964F022C9083F64D51-6D2BA34116 | 17 | requirement_group |
| TEST-E5964F022C9083F64D51-A2E94225D0 | 22 | evidence_group |
| TEST-E5964F022C9083F64D51-25FC8B2EAD | 65 | evidence_group |
| TEST-E5964F022C9083F64D51-D7459C4D65 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R085; L46: Input FullyBoundPredicate and AuthorizedTypedRow; output TRUE/FALSE/UNKNOWN or evaluation failure under SQL0. Bind all branches first, then evaluate left-to-right with FALSE AND and TRUE OR skips only; UNKNOWN still evaluates the right. Drop temporary intermediate on error, never reinterpret a malformed stored cell as Null. Fixture: UNKNOWN OR TRUE gives TRUE; a malformed evaluated comparator input gives error. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Verify component compatibility, preserve multiplicity/order policy and check work before combination; existing IDs REQ-E5964F022C9083F64D51-813FFB0E44, REQ-E5964F022C9083F64D51-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R128; L100: Use bound exact types/numeric contexts and authorized model role access through approved query interfaces; neither syntax parser nor extension/provider direct edge can grant operators semantic meaning. Query evaluation owns private truth/value result but not mutation or visibility grant. Missing qualified comparator or failed exact calculation refuses according to profile rather than 'unknown' substituted for an error or approximate host computation.; existing IDs TEST-E5964F022C9083F64D51-D7459C4D65 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R115; L82: Qualified SQL0 FALSE AND can short-circuit runtime right only after full typed/authorized bind, while UNKNOWN AND may require right evaluation. Actual comparator corruption or invalid typed operand is not FALSE or UNKNOWN; discard expression scratch and private envelope according to owner. Retry requires corrected qualified input under same cut/scope or explicit fresh request, never implicit smoothing invalid value to Null or skipping required checks. | Review applicability and completeness |
| Acceptance evidence | L102–107, Implementation evidence packet R133; L106: Qualified SQL0 parse/bind of FALSE AND exact-comparison and UNKNOWN AND same-comparison against compatible authorized row. Independent three-valued oracle demands no right runtime evaluation for false left and appropriate right evaluation for UNKNOWN. Hard bind still checks denied operand use in both forms. Retain actual evaluation counters, safe predicate/state outcome and no dynamic unsupported conversion.; existing IDs TEST-E5964F022C9083F64D51-D7459C4D65 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E5964F022C9083F64D51-813FFB0E44, REQ-E5964F022C9083F64D51-6D2BA34116 and existing verification identifiers TEST-E5964F022C9083F64D51-D7459C4D65 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Admitted typed operands and numeric context → checked exact value or typed failure.

Controlling and related design paths: [query.md](../../../docs/implementation/crates/query.md) · [parameter.contract.md](parameter.contract.md) · [validation.contract.md](validation.contract.md).

### Normative behaviour and paired acceptance

**REQ-E5964F022C9083F64D51-R153-01.** MUST validate operand compatibility and avoid unstated lossy conversion

**TEST-E5964F022C9083F64D51-R153-01 (NotRun; verifies REQ-E5964F022C9083F64D51-R153-01).** NotRun: combine exact rational 1/3 and unsupported incompatible unit; verify refusal rather than float coercion.

**REQ-E5964F022C9083F64D51-R153-02.** MUST enforce work allowance before materializing combined value

**TEST-E5964F022C9083F64D51-R153-02 (NotRun; verifies REQ-E5964F022C9083F64D51-R153-02).** NotRun: Submit bounded expression whose result has size above admitted work budget; assert explicit exhaustion without materialization or partial value.

### Applicability and remaining decisions

Query expression evaluation, shared numeric/types authority supplies exact semantics.

**Open before D4:** Exact numeric context and resource instrumentation remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Applies only to the selected first G1-V Rust typed one-relation read candidate; no other language/optimizer, format, graph or execution-path semantics are activated.

Controlling design references: [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [347-r051-query-engine-contract.md](../../../docs/implementation/347-r051-query-engine-contract.md).

**REQ-E5964F022C9083F64D51-R164-01.** Reference evaluation MUST use bound exact scalar types and existing comparers, preserve typed Null and supported three-valued results, and evaluate operands in their declared order with guard reachability; only TRUE qualifies a row. No rounding, Null-to-zero conversion, or projection evaluation on rejected rows.

**TEST-E5964F022C9083F64D51-R164-01 (NotRun; verifies REQ-E5964F022C9083F64D51-R164-01).** NotRun: Use rows whose predicate evaluates TRUE, FALSE and UNKNOWN; only TRUE projects. Include FALSE AND a fallible allowed term and UNKNOWN AND the same failing term, checking error reachability and no guessed Boolean result.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [sort.contract.md](execution/sort.contract.md).

**REQ-E5964F022C9083F64D51-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-E5964F022C9083F64D51-R192-01 (NotRun; verifies REQ-E5964F022C9083F64D51-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

K1 exact typed atom normalization only, no generic Bool/NULL/evaluator, host float or Text-to-Integer coercion. Existing Q0 unchanged.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [validation.contract.md](validation.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-E5964F022C9083F64D51-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-E5964F022C9083F64D51-R194-01 (NotRun; verifies REQ-E5964F022C9083F64D51-R194-01).** Text "1" refuses Integer domain; tagged INT "1" qualifies canonical key without expression evaluation.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R215 — Independent private Q0 source candidate

**REQ-E5964F022C9083F64D51-R215-01.** Validate every frozen branch and field reference before evaluation. Use exact numeric and byte comparisons and three-valued Boolean results, iterative checked-depth evaluation, and charged private stack. Accept a private typed value or borrowed-value slice; never infer authorization or reveal hidden fields.

**TEST-E5964F022C9083F64D51-R215-01 (Pass; verifies REQ-E5964F022C9083F64D51-R215-01).** Observed in the independent Rust test harness against the exact Rev214 owner libraries: expression::ast_tests::typed_tree_and_slots_preflight_every_branch; expression::tests::independent_truth_table_and_reachable_error; expression::tests::exact_values_null_and_refused_type_mismatch; expression::branch_budget_tests::depth_and_reached_work_refuse_without_skipped_comparison. Tests cover stable field-use inventory, all truth combinations, skipped runtime work versus reachable failure, exact adjacent wide integers, decimal/rational and binary/text comparisons, declared-type errors and explicit depth refusal.

This is evidence for the stated local structural/evaluation helper only, not a live Q0 read, policy or attempt admission, complete result publication, runtime qualification, provider readiness, or a new build/profile selection. Existing document-level NotRun, historical requirements and outstanding gates remain unchanged. The private candidate source and its associated contract are colocated; the separate scratch test harness is not part of the repository source graph.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-E5964F022C9083F64D51-R216-01.** Expose only inert Q0Operand/Q0Predicate/Q0CompareOp AST types; compiled private expression evaluates exact declared domains and truth semantics in bounded iterative stack. Every branch is checked before actual scan; successful structural and evaluation scratch charges are explicitly settled.

**TEST-E5964F022C9083F64D51-R216-01 (Pass; verifies REQ-E5964F022C9083F64D51-R216-01).** expression::ast_tests::typed_tree_and_slots_preflight_every_branch, expression::tests::independent_truth_table_and_reachable_error, expression::tests::exact_values_null_and_refused_type_mismatch and expression::branch_budget_tests::depth_and_reached_work_refuse_without_skipped_comparison passed.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.


## Revision 221 — exact local SQL-J1 owner integration

**REQ-E5964F022C9083F64D51-R221-JOIN-01.** Reuse existing exact private Boolean/scalar comparison/null kernels from join evaluator with role-specific prebound operands. Visibility is crate-internal only. Native typed Q0 evaluator unchanged. SQL-J1 equality and residual/WHERE all use the same exact scalar comparator and three-valued short-circuit/error semantics; field identity remains role-bound by Join owner, no new public callable or implicit cast.

**TEST-E5964F022C9083F64D51-R221-JOIN-01 (Pass; verifies REQ-E5964F022C9083F64D51-R221-JOIN-01; local scope).** Existing exact Numeric/Boolean tests and Q0 13, SQL0 21, SDL0 16, AGG0 23 (+1 negative), GROUP0 20 (+1 negative), ORDER1 17, join-selected Query 25 (+1 negative) local regressions passed; no actual join source proof follows from expression unit evidence.

Broader SQL-J1 ORDER/LIMIT, cross model, remote/durable, optimizer, partial outputs and hosted publication/CI remain separately gated.
