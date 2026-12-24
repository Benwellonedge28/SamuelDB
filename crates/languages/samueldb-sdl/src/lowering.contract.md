---
document_id: "SDB-DOC-3B522742CF369F53A8FA"
title: "Contract: crates/languages/samueldb-sdl/src/lowering.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 12
package_revision: 237
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/languages/samueldb-sdl/src/lowering.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/lowering.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/lowering.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3B522742CF369F53A8FA-7F3E86DD5E","REQ-3B522742CF369F53A8FA-R153-01","REQ-3B522742CF369F53A8FA-R153-02","REQ-3B522742CF369F53A8FA-R165-01","REQ-3B522742CF369F53A8FA-R167-01","REQ-3B522742CF369F53A8FA-R168-01","REQ-3B522742CF369F53A8FA-R169-01","REQ-3B522742CF369F53A8FA-R194-01","REQ-3B522742CF369F53A8FA-R219-01","REQ-3B522742CF369F53A8FA-R221-01","REQ-3B522742CF369F53A8FA-R236-01","REQ-3B522742CF369F53A8FA-R237-01"]
test_ids: ["TEST-3B522742CF369F53A8FA-822A5B4516","TEST-3B522742CF369F53A8FA-CA0B7888D9","TEST-3B522742CF369F53A8FA-9F9797D6C9","TEST-3B522742CF369F53A8FA-R153-01","TEST-3B522742CF369F53A8FA-R153-02","TEST-3B522742CF369F53A8FA-R165-01","TEST-3B522742CF369F53A8FA-R167-01","TEST-3B522742CF369F53A8FA-R168-01","TEST-3B522742CF369F53A8FA-R169-01","TEST-3B522742CF369F53A8FA-R194-01","TEST-3B522742CF369F53A8FA-R219-01","TEST-3B522742CF369F53A8FA-R221-01","TEST-3B522742CF369F53A8FA-R236-01","TEST-3B522742CF369F53A8FA-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "effb8aa529f25a1827b20c0469cb4e79aaa2d16a84271676980017b53ef1b86d"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bb2645d69e3fa5e893dcdc33df06c011059c0cacc47ec4232d57c0779127f686"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-3B522742CF369F53A8FA-7F3E86DD5E","TEST-3B522742CF369F53A8FA-822A5B4516"],"dependency":["TEST-3B522742CF369F53A8FA-9F9797D6C9"],"verification":["TEST-3B522742CF369F53A8FA-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-3B522742CF369F53A8FA-R153-01","test":"TEST-3B522742CF369F53A8FA-R153-01","status":"NotRun"},{"requirement":"REQ-3B522742CF369F53A8FA-R153-02","test":"TEST-3B522742CF369F53A8FA-R153-02","status":"NotRun"},{"requirement":"REQ-3B522742CF369F53A8FA-R165-01","test":"TEST-3B522742CF369F53A8FA-R165-01","status":"NotRun"},{"requirement":"REQ-3B522742CF369F53A8FA-R167-01","test":"TEST-3B522742CF369F53A8FA-R167-01","status":"NotRun"},{"requirement":"REQ-3B522742CF369F53A8FA-R168-01","test":"TEST-3B522742CF369F53A8FA-R168-01","status":"NotRun"},{"requirement":"REQ-3B522742CF369F53A8FA-R169-01","test":"TEST-3B522742CF369F53A8FA-R169-01","status":"NotRun"},{"requirement":"REQ-3B522742CF369F53A8FA-R194-01","test":"TEST-3B522742CF369F53A8FA-R194-01","status":"NotRun"},{"requirement":"REQ-3B522742CF369F53A8FA-R219-01","test":"TEST-3B522742CF369F53A8FA-R219-01","status":"Pass"},{"requirement":"REQ-3B522742CF369F53A8FA-R221-01","test":"TEST-3B522742CF369F53A8FA-R221-01","status":"NotRun"},{"requirement":"REQ-3B522742CF369F53A8FA-R236-01","test":"TEST-3B522742CF369F53A8FA-R236-01","status":"NotRun"},{"requirement":"REQ-3B522742CF369F53A8FA-R237-01","test":"TEST-3B522742CF369F53A8FA-R237-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
---

# Contract: crates/languages/samueldb-sdl/src/lowering.rs

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: sdl. [Parent contract](../../../../docs/implementation/crates/sdl.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
SDL syntax to unbound surface request.

## Behavior and authority
Map normalized parsed shape and exact literal constructors, keep edition and semantic profile explicit. Defer numeric evaluation, name resolution and authorization to shared binder.

## Acceptance
No approximate numeric coercion or inferred authority; compare UIR through independent application tests.

## Exact source and dialect boundary (R078)

Resolve an explicit edition/profile and retain origin slices while lowering admitted Value, Missing, Null and error states to UIR. Unknown required AST nodes refuse without catalog edits or execution; no default substitution.

## Implementation handoff R085

[Build order and qualification evidence](../../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input FrozenSDL0Ast and RegisteredGrammarVersion; output neutral syntax-level request retaining names, role order and exact literal/parameter syntax. Normalize only declared equivalent spellings and send to query binder for scope/type; no executing adapter code or defaulting precision. Failure returns no fragment. Fixture: distinct projected columns retain order; a result shape outside the profile refuses rather than roughly lowering to SQL.

## Paired interface R089 · Q01

[Integration rule Q01](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q01) · [Counterpart](../../../../crates/languages/samueldb-sdl/src/parser/statement.contract.md).

Q01 · Consumer of SDL parser/statement. Require one certified complete AST for the selected grammar tag before syntax-only normalization. A parser result transfers syntax, not scope, catalog access or numeric coercion rights. Produce one inert request preserving clause roles; if AST profile mismatches, refuse without binder invocation. Fixture: projection id,label retains exact order; wrong-edition AST does not reach binder.

## Implementation acceptance R096-QUERY-20

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C20 syntax-only exact literal. In qualified SDL-0 lower one fully parsed read containing admitted exact Decimal text to inert request preserving literal role and decimal exactness for later binder. Replay with a mismatched grammar/profile on same tree; refuse before shared semantic bind rather than approximate or reinterpret grammar. Evidence is only syntax manifest/spans, zero storage calls in both.

## End-to-end schedule R098-Q01-2

[Implementation schedule Q01](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q01) · [Step 1](../../../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#end-to-end-schedule-r098-q01-1) · [Step 3](../../../../crates/samueldb-query/src/validation.contract.md#end-to-end-schedule-r098-q01-3). Documentary acceptance only; not executed.

Q01/2 normalize. Consume only Q01's full admitted AST and emit inert read roles retaining typed expression/reference, selected id and limit 1 in that order of declared roles. If profile/edition changes before handoff, refuse and release AST normalization scratch without retrying another frontend. Evidence separates immutable unbound request from authorization or snapshot witness.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use a fixture-owned role list for Q01 containing its typed expression/reference, selected id and LIMIT 1, in declared order. The lowering owner must pair the unbound output with a control where profile/edition changes before handoff, recording no output and released normalization scratch. Reusing the old tree under new rules, acquiring a snapshot or auto-retrying another frontend blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require the parser/AST owner's sealed source and edition-tagged read tree before normalizing typed references and ordered projection/limit roles. Forward only the exact unbound shape to the common query binder, not authorization, provider eligibility or a snapshot. If the selected profile changes before handoff, drop scratch and refuse instead of reinterpreting the tree or dispatching another frontend.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A same-edition completed read can normalize ordered projection and cap roles to unbound input. A stale profile selection or incomplete tree stops before the binder, with no alternate query attempt, snapshot or sensitive descriptor shown. Release normalization scratch and rebuild from the source under the newly selected qualified edition, never re-label old syntax as a new grammar result.

## Master clause reconciliation R117 M15-036

[Pinned master clause M15-036](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L865-L865) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-036). Reviewed-partial; design only, runtime NotRun.

Normalize only the selected SDL read's inert roles and retain exact tagged numeric literal/parameter semantics for shared binding. Do not downcast Decimal or Rational to machine float, infer context, or rewrite values to make an unsupported conversion appear valid. Binding owns authorized conversion or refusal.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

For SDL-0 require the lowerer's same-edition inert normalization and the shared binder owner's verification of exact roles and authority separation. A scope-bearing handle, changed literal semantics or fallback re-lowering under another language stops release. Keep this frontend path unavailable if its dependency proof is missing; G1-V typed query inputs are independently admitted.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Consume a sealed same-edition SDL syntax tree and emit the existing neutral unbound roles, using the permitted language-api/resource/error seams only. Don't import the query planner, numeric evaluator or storage provider to decide coerced values, physical plan or snapshot. The shared binder owns those decisions; unrepresentable semantics must be refused instead of computing them in the frontend.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Normalize EOF-sealed SDL-0 FROM items WHERE enabled SELECT id LIMIT 1 to inert roles checked against a hand-written role order. Rotate the selected profile before handoff: no old-tree reinterpretation, binder or provider call. Retain exact registry and AST source identities, expected/actual role witness and rejection-stage marker.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-009

**Sdl denominator zero.**

- **Input and exact expected result:** For allowed Rational x and RHS RAT "100000000000000000000/300000000000000000000", preserve exact unbound roles and check shared bind's normalized 1/3 independently. Substituting denominator 0 cannot yield a bound value.
- **Scope, failure and reviewer evidence:** A numeric refusal grants no plan, provider access or approximate substitute. Separate original tag/lexeme and unbound transfer from authoritative normalization/error observation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope | Review section |
| Ownership | L8: Behavior and authority | Review section |
| Does not own | L8: Behavior and authority | Review section |
| Requirements | L8: Behavior and authority | Review section |
| Invariants | L58: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R109 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R085 | Review section |
| Behaviour | L8: Behavior and authority | Review section |
| Integration | L18: Implementation handoff R085 | Review section |
| Concurrency | L40: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L56: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L54: Failure decisions R113 | Review section |
| Recovery | L54: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R123 | Review section |
| Observability | L42: Implementation sign-off evidence R105 | Review section |
| Testing | L11: Acceptance | Review section |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L14: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3B522742CF369F53A8FA-7F3E86DD5E | 8 | requirement_group |
| TEST-3B522742CF369F53A8FA-822A5B4516 | 11 | evidence_group |
| TEST-3B522742CF369F53A8FA-CA0B7888D9 | 42 | evidence_group |
| TEST-3B522742CF369F53A8FA-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R085; L23: Input FrozenSDL0Ast and RegisteredGrammarVersion; output neutral syntax-level request retaining names, role order and exact literal/parameter syntax. Normalize only declared equivalent spellings and send to query binder for scope/type; no executing adapter code or defaulting precision. Failure returns no fragment. Fixture: distinct projected columns retain order; a result shape outside the profile refuses rather than roughly lowering to SQL. | Review applicability and completeness |
| Required behaviour | L9–11, Behavior and authority; L10: Map normalized parsed shape and exact literal constructors, keep edition and semantic profile explicit. Defer numeric evaluation, name resolution and authorization to shared binder.; existing IDs REQ-3B522742CF369F53A8FA-7F3E86DD5E, TEST-3B522742CF369F53A8FA-822A5B4516 | Review applicability and completeness |
| Ownership/dependency | L73–78, Dependency and authority boundary R126; L77: Consume a sealed same-edition SDL syntax tree and emit the existing neutral unbound roles, using the permitted language-api/resource/error seams only. Don't import the query planner, numeric evaluator or storage provider to decide coerced values, physical plan or snapshot. The shared binder owns those decisions; unrepresentable semantics must be refused instead of computing them in the frontend.; existing IDs TEST-3B522742CF369F53A8FA-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R113; L59: A same-edition completed read can normalize ordered projection and cap roles to unbound input. A stale profile selection or incomplete tree stops before the binder, with no alternate query attempt, snapshot or sensitive descriptor shown. Release normalization scratch and rebuild from the source under the newly selected qualified edition, never re-label old syntax as a new grammar result. | Review applicability and completeness |
| Acceptance evidence | L79–84, Implementation evidence packet R132; L83: Normalize EOF-sealed SDL-0 FROM items WHERE enabled SELECT id LIMIT 1 to inert roles checked against a hand-written role order. Rotate the selected profile before handoff: no old-tree reinterpretation, binder or provider call. Retain exact registry and AST source identities, expected/actual role witness and rejection-stage marker.; existing IDs TEST-3B522742CF369F53A8FA-9F9797D6C9 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-3B522742CF369F53A8FA-7F3E86DD5E, TEST-3B522742CF369F53A8FA-822A5B4516 and existing verification identifiers TEST-3B522742CF369F53A8FA-9F9797D6C9 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Versioned syntax-to-neutral surface conversion with exact unbound literals preserved.

Controlling and related design paths: [sdl.md](../../../../docs/implementation/crates/sdl.md) · [statement.contract.md](parser/statement.contract.md) · [validation.contract.md](../../../samueldb-query/src/validation.contract.md).

### Normative behaviour and paired acceptance

**REQ-3B522742CF369F53A8FA-R153-01.** MUST carry literal semantic distinctions and explicit edition without invoking numeric evaluation or authority during syntax lowering

**TEST-3B522742CF369F53A8FA-R153-01 (NotRun; verifies REQ-3B522742CF369F53A8FA-R153-01).** NotRun: lower exact decimal source with scale 4 and explicit Null under selected profile; inspect typed inert representations and no evaluator calls

**REQ-3B522742CF369F53A8FA-R153-02.** MUST refuse unknown required syntax nodes instead of dropping them to create a weakly equivalent ordinary request

**TEST-3B522742CF369F53A8FA-R153-02 (NotRun; verifies REQ-3B522742CF369F53A8FA-R153-02).** NotRun: embed unsupported required clause in otherwise valid AST and assert no lowerable ordinary read object

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Scope is documentary only. Preserve the existing dependency graph, active typed Rust cell, exact scalar owner semantics, all prior modes and companion IDs. This does not enable SQL0, SDL0 or any optional numerical profile.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md).

**REQ-3B522742CF369F53A8FA-R165-01.** Lowering MUST preserve field order, scoped symbolic field identities, exact literal family and optional display metadata without treating semantic equality as permission to merge two field occurrences or substitute a numeric family. Unsupported nodes produce refusal, never an empty active plan.

**TEST-3B522742CF369F53A8FA-R165-01 (NotRun; verifies REQ-3B522742CF369F53A8FA-R165-01).** NotRun: Lower equal decimal spellings DEC "1.00" and DEC "1.0" to exact semantic names retaining available source metadata; attempt a Rational substitution and an unknown required node without any execution.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Lowering produces inert supported intent and lexical named-slot mapping. Preserve order, exact values and unsupported clauses as refusals; host constructs existing Q0 capability separately.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md).

**REQ-3B522742CF369F53A8FA-R167-01.** Lowering MUST retain case-sensitive names and explicit field order without granting scope or dropping ORDER BY/LIMIT.

**TEST-3B522742CF369F53A8FA-R167-01 (NotRun; verifies REQ-3B522742CF369F53A8FA-R167-01).** NotRun: $A and $a unequal, projection b,a remains exact. Append valid LIMIT; mapping refuses before admission.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

SDL output is an inert neutral surface via existing language API ownership, not Q0 receipt, provider or auth token. Report exact literal flavor/text and source positions; if current carrier cannot express these losslessly, block rather than create a new local enum or direct numeric dependency. For intended Q0 overlap establish a canonical slot association in the independent binder: first lexical parameter occurrence, ASCII case-sensitive, 1..N; repeated names same immutable typed input; validate supplied map as exact, duplicate-free, no holes/extras. SDL source never does catalog lookup or transfers authority.

Controlling design references: [105-sdl-foundation-and-workspace.md](../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [frontend.contract.md](../../samueldb-language-api/src/frontend.contract.md).

**REQ-3B522742CF369F53A8FA-R168-01.** Lowering MUST retain all admitted syntax and exact surface roles or refuse incomplete carrier/unsupported intersection; owner binding must validate the frozen slot map and authorize fields before any scan.

**TEST-3B522742CF369F53A8FA-R168-01 (NotRun; verifies REQ-3B522742CF369F53A8FA-R168-01).** NotRun: Predicate uses $A, $b, $A, $a in that source order. Expected association A→1,b→2,a→3, exact typed values; replace one earlier operand with unresolved different type, or supply extra $B. Refuse before any Q0, preserving previous source spans.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

The existing-language binder, not the SDL crate, owns typed normalization and the authoritative slot map. Traverse operand occurrences left-to-right in original syntactic order (boolean tree preorder children left before right; comparator left before right); no predicate rewrite before assignment. First ASCII case-sensitive name occurrence creates slot 1..N; duplicates in source reuse; duplicate supplied bindings, missing/extra names, mismatched reuse type or arithmetic slot overflow refuse before Q0. Retain original name/spans independently of internal ordinal.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [request.contract.md](../../samueldb-language-api/src/request.contract.md).

**REQ-3B522742CF369F53A8FA-R169-01.** Lowering MUST deliver neutral exact syntax/spans only; current bridge must fail if the shared inert carrier or host binder cannot recover the same frozen ordering and typed values.

**TEST-3B522742CF369F53A8FA-R169-01 (NotRun; verifies REQ-3B522742CF369F53A8FA-R169-01).** NotRun: Predicate $A = $a OR NOT ($A = $b) assigns A=1,a=2,b=3 and records repeated A origin; reorder supplied map lexically and assert ordinals unchanged. Introduce duplicate supplied A or stale mapped cut: refuse before scan.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Lower complete K1 AST to inert PointKV, preserve exact source spans and key lexeme; no parameter binding, numeric coercion or native request.

Controlling design references: [sdl.md](../../../../docs/implementation/crates/sdl.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [key_lookup.contract.md](parser/key_lookup.contract.md) · [lookup.contract.md](../../samueldb-language-api/src/surface/lookup.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-3B522742CF369F53A8FA-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-3B522742CF369F53A8FA-R194-01 (NotRun; verifies REQ-3B522742CF369F53A8FA-R194-01).** INT "-0" remains tagged lexeme until exact owner normalizes; parameter $A remains unresolved.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-3B522742CF369F53A8FA-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Checks same ResourceLedger for charged buffers, charges traversal and refuses full ORDER/LIMIT. Returns borrowed inert carrier. Named occurrence, depth/foreign ledger and malformed/broader test cases passed; Query slot map and exact host ingress NotRun.

**TEST-3B522742CF369F53A8FA-R219-01 (Pass; verifies REQ-3B522742CF369F53A8FA-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-3B522742CF369F53A8FA-R221-01.** K1 checked lowering borrows exactly one retained LocalLookup from the original parser-owned charged vector only under same Resource ledger and charged work. Borrowed neutral object proves neither parsed shape to independently validating Query nor owner permission. No typed parameter materialization in parser.

**TEST-3B522742CF369F53A8FA-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Revision 236 independently selected syntax-only candidate

REQ-3B522742CF369F53A8FA-R236-01: This role MUST preserve validate original source identity, span ownership, grant ledger and predicate structure; borrow neutral shape with no execution authority. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-3B522742CF369F53A8FA-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.


## Revision 237 — scoped native candidate

REQ-3B522742CF369F53A8FA-R237-01: This role MUST preserve same-source and same-Resource-ledger neutral syntax lowering only, no host execution; W1 selected private child. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-3B522742CF369F53A8FA-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
