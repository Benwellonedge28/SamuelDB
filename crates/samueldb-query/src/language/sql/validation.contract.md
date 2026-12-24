---
document_id: "SDB-DOC-566ECD85760BED8A5AA4"
title: "Rust contract: crates/samueldb-query/src/language/sql/validation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 221
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-query/src/language/sql/validation.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/language/sql/validation.contract.md"
implementation_path: "crates/samueldb-query/src/language/sql/validation.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-566ECD85760BED8A5AA4-C6867AC191","REQ-566ECD85760BED8A5AA4-7DB322AFFE","REQ-566ECD85760BED8A5AA4-R153-01","REQ-566ECD85760BED8A5AA4-R153-02","REQ-566ECD85760BED8A5AA4-R167-01","REQ-566ECD85760BED8A5AA4-R168-01","REQ-566ECD85760BED8A5AA4-R170-01","REQ-566ECD85760BED8A5AA4-R218-01","REQ-566ECD85760BED8A5AA4-R219-01","REQ-566ECD85760BED8A5AA4-R221-01"]
test_ids: ["TEST-566ECD85760BED8A5AA4-1190F25CA0","TEST-566ECD85760BED8A5AA4-DC70548C24","TEST-566ECD85760BED8A5AA4-36E14C9B42","TEST-566ECD85760BED8A5AA4-R153-01","TEST-566ECD85760BED8A5AA4-R153-02","TEST-566ECD85760BED8A5AA4-R167-01","TEST-566ECD85760BED8A5AA4-R168-01","TEST-566ECD85760BED8A5AA4-R170-01","TEST-566ECD85760BED8A5AA4-R218-01","TEST-566ECD85760BED8A5AA4-R219-01","TEST-566ECD85760BED8A5AA4-R221-01"]
referenced_requirement_ids: ["F17","F59","F62","F66","P099"]
prior_document_sha256: "fb61ecfa1235c9c12af3d3e289f4be53856ac896b175f8226e61e826ecf12460"
source_revision: "Rev145"
coverage_status: "R170 SQL-J1 local scoped design handoff; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "356a7e31801f3a39cf5a41c7e4512cccb427ea3de732e4dc62f3ee78b833013f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-566ECD85760BED8A5AA4-C6867AC191","REQ-566ECD85760BED8A5AA4-7DB322AFFE"],"dependency":["TEST-566ECD85760BED8A5AA4-36E14C9B42"],"verification":["TEST-566ECD85760BED8A5AA4-36E14C9B42"]}}
paired_requirement_tests: [{"requirement":"REQ-566ECD85760BED8A5AA4-R153-01","test":"TEST-566ECD85760BED8A5AA4-R153-01","status":"NotRun"},{"requirement":"REQ-566ECD85760BED8A5AA4-R153-02","test":"TEST-566ECD85760BED8A5AA4-R153-02","status":"NotRun"},{"requirement":"REQ-566ECD85760BED8A5AA4-R167-01","test":"TEST-566ECD85760BED8A5AA4-R167-01","status":"NotRun"},{"requirement":"REQ-566ECD85760BED8A5AA4-R168-01","test":"TEST-566ECD85760BED8A5AA4-R168-01","status":"NotRun"},{"requirement":"REQ-566ECD85760BED8A5AA4-R170-01","test":"TEST-566ECD85760BED8A5AA4-R170-01","status":"NotRun"},{"requirement":"REQ-566ECD85760BED8A5AA4-R218-01","test":"TEST-566ECD85760BED8A5AA4-R218-01","status":"NotRun"},{"requirement":"REQ-566ECD85760BED8A5AA4-R219-01","test":"TEST-566ECD85760BED8A5AA4-R219-01","status":"Pass"},{"requirement":"REQ-566ECD85760BED8A5AA4-R221-01","test":"TEST-566ECD85760BED8A5AA4-R221-01","status":"Pass"}]
r218_prior_document_sha256: "b4d8b3b3c8718695913e523003ceaf227a7418ac3defb97809e56cf279fba44a"
---

# Rust contract: crates/samueldb-query/src/language/sql/validation.rs

**SQL-J1 seam:** SQL-J1 binds both roles to the same scoped snapshot; filter, join and ordering fields require authorization even when not projected. Right-side result nullability stays separate from source schema. [Join design](../../../../../docs/implementation/101-sqlj1-dialect-and-binding.md).

**SQL0 seam:** Bind immutable scoped field IDs and exact operand types before scan; all predicate/projection/order visibility applies even when the runtime would short-circuit or LIMIT is zero. [SQL0 design](../../../../../docs/implementation/98-sql0-binding-and-exact-predicates.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/language/sql/validation.rs` · **Owner:** [query authority](../../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../../docs/implementation/features/F17.md), [F59](../../../../../docs/implementation/features/F59.md), [F62](../../../../../docs/implementation/features/F62.md), [F66](../../../../../docs/implementation/features/F66.md). [Inventory](../../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Parsed query, typed parameters and immutable authorized binding context → checked profile-specific read binding or typed refusal.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check lengths, domains, permissions and state prerequisites before effecting call; never add implied conversion

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidInput, Inexact, Unsupported or Denied as owner contract

**Safe Rust only:** enforce [P-SAFE](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Schema epoch drift, forbidden field and over-bound input each refuse before scan.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact binary SQL set operations (R077)

Bind and authorize both operands before data reads. Match columns positionally with equal arity and exact corresponding logical type/comparator/context. No implicit cast or right-label borrowing; use first operand's labels and conservative union of nullability.

## Profile-specific parsing and typed binding (R082)

In SQL0 bind every referenced field and parameter use before considering empty scan or short-circuit; parameter set must be dense 1..N and match exact ordered supplied argument count. Preserve projection order, reject repeated resolved field IDs and require the primary comparator even under LIMIT 0. Fixture: omitted parameter 1 under WHERE FALSE and use of an unauthorized sort key with LIMIT 0 still fail before scan.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-125](../../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-125).

Bind SQL to a coherent scoped relational snapshot, ordered output descriptors and exact stable TableID/ColumnID references. A same-name replacement column invalidates an older prepared binding. Physical plan changes cannot alter output coordinate roles or turn limited SQL0 support into vendor conformance.

## Implementation handoff R085

[Build order and qualification evidence](../../../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input Sql0ReadAst, TypedArgs and AuthorizedPinnedRead; output one-shot bound UIR. Bind all name/field-use roles and parameter types before scan, require exactly contiguous supplied argument slots, reject lossful or implicit conversion, and pin the primary comparator. On error release binder allocations and leave caller's transaction open. Fixture: same typed position repeated successfully; hidden sort key or field usage refuses even at LIMIT 0.

## Paired interface R090 · C06

[Integration rule C06](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c06) · [Counterpart](../../../../../crates/samueldb-catalog/src/namespace.contract.md).

C06 consumer of catalog/namespace. Bind only stable authorized namespace/object identity at pinned cut, then bind every field role before scanning. Do not duplicate spelling fallback or use projection aliases as catalog identities. Fixture: accepted quoted/unquoted distinctions come from lexical/catalog contract; an unauthorized unprojected ORDER BY role refuses even at LIMIT 0.

## Implementation acceptance R094-QUERY-11

[Evidence protocol and card register](../../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A11 zero cap and hidden order. In configured SQL0 bind SELECT label FROM items LIMIT 0 under permissions requiring implicit PK order use. All rights admitted returns typed zero-row envelope without scan; with denied id-order role refuse before zero-cap shortcut. Record rights, comparator and projection snapshot fingerprints plus zero provider seek count for both. No hidden key name in public refused result.

## End-to-end schedule R100-Q03-3

[Implementation schedule Q03](../../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q03) · [Step 1](../../../../../crates/samueldb-catalog/src/dependency.contract.md#end-to-end-schedule-r100-q03-1) · [Step 2](../../../../../crates/samueldb-schema/src/compatibility.contract.md#end-to-end-schedule-r100-q03-2). Documentary acceptance only; not executed.

Q03 role 3. For SQL0 single bound read, use exact current compatible descriptor/field rights and original cut before provider. First valid qualified binding can execute; stale semantic proof is refused before page seek, and LIMIT 0 cannot hide denied field-use. SQL0 itself does not gain a prepared-handle interface from generic invocation fixture; evidence is independent bound manifest and no unauthorized dispatch.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Measure captured source/cut, type/comparator profile, field-use grants and provider call count for valid SQL0 read and LIMIT 0 with denied implicit order field. Independent role oracle requires authorization of all bound roles before scan/empty shortcut. Accepted denied cap-zero role, stale descriptor resolved through current root, or any seek before compatible bind blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Use one authorized pinned catalog snapshot with exact typed comparison and field-use grants to bind SQL0 AST into shared immutable UIR. Check projection, predicates and implicit ordering roles before empty/constant optimization; hold no additional publication authority. Unknown comparator, denied field or unresolved typed slot refuses before seek, not coercion or fresh-transaction retry.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

At original authorized read cut bind projection, parameter roles, predicate and exact implied ordering before provider opening. Denied field, incompatible comparator revision or invalid slot shape refuses even when no rows requested; discard binder scratch, preserve caller pin. Retry via explicit whole-request rebind under independently authorized descriptor and actual cut, not substituting default predicate or narrower secret use for successful empty.

## Master clause reconciliation R118 M15-033

[Pinned master clause M15-033](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L862-L862) · [Reconciliation register](../../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m15-033). Reviewed-partial; design only, runtime NotRun.

Resolve exact authorized comparison/ordering semantics during SQL0 or SQL-J1 binding, before scan and independently of LIMIT zero. An unregistered requested collation is unsupported; do not choose workstation locale, implicit casefolding or a provider default to make otherwise incompatible key or filter operands comparable.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SQL0-only independently enabled binder, not G1-V typed field validation. Require typed SQL NULL/comparison and ordered field-use authorization including implicit primary ordering before LIMIT 0; wrong role must yield no provider seek. Until independently verified reject SQL rather than route to SDL or use typed read success as evidence for SQL authorization/syntax.

## Dependency and authority boundary R130

[Complete boundary register](../../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use permitted catalog, types/numeric, security and transaction-scoped read evidence bound to one immutable authorized cut. Query binder owns typed admission, not provider authority or schema mutation. Denied implicit order key, wrong type/null role or changed semantic dependency refuses even at LIMIT 0. No direct underlying storage or adaptive/backend backedge to repair bind with alternate descriptor.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Under separately admitted SQL-J1 at one coherent local snapshot, use LEFT JOIN with authorized keys and r.id declared NOT NULL; an unmatched right role permits nullable projected r.id without mutating descriptor nullability. Bind a LIMIT 0 variant with hidden r.code or wrong comparator and require refusal before scan. Retain object/field IDs, role/snapshot checks and result nullability evidence independently of provider effects.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-020

**Sql exact typed bind.**

- **Input and exact expected result:** In SQL0 independently insert Integer keys N and N+1, N=18446744073709551616; SELECT id FROM items WHERE id = 18446744073709551617 returns only N+1 under the correct scope. Supply Decimal 18446744073709551617.0 for the same predicate as an incompatibility control.
- **Scope, failure and reviewer evidence:** No float coercion, approximate index substitution or unauthorized hidden-key scan. Retain field IDs, exact type/comparator and result/zero-scan counters per case.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L99: Dependency and authority boundary R130 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R111 | Review section |
| Data model | L3: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R085 | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L81: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L93: Release qualification relevance R123 | Review section |
| Observability | L69: Implementation sign-off evidence R107 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L39: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-566ECD85760BED8A5AA4-C6867AC191 | 16 | requirement_group |
| REQ-566ECD85760BED8A5AA4-7DB322AFFE | 21 | requirement_group |
| TEST-566ECD85760BED8A5AA4-1190F25CA0 | 26 | evidence_group |
| TEST-566ECD85760BED8A5AA4-DC70548C24 | 69 | evidence_group |
| TEST-566ECD85760BED8A5AA4-36E14C9B42 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L46–51, Implementation handoff R085; L50: Input Sql0ReadAst, TypedArgs and AuthorizedPinnedRead; output one-shot bound UIR. Bind all name/field-use roles and parameter types before scan, require exactly contiguous supplied argument slots, reject lossful or implicit conversion, and pin the primary comparator. On error release binder allocations and leave caller's transaction open. Fixture: same typed position repeated successfully; hidden sort key or field usage refuses even at LIMIT 0. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Check lengths, domains, permissions and state prerequisites before effecting call; never add implied conversion; existing IDs REQ-566ECD85760BED8A5AA4-C6867AC191, REQ-566ECD85760BED8A5AA4-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L100–105, Dependency and authority boundary R130; L104: Use permitted catalog, types/numeric, security and transaction-scoped read evidence bound to one immutable authorized cut. Query binder owns typed admission, not provider authority or schema mutation. Denied implicit order key, wrong type/null role or changed semantic dependency refuses even at LIMIT 0. No direct underlying storage or adaptive/backend backedge to repair bind with alternate descriptor.; existing IDs TEST-566ECD85760BED8A5AA4-36E14C9B42 | Review applicability and completeness |
| Failure/recovery | L82–87, Failure decisions R116; L86: At original authorized read cut bind projection, parameter roles, predicate and exact implied ordering before provider opening. Denied field, incompatible comparator revision or invalid slot shape refuses even when no rows requested; discard binder scratch, preserve caller pin. Retry via explicit whole-request rebind under independently authorized descriptor and actual cut, not substituting default predicate or narrower secret use for successful empty. | Review applicability and completeness |
| Acceptance evidence | L106–111, Implementation evidence packet R131; L110: Under separately admitted SQL-J1 at one coherent local snapshot, use LEFT JOIN with authorized keys and r.id declared NOT NULL; an unmatched right role permits nullable projected r.id without mutating descriptor nullability. Bind a LIMIT 0 variant with hidden r.code or wrong comparator and require refusal before scan. Retain object/field IDs, role/snapshot checks and result nullability evidence independently of provider effects.; existing IDs TEST-566ECD85760BED8A5AA4-36E14C9B42 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-566ECD85760BED8A5AA4-C6867AC191, REQ-566ECD85760BED8A5AA4-7DB322AFFE and existing verification identifiers TEST-566ECD85760BED8A5AA4-36E14C9B42 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Parsed SQL0 read AST plus exact typed arguments and pinned authorized read → bound UIR.

Controlling and related design paths: [query.md](../../../../../docs/implementation/crates/query.md) · [ast.contract.md](ast.contract.md) · [parameter.contract.md](../../parameter.contract.md) · [validation.contract.md](../../validation.contract.md).

### Normative behaviour and paired acceptance

**REQ-566ECD85760BED8A5AA4-R153-01.** MUST bind contiguous supplied argument positions and exact types without implicit casts

**TEST-566ECD85760BED8A5AA4-R153-01 (NotRun; verifies REQ-566ECD85760BED8A5AA4-R153-01).** NotRun: Use repeated same typed position with contiguous slots; then omit a required slot or provide incompatible value; assert refusal before scan only in latter cases.

**REQ-566ECD85760BED8A5AA4-R153-02.** MUST bind all projection/predicate/ordering roles even when LIMIT zero

**TEST-566ECD85760BED8A5AA4-R153-02 (NotRun; verifies REQ-566ECD85760BED8A5AA4-R153-02).** NotRun: Submit valid LIMIT 0 with denied ordering key; verify denied, preserve caller pin and no seek.

### Applicability and remaining decisions

Typed SQL0 binding within query, not storage provider or schema mutation.

**Open before D4:** Actual catalog and permission binder integration unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Separate full syntactic validity from Q0 intersection. Disallowed guarded fields remain rejected and no stale binding survives schema/policy change.

Controlling design references: [97-sql0-dialect-and-entry.md](../../../../../docs/implementation/97-sql0-dialect-and-entry.md) · [98-sql0-binding-and-exact-predicates.md](../../../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [07-query-runtime-and-indexes.md](../../../../../docs/implementation/07-query-runtime-and-indexes.md).

**REQ-566ECD85760BED8A5AA4-R167-01.** Validation MUST check complete reference authorization and subset before requesting typed admission, not prune inaccessible guarded fields.

**TEST-566ECD85760BED8A5AA4-R167-01 (NotRun; verifies REQ-566ECD85760BED8A5AA4-R167-01).** NotRun: SELECT visible FROM t WHERE FALSE AND protected = 1 refuses before scan, even though execution would short-circuit.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Candidate SQL0-Q0 only. Preserve broader SQL0 grammar/profile and all Q0 runtime and owner contracts unchanged; no activation, format change or new crate edge.

Controlling design references: [97-sql0-dialect-and-entry.md](../../../../../docs/implementation/97-sql0-dialect-and-entry.md) · [98-sql0-binding-and-exact-predicates.md](../../../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [99-sql0-reference-plan-and-results.md](../../../../../docs/implementation/99-sql0-reference-plan-and-results.md) · [361-r053-query-implementation-handoff.md](../../../../../docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-566ECD85760BED8A5AA4-R168-01.** The candidate binder MUST verify admitted profile, one base relation, stable IDs, exact positional argument coverage, all policy-visible field-use including bypassed guards, admitted scalar families, and qualified PK ordering evidence before requesting Q0 admission. Deny without exposing protected names; for valid broader SQL0 excluded clauses return scoped unsupported, not a silent plan rewrite.

**TEST-566ECD85760BED8A5AA4-R168-01 (NotRun; verifies REQ-566ECD85760BED8A5AA4-R168-01).** NotRun: authorized SELECT x FROM t ORDER BY primary_key ASC is valid broader syntax but UnsupportedSql in this cell before scan. Changing the order field never triggers probing; guarded ungranted field denies for an admissible form, and LIMIT 0 never opens an attempt.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate proposed sqlj1-local candidate only. Preserve Q0, SQL0-Q0, broader SQL-J1 and SDL authority, legacy syntax and fixture meanings. No runtime activation, graph or format change.

Controlling design references: [98-sql0-binding-and-exact-predicates.md](../../../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [101-sqlj1-dialect-and-binding.md](../../../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../../../docs/implementation/102-sqlj1-join-execution-and-order.md).

**REQ-566ECD85760BED8A5AA4-R170-01.** Validation MUST refuse all ORDER/LIMIT in sqlj1-local, then require one live local volatile scope and exact typed equality comparator for both distinct role aliases, with complete authorization including guarded refs and both implicit PK order keys. An alias equality of displayed text cannot substitute for immutable role proof.

**TEST-566ECD85760BED8A5AA4-R170-01 (NotRun; verifies REQ-566ECD85760BED8A5AA4-R170-01).** NotRun: Use same-object self-join with aliases l and r, then replace right binding with stale catalog cut and a false guard hiding a denied projection. Reject both mismatches before opening either iterator.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 218 — exact local SQL0-Q0 owner binding

**REQ-566ECD85760BED8A5AA4-R218-01.** Bind FROM only against the independently selected exact owner relation; no parsed name is a Catalog lookup key. Map complete projected and guarded predicate names to stable IDs with ASCII-only fold or exact quoted UTF-8 and doubled-quote escapes. Missing names use reserved zero sentinel and syntactic normalized spelling dedup ensures the binding work and inventory do not vary by resolved ID. Security authorizes exact roles before duplicate projection, literal conversion or typed checks. A separate typed materialization delegates integer/decimal normalization to Numeric, exact decoded Text to Types, uses the same ordered parameter list and native Q0 predicate validation (typed NULL comparison, untyped NULL context only where legal). Allocation is grant-funded; no hard-coded result/digit limit or host floats. Re-derive the immutable native request for the same one scanner, settle original scratch, and let Core transfer the only complete result.

**TEST-566ECD85760BED8A5AA4-R218-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Scoped host tests cover exact predicate, large Integer, decimal, quoted UTF-8, NULL and guarded hidden/missing reference. A constrained-budget independent privacy test is separate; no general timing/private-meta equivalence or full SQL support claim. Broader acceptance NotRun.

No new package edges, Core gate, provider activation, runtime release, durable/wire format or general query compatibility is granted by this scoped safe-Rust candidate. Prior clauses and design maturity outside this exact profile remain unchanged.


## Revision 219 — owner-approved untrusted neutral SDL0 ingress

**REQ-566ECD85760BED8A5AA4-R219-01.** SQL lexical bridge MUST continue the prior exact SQL0 semantics with the shared Query-owned private language_values helpers for leading-zero normalization, exact Decimal and SQL single-quoted Text decoding; no SDL parser or neutral source selection in SQL-only lane. SQL Text still refuses NUL and escapes only doubled single quotes; SDL branches do not widen grammar.

**TEST-566ECD85760BED8A5AA4-R219-01 (Pass; verifies REQ-566ECD85760BED8A5AA4-R219-01, selected local scope only).** Independent SQL-only full Query tests and selected all-target Clippy passed after factoring common value helpers into existing validation.rs. Prior SQL0 full host acceptance remains separately repeated by root.

No broader design maturity, hosted CI, durable/remote execution or source publication follows from this scoped evidence.


## Revision 221 — local SQL-J1 syntax candidate

**REQ-566ECD85760BED8A5AA4-R221-01.** Shared exact identifier canonical comparison, identifier-to-metadata matching, positional-slot parsing and exact literal construction MUST be reused by local join binding. These helpers own no access or row semantics; Qualified is never a scalar literal. The SQL0 binder itself is separately compiled only when SQL0 is selected; join-specific role inventory, two-snapshot rejection, typing and execution are owned elsewhere.

**TEST-566ECD85760BED8A5AA4-R221-01 (Pass; verifies REQ-566ECD85760BED8A5AA4-R221-01; scoped isolated parser/helper source fixture).** sqlj1_shared_name_slot_and_literal_helpers_preserve_exactness passed: folded aliases, doubled quoted UTF-8 names, exact slot 12, qualified atom refusal as literal, original/foreign ledger distinction and checked release. This is parser/helper-only evidence; actual role admission, execution and protected CI are not certified by this test. Historical broader design status is unchanged.
