---
document_id: "SDB-DOC-9F39E25A5BCC94E9C08E"
title: "Rust contract: crates/samueldb-query/src/execution/filter.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 10
package_revision: 216
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/filter.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/filter.contract.md"
implementation_path: "crates/samueldb-query/src/execution/filter.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9F39E25A5BCC94E9C08E-9E73E878F3","REQ-9F39E25A5BCC94E9C08E-53D0C7ED15","REQ-9F39E25A5BCC94E9C08E-R153-01","REQ-9F39E25A5BCC94E9C08E-R153-02","REQ-9F39E25A5BCC94E9C08E-R164-01","REQ-9F39E25A5BCC94E9C08E-R170-01","REQ-9F39E25A5BCC94E9C08E-R187-01","REQ-9F39E25A5BCC94E9C08E-R192-01","REQ-9F39E25A5BCC94E9C08E-R194-01","REQ-9F39E25A5BCC94E9C08E-R215-01","REQ-9F39E25A5BCC94E9C08E-R216-01"]
test_ids: ["TEST-9F39E25A5BCC94E9C08E-2B1D6194EB","TEST-9F39E25A5BCC94E9C08E-6637840178","TEST-9F39E25A5BCC94E9C08E-E40261D091","TEST-9F39E25A5BCC94E9C08E-R153-01","TEST-9F39E25A5BCC94E9C08E-R153-02","TEST-9F39E25A5BCC94E9C08E-R164-01","TEST-9F39E25A5BCC94E9C08E-R170-01","TEST-9F39E25A5BCC94E9C08E-R187-01","TEST-9F39E25A5BCC94E9C08E-R192-01","TEST-9F39E25A5BCC94E9C08E-R194-01","TEST-9F39E25A5BCC94E9C08E-R215-01","TEST-9F39E25A5BCC94E9C08E-R216-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "2a729dac9681c93e123e2718f01a41870fa53f447858676eef588631d08e7dea"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cfb2ba219228e0b1b780ceacb8c884e08e0c7685331dbd33d01543cf81f6bb71"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-9F39E25A5BCC94E9C08E-9E73E878F3","REQ-9F39E25A5BCC94E9C08E-53D0C7ED15"],"dependency":["TEST-9F39E25A5BCC94E9C08E-E40261D091"],"verification":["TEST-9F39E25A5BCC94E9C08E-E40261D091"]}}
paired_requirement_tests: [{"requirement":"REQ-9F39E25A5BCC94E9C08E-R153-01","test":"TEST-9F39E25A5BCC94E9C08E-R153-01","status":"NotRun"},{"requirement":"REQ-9F39E25A5BCC94E9C08E-R153-02","test":"TEST-9F39E25A5BCC94E9C08E-R153-02","status":"NotRun"},{"requirement":"REQ-9F39E25A5BCC94E9C08E-R164-01","test":"TEST-9F39E25A5BCC94E9C08E-R164-01","status":"NotRun"},{"requirement":"REQ-9F39E25A5BCC94E9C08E-R170-01","test":"TEST-9F39E25A5BCC94E9C08E-R170-01","status":"NotRun"},{"requirement":"REQ-9F39E25A5BCC94E9C08E-R187-01","test":"TEST-9F39E25A5BCC94E9C08E-R187-01","status":"NotRun"},{"requirement":"REQ-9F39E25A5BCC94E9C08E-R192-01","test":"TEST-9F39E25A5BCC94E9C08E-R192-01","status":"NotRun"},{"requirement":"REQ-9F39E25A5BCC94E9C08E-R194-01","test":"TEST-9F39E25A5BCC94E9C08E-R194-01","status":"NotRun"},{"requirement":"REQ-9F39E25A5BCC94E9C08E-R215-01","test":"TEST-9F39E25A5BCC94E9C08E-R215-01","status":"Pass"},{"requirement":"REQ-9F39E25A5BCC94E9C08E-R216-01","test":"TEST-9F39E25A5BCC94E9C08E-R216-01","status":"Pass"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r215_evidence: {"scope":"independent private Q0 structural source fixture; no active Query package","status":"Pass","live_Q0_runtime":"NotRun","broader_maturity":"unchanged"}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
---

# Rust contract: crates/samueldb-query/src/execution/filter.rs

**SQL-J1 seam:** In SQL-J1 ON and WHERE occupy separate bound stages. WHERE cannot resurrect pairs filtered after an actual ON match. Reject any rewrite without tri-valued outer join parity. [Join design](../../../../docs/implementation/103-sqlj1-plan-parity-and-failures.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/execution/filter.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../docs/implementation/features/F17.md), [F59](../../../../docs/implementation/features/F59.md), [F62](../../../../docs/implementation/features/F62.md), [F66](../../../../docs/implementation/features/F66.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Role-authorized row and bound predicate under one pinned stage → retained row, excluded row, or typed evaluation failure.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Evaluate the admitted predicate under its exact logical rules; derived candidate selection does not belong to the predicate filter.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported for incompatible operator/version, typed terminal failure on bounds

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compare reference and optimized cases with hidden rows and cancellation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Query semantics and completion (R080)

Run user predicates only on authorized input under the qualified barrier. Retain TRUE exclusively, but typed evaluation failure is not UNKNOWN. A hidden row that would fail an expression never reaches it.

## Implementation handoff R085

[Build order and qualification evidence](../../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input PolicyAdmittedRow and BoundSql0Predicate; output retained row only when TRUE or typed failure. Do not push filters before authorization; SQL0 UNKNOWN does not consume output cap and malformed authoritative rows fail upstream. On failure discard intermediate predicate state and private envelope. Fixture: explicit Null IS NULL retains; Null = typed number is UNKNOWN and is excluded.

## Paired interface R090 · C09

[Integration rule C09](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c09) · [Counterpart](../../../../crates/samueldb-query/src/execution/policy_barrier.contract.md).

C09 consumer of execution/policy_barrier. Verify filtered input signal belongs to the same stage/grant before typed predicate evaluation; output retained rows only for TRUE, distinguish UNKNOWN from evaluator failure, and route completion back to private owner. Fixture: NULL comparison can be UNKNOWN without error; denied or mismatched row evidence cannot be passed to evaluator or turned into ordinary FALSE.

## Implementation acceptance R097-QUERY-10

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D10 admitted row, truth and fault. In qualified SQL0, one authorized row with value Null and predicate value=7 produces UNKNOWN and no output-count increment. Control evaluator receives evaluator-invalid typed comparison rather than typed Null under otherwise matched manifest; fail, never convert malformed input to UNKNOWN. Keep evaluation status only in authorized evidence and discard private result prefix before live gate.

## End-to-end schedule R101-Q03-3

[Implementation schedule Q03](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q03) · [Step 1](../../../../crates/samueldb-query/src/parameter.contract.md#end-to-end-schedule-r101-q03-1) · [Step 2](../../../../crates/samueldb-query/src/expression.contract.md#end-to-end-schedule-r101-q03-2). Documentary acceptance only; not executed.

Q03 role 3. Consume only authorized bound SQL0 row, retain TRUE while FALSE/UNKNOWN do not consume output cap. Correct fixture produces qualifying row when flag TRUE and exact ID matches; control wrong type or scope/refused comparison abandons private envelope without reporting an ordinary nonmatch or empty query. Retire attempt-owned cursor buffers, not caller's read transaction.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Capture exact fallthrough truth, whether the row consumes result cap, delivered occurrence and attempt-owned cursor release for the authorized SQL0 FALSE/TRUE/UNKNOWN schedule. Independently evaluate the typed three-valued reference rows before LIMIT. A type error converted to UNKNOWN, a hidden row evaluated despite denial, or a refused row incrementing the limit blocks signoff; retain caller-owned transaction separately.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume only same-cut authorized row view and bound predicate from query/security inputs. Evaluate qualified exact truth, preserve error/UNKNOWN distinction and return private retained/excluded status in order to executor, never directly to transport. Without a qualified comparator or field-use grant, refuse before evaluating references; do not reinterpret denied field as NULL, guessed FALSE or evidence of empty relation.

## Failure decisions R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

With an admitted well-typed row and an evaluated SQL0 NULL comparison, query returns private UNKNOWN exclusion; it never consumes the matching-row cap. When a required comparator sees malformed authoritative input or the predicate-use grant is absent, query refuses the whole bounded attempt instead of reporting ordinary FALSE/UNKNOWN; discard private rows and cursor scratch, keep caller-owned read pin under caller control.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Keep a proof of row visibility and predicate-use scope separate from typed truth evaluation. Within SQL0, FALSE and UNKNOWN do not consume result limit; a comparator error from an authorized evaluated operand refuses bounded result. Qualified short-circuit can skip evaluation only after binding both operand roles, never as a repair for inaccessible fields or fabricated missing values.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later explicit SQL0 or selected optional operator filter over scoped authoritative rows, not required for pure typed G1-V Scan. Need exact FALSE/UNKNOWN distinction, TRUE-only output cap placement, denied field and late evaluation failure controls before filter eligibility. While gated no server or syntax filter capability, no shallow simulated predicate advertised as exact SQL.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use only query-bound expression, authorized same-cut row evidence and typed scope. The policy gate owns eligible role admission, and query owns private predicate staging, not commit/publication policy. No provider policy reimplementation or frontend evaluator invoked to infer denied values. Incompatible predicate context or unavailable field-use evidence refuses complete result and may not default to FALSE/NULL.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Qualified SQL0 fixture evaluates typed nullable operand in WHERE id=$1 to UNKNOWN on one authorized row and TRUE on another matching exact Integer; actual LIMIT 1 should retain only TRUE row. Independent truth-table/order reference confirms UNKNOWN never counts. Inject evaluator-invalid typed context or revoke predicate field-use before binding; reject ordinary success and retain captured predicate class and query-owned scratch release.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L73: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L81: Release qualification relevance R124 | Review section |
| Observability | L57: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9F39E25A5BCC94E9C08E-9E73E878F3 | 14 | requirement_group |
| REQ-9F39E25A5BCC94E9C08E-53D0C7ED15 | 19 | requirement_group |
| TEST-9F39E25A5BCC94E9C08E-2B1D6194EB | 24 | evidence_group |
| TEST-9F39E25A5BCC94E9C08E-6637840178 | 57 | evidence_group |
| TEST-9F39E25A5BCC94E9C08E-E40261D091 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R085; L38: Input PolicyAdmittedRow and BoundSql0Predicate; output retained row only when TRUE or typed failure. Do not push filters before authorization; SQL0 UNKNOWN does not consume output cap and malformed authoritative rows fail upstream. On failure discard intermediate predicate state and private envelope. Fixture: explicit Null IS NULL retains; Null = typed number is UNKNOWN and is excluded. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Evaluate the admitted predicate under its exact logical rules; derived candidate selection does not belong to the predicate filter.; existing IDs REQ-9F39E25A5BCC94E9C08E-9E73E878F3, REQ-9F39E25A5BCC94E9C08E-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R127; L92: Use only query-bound expression, authorized same-cut row evidence and typed scope. The policy gate owns eligible role admission, and query owns private predicate staging, not commit/publication policy. No provider policy reimplementation or frontend evaluator invoked to infer denied values. Incompatible predicate context or unavailable field-use evidence refuses complete result and may not default to FALSE/NULL.; existing IDs TEST-9F39E25A5BCC94E9C08E-E40261D091 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R112; L74: With an admitted well-typed row and an evaluated SQL0 NULL comparison, query returns private UNKNOWN exclusion; it never consumes the matching-row cap. When a required comparator sees malformed authoritative input or the predicate-use grant is absent, query refuses the whole bounded attempt instead of reporting ordinary FALSE/UNKNOWN; discard private rows and cursor scratch, keep caller-owned read pin under caller control. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R133; L98: Qualified SQL0 fixture evaluates typed nullable operand in WHERE id=$1 to UNKNOWN on one authorized row and TRUE on another matching exact Integer; actual LIMIT 1 should retain only TRUE row. Independent truth-table/order reference confirms UNKNOWN never counts. Inject evaluator-invalid typed context or revoke predicate field-use before binding; reject ordinary success and retain captured predicate class and query-owned scratch release.; existing IDs TEST-9F39E25A5BCC94E9C08E-E40261D091 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-9F39E25A5BCC94E9C08E-9E73E878F3, REQ-9F39E25A5BCC94E9C08E-53D0C7ED15 and existing verification identifiers TEST-9F39E25A5BCC94E9C08E-E40261D091 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Role-admitted row and bound predicate at one pinned stage → retained/excluded row or typed evaluation failure.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [join.contract.md](join.contract.md) · [policy_barrier.contract.md](policy_barrier.contract.md).

### Normative behaviour and paired acceptance

**REQ-9F39E25A5BCC94E9C08E-R153-01.** MUST apply exact three-valued predicate rules without treating UNKNOWN as TRUE

**TEST-9F39E25A5BCC94E9C08E-R153-01 (NotRun; verifies REQ-9F39E25A5BCC94E9C08E-R153-01).** NotRun: For nullable field x evaluate x=2 on NULL, 2 and 3; retain only 2 under SQL WHERE.

**REQ-9F39E25A5BCC94E9C08E-R153-02.** MUST preserve the distinction between ON matching and post-join WHERE

**TEST-9F39E25A5BCC94E9C08E-R153-02 (NotRun; verifies REQ-9F39E25A5BCC94E9C08E-R153-02).** NotRun: LEFT pair matches ON, then WHERE rejects it; verify the filter never synthesizes a null-extended replacement pair.

### Applicability and remaining decisions

Predicate filter, not candidate selection, policy grant or join cardinality authority.

**Open before D4:** SQL-J1 reference and policy-admitted input integration unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Scope this leaf to the admitted bound exact predicate only and preserve three-valued result with WHERE retaining True; False and Unknown both drop, neither is an error. Use only expressions already supported by governing typed profile and an explicit comparable-type check, no inference, implicit coercion or virtual predicate effect. Errors remain distinct from predicate outcomes.

Controlling design references: [347-r051-query-engine-contract.md](../../../../docs/implementation/347-r051-query-engine-contract.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [operator.contract.md](operator.contract.md) · [policy_barrier.contract.md](policy_barrier.contract.md).

**REQ-9F39E25A5BCC94E9C08E-R164-01.** Filter MUST consume only a policy-admitted borrowed row and frozen typed predicate, preserve deterministic reference row order, and propagate typed evaluation failure rather than replacing it with False or Unknown.

**TEST-9F39E25A5BCC94E9C08E-R164-01 (NotRun; verifies REQ-9F39E25A5BCC94E9C08E-R164-01).** NotRun: On authorized rows with optional exact integers 3,4,NULL, compare with exact integer 3 and retain only the first. A mismatched comparison role fails admission or typed validation and does not silently drop the row.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 170 — SQL-J1 local exact reference join handoff

Local join defines ON equality then optional residual and post-join WHERE as separate stage roles. Validate both roles and field references before scan, evaluate residual only after equality True. WHERE cannot undo had_on. Synthetic extension consists of typed projected/predicate NULL, not a new physical right record; required missing stored cells remain invalid.

Controlling design references: [102-sqlj1-join-execution-and-order.md](../../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [103-sqlj1-plan-parity-and-failures.md](../../../../docs/implementation/103-sqlj1-plan-parity-and-failures.md) · [join.contract.md](join.contract.md).

**REQ-9F39E25A5BCC94E9C08E-R170-01.** Filtering MUST never move WHERE into ON, evaluate residual on unmatched virtual candidate, coerce unknown to true, or treat row validation errors as NULL.

**TEST-9F39E25A5BCC94E9C08E-R170-01 (NotRun; verifies REQ-9F39E25A5BCC94E9C08E-R170-01).** NotRun: LEFT row with qualifying pair (right field NULL), WHERE that rejects it: no synthetic replacement. Compare a genuinely unmatched left with right_key IS NULL; accepts virtual extension only on complete effective right coverage.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 187 — Proposed Q0-ORDER1 owner handoff and resource isolation

Existing Q0 filter semantics and row integrity checks remain controlling. Assign encounter ordinal only on accepted rows after the filter, independent of page boundaries. False or Unknown does not create an accepted occurrence; predicate/row validation failure does not count as a filtered row. An excluded row need not be staged, but exclusions cannot suppress mandatory original scan validation or infer complete coverage. Never compare a missing key as NULL.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [logical_plan.contract.md](../logical_plan.contract.md) · [sort.contract.md](sort.contract.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md).

**REQ-9F39E25A5BCC94E9C08E-R187-01.** Filtering MUST preserve Q0 evaluation and validation semantics and keep accepted occurrence ordering independent of page size.

**TEST-9F39E25A5BCC94E9C08E-R187-01 (NotRun; verifies REQ-9F39E25A5BCC94E9C08E-R187-01).** O-11: accepted rows with equal order keys separated by False and Unknown; vary page boundary, verify identical ordered occurrences. Invalid required source cell refuses rather than being silently dropped.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [sort.contract.md](sort.contract.md).

**REQ-9F39E25A5BCC94E9C08E-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-9F39E25A5BCC94E9C08E-R192-01 (NotRun; verifies REQ-9F39E25A5BCC94E9C08E-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

No WHERE or post-Get filter; filter cannot turn denied/unproved into absence.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [validation.contract.md](../validation.contract.md) · [database.contract.md](../../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-9F39E25A5BCC94E9C08E-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-9F39E25A5BCC94E9C08E-R194-01 (NotRun; verifies REQ-9F39E25A5BCC94E9C08E-R194-01).** Suffix WHERE refuses; valid K1 invokes zero filter operations.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R215 — Independent private Q0 source candidate

**REQ-9F39E25A5BCC94E9C08E-R215-01.** Use only the original checked predicate and corresponding immutable typed field-value vector; preserve three-valued decision (Retain only for True). Borrow authorized cells without cloning hidden row contents. Structural mismatch/error propagates rather than becoming a false or empty result.

**TEST-9F39E25A5BCC94E9C08E-R215-01 (Pass; verifies REQ-9F39E25A5BCC94E9C08E-R215-01).** Observed in the independent Rust test harness against the exact Rev214 owner libraries: filter::tests::explicit_integer_filter_order_and_errors; original_layout_frozen_roles_reference_filter_then_projection. Owned typed vector and reference slice tests cover True/False/Unknown, wrong type and missing field refusal; no source or delivery authority inferred.

This is evidence for the stated local structural/evaluation helper only, not a live Q0 read, policy or attempt admission, complete result publication, runtime qualification, provider readiness, or a new build/profile selection. Existing document-level NotRun, historical requirements and outstanding gates remain unchanged. The private candidate source and its associated contract are colocated; the separate scratch test harness is not part of the repository source graph.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-9F39E25A5BCC94E9C08E-R216-01.** Use original checked predicates and the restricted immutable predicate vector in exact requested role order supplied by Transaction. Retain only true; false and unknown discard. Preserve reached errors, including resource refusal. No hidden full row is supplied to Query.

**TEST-9F39E25A5BCC94E9C08E-R216-01 (Pass; verifies REQ-9F39E25A5BCC94E9C08E-R216-01).** execution::filter::tests::explicit_integer_filter_order_and_errors passed for true/false/unknown, wrong type and absent value.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.
