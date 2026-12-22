---
document_id: "SDB-DOC-E5C30A6824C23C69A0E9"
title: "Implementation contract: samueldb-query"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "query"
contract_level: 2
design_path: "docs/implementation/crates/query.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["catalog","types","numeric","model","transaction","index-api","security","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review; optional language-api edge only in R023 profile"
requirement_ids: ["REQ-E5C30A6824C23C69A0E9-R153-01","REQ-E5C30A6824C23C69A0E9-R153-02","REQ-E5C30A6824C23C69A0E9-R166-01"]
test_ids: ["TEST-E5C30A6824C23C69A0E9-D6BBFF85DF","TEST-E5C30A6824C23C69A0E9-R153-01","TEST-E5C30A6824C23C69A0E9-R153-02","TEST-E5C30A6824C23C69A0E9-R166-01"]
referenced_requirement_ids: ["F15","F17","F23","F38","F39","F40","F41","F42","F46","F47","F59","F60"]
prior_document_sha256: "da8492a41f40106ab6dee7897fdc6be13a467c3339409c92eef5543bff219b6e"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a000e03cfcbeafe4778a270bab1212fdf956f30ebad4a23cbc62157f08d0a31f"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-E5C30A6824C23C69A0E9-D6BBFF85DF"],"dependency":["TEST-E5C30A6824C23C69A0E9-D6BBFF85DF"],"failure":["TEST-E5C30A6824C23C69A0E9-D6BBFF85DF"],"verification":["TEST-E5C30A6824C23C69A0E9-D6BBFF85DF"]}}
paired_requirement_tests: [{"requirement":"REQ-E5C30A6824C23C69A0E9-R153-01","test":"TEST-E5C30A6824C23C69A0E9-R153-01","status":"NotRun"},{"requirement":"REQ-E5C30A6824C23C69A0E9-R153-02","test":"TEST-E5C30A6824C23C69A0E9-R153-02","status":"NotRun"},{"requirement":"REQ-E5C30A6824C23C69A0E9-R166-01","test":"TEST-E5C30A6824C23C69A0E9-R166-01","status":"NotRun"}]
---

# Implementation contract: samueldb-query

**Revision 023 optional edge:** [language-api](language-api.md) may supply unbound input. Query retains sole typed binder/UIR/optimizer authority and must not depend on SDL, GraphQL, SPARQL or Cypher frontends.

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** Ast,BoundQuery,TypedIr,PhysicalPlan,RowStream.
**Behavior:** Parser/binder/planner/executor consume checked snapshot and scope. Emit result batches with cancellation and typed errors.
**Allowed direct internal dependencies:** [catalog](catalog.md), [types](types.md), [numeric](numeric.md), [model](model.md), [transaction](transaction.md), [index-api](index-api.md), [security](security.md), [resource](resource.md), [error](error.md).
**Feature work:** [F15](../FEATURE-REGISTER.md#f15), [F17](../FEATURE-REGISTER.md#f17), [F23](../FEATURE-REGISTER.md#f23), [F38](../FEATURE-REGISTER.md#f38), [F39](../FEATURE-REGISTER.md#f39), [F40](../FEATURE-REGISTER.md#f40), [F41](../FEATURE-REGISTER.md#f41), [F42](../FEATURE-REGISTER.md#f42), [F46](../FEATURE-REGISTER.md#f46), [F47](../FEATURE-REGISTER.md#f47), [F59](../FEATURE-REGISTER.md#f59), [F60](../FEATURE-REGISTER.md#f60).
**Authority contracts:** [07-query-runtime-and-indexes](../07-query-runtime-and-indexes.md).

## Acceptance and failure handling
Reference-vs-optimized parity, SQL UNKNOWN, exact aggregation, stale metadata and cancellation cleanup.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-query/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-query/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-query/src/statement.rs` | **statement:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-query/src/expression.rs` | **expression:** Apply named operator to qualified typed inputs and immutable snapshot/profile; stage effects or return bounded result. Preserve authoritative state and deterministic key semantics. | Compare with reference scan/oracle, test wrong snapshot or profile, and release pins/spill under cancellation. |
| `crates/samueldb-query/src/logical_plan.rs` | Authorized AST binding and types -> effect-tagged IR with snapshot, outputs, comparator and policy context. | Stale epoch and untyped/out-of-scope references rejected. |
| `crates/samueldb-query/src/physical_plan.rs` | **physical plan:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-query/src/validation.rs` | **validation:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-query/src/parameter.rs` | **parameter:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-query/src/explain.rs` | **explain:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-query/src/profile.rs` | **profile:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-query/src/cancellation.rs` | **cancellation:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-query/src/optimizer/mod.rs` | **mod:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-query/src/optimizer/rules.rs` | **rules:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-query/src/optimizer/cost.rs` | **cost:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-query/src/optimizer/statistics.rs` | **statistics:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-query/src/optimizer/plan_selection.rs` | **plan selection:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-query/src/execution/mod.rs` | **mod:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-query/src/execution/executor.rs` | **executor:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-query/src/execution/operator.rs` | **operator:** Apply named operator to qualified typed inputs and immutable snapshot/profile; stage effects or return bounded result. Preserve authoritative state and deterministic key semantics. | Compare with reference scan/oracle, test wrong snapshot or profile, and release pins/spill under cancellation. |
| `crates/samueldb-query/src/execution/pipeline.rs` | **pipeline:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-query/src/execution/join.rs` | Two snapshot-pinned streams and typed predicate -> streaming reference inner join, optimized equivalent independently. | NULL residuals and duplicate multiplicity, exact comparator and cleanup after cancellation. |
| `crates/samueldb-query/src/execution/aggregation.rs` | **aggregation:** Apply named operator to qualified typed inputs and immutable snapshot/profile; stage effects or return bounded result. Preserve authoritative state and deterministic key semantics. | Compare with reference scan/oracle, test wrong snapshot or profile, and release pins/spill under cancellation. |
| `crates/samueldb-query/src/execution/sort.rs` | **sort:** Apply named operator to qualified typed inputs and immutable snapshot/profile; stage effects or return bounded result. Preserve authoritative state and deterministic key semantics. | Compare with reference scan/oracle, test wrong snapshot or profile, and release pins/spill under cancellation. |
| `crates/samueldb-query/src/execution/filter.rs` | **filter:** Apply named operator to qualified typed inputs and immutable snapshot/profile; stage effects or return bounded result. Preserve authoritative state and deterministic key semantics. | Compare with reference scan/oracle, test wrong snapshot or profile, and release pins/spill under cancellation. |
| `crates/samueldb-query/src/execution/spill.rs` | Bounded execution reservation and authorized tenant id -> isolated spill with release on close. | Fail no-permission/no-space without raw data leak or making truncated query look complete. |
| `crates/samueldb-query/src/language/mod.rs` | **mod:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-query/src/language/sql/mod.rs` | **mod:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-query/src/language/sql/lexer.rs` | Valid UTF-8 SQL input plus byte/parse budget -> bounded tokens and source spans. | Malformed or unsupported token and long quoted input safely rejected. |
| `crates/samueldb-query/src/language/sql/parser.rs` | **parser:** Transform bounded structured values in the named role, using qualified version, encoding and comparator. Return typed invalid/incompatible/budget faults, not an approximate value. | Canonical/typed golden, malformed input, exhausted work and round-trip. |
| `crates/samueldb-query/src/language/sql/ast.rs` | **ast:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-query/src/language/sql/validation.rs` | **validation:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-query/src/language/document/mod.rs` | **mod:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-query/src/language/graph/mod.rs` | **mod:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-query/src/language/vector/mod.rs` | **mod:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-query/src/language/timeseries/mod.rs` | **mod:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Scope | L9: literal candidate | Review context |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L18: Planned source and manifests | Review section |
| Dependencies | L10: literal candidate | Review context |
| Data model | L9: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L9: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L10: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L14: Acceptance and failure handling | Review section |
| Reliability | L14: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L16: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L14: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L14: Acceptance and failure handling | Review section |
| Traceability | L18: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L14: Acceptance and failure handling | Review section |
| Open issues | L16: literal candidate | Review context |
| References | L18: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-E5C30A6824C23C69A0E9-D6BBFF85DF | 14 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `catalog`, `types`, `numeric`, `model`, `transaction`, `index-api`, `security`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L8–14, Inputs, outputs and ownership; L9: **Export surfaces:** Ast,BoundQuery,TypedIr,PhysicalPlan,RowStream.; existing IDs TEST-E5C30A6824C23C69A0E9-D6BBFF85DF | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L8–14, Inputs, outputs and ownership; L9: **Export surfaces:** Ast,BoundQuery,TypedIr,PhysicalPlan,RowStream.; existing IDs TEST-E5C30A6824C23C69A0E9-D6BBFF85DF | Review applicability and completeness |
| Failure/recovery | L15–18, Acceptance and failure handling; L16: Reference-vs-optimized parity, SQL UNKNOWN, exact aggregation, stale metadata and cancellation cleanup.; existing IDs TEST-E5C30A6824C23C69A0E9-D6BBFF85DF | Review applicability and completeness |
| Acceptance evidence | L15–18, Acceptance and failure handling; L16: Reference-vs-optimized parity, SQL UNKNOWN, exact aggregation, stale metadata and cancellation cleanup.; existing IDs TEST-E5C30A6824C23C69A0E9-D6BBFF85DF | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Query owns typed AST binding/UIR, optimizer, executor and bounded result interfaces under scoped snapshot with approved context.

Controlling and related design paths: [105-sdl-foundation-and-workspace.md](../105-sdl-foundation-and-workspace.md) · [07-query-runtime-and-indexes.md](../07-query-runtime-and-indexes.md) · [lib.contract.md](../../../crates/samueldb-query/src/lib.contract.md) · [validation.contract.md](../../../crates/samueldb-query/src/validation.contract.md) · [mod.contract.md](../../../crates/samueldb-query/src/optimizer/mod.contract.md).

### Normative behaviour and paired acceptance

**REQ-E5C30A6824C23C69A0E9-R153-01.** MUST retain direct internal dependency ceiling of catalog, types, numeric, model, transaction, index-api, security, resource and error, with only separately qualified optional language-api under R023 and no direct SDL or other frontend edge

**TEST-E5C30A6824C23C69A0E9-R153-01 (NotRun; verifies REQ-E5C30A6824C23C69A0E9-R153-01).** NotRun: Inspect approved minimal and optional neutral-frontend package graphs; reject direct SDL, GraphQL, SPARQL or Cypher frontend imports.

**REQ-E5C30A6824C23C69A0E9-R153-02.** MUST qualify reference-to-optimized parity without treating compilation or available provider as runtime enablement

**TEST-E5C30A6824C23C69A0E9-R153-02 (NotRun; verifies REQ-E5C30A6824C23C69A0E9-R153-02).** NotRun: Compare exact reference and candidate on duplicate NULL-bearing input with stale metadata; assert equivalent permitted result or refusal, not runtime activation merely from compiled optimizer.

### Applicability and remaining decisions

Crate owner contract; shared type/numeric, transaction, model, policy and resource authorities are not duplicated.

**Open before D4:** Actual build graph, reference parity and per-feature runtime qualification evidence remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Reconciliation only. Preserve existing identifiers, the MSDS schema, selected profiles, source boundaries, proven facts and graph. No design grade, artifact publication, format assignment or runtime qualification follows.

Controlling design references: [322-r048-query-index-contract.md](../322-r048-query-index-contract.md) · [357-r053-query-depth-contract.md](../357-r053-query-depth-contract.md).

**REQ-E5C30A6824C23C69A0E9-R166-01.** Query crate MUST keep the first local typed path independent of peer frontend admission and refuse index parity absence without execution. If separately admitted, reference scan selection precedes any execution; after starting a candidate no replay via fallback.

**TEST-E5C30A6824C23C69A0E9-R166-01 (NotRun; verifies REQ-E5C30A6824C23C69A0E9-R166-01).** NotRun: Remove generation/coverage proof from an optional candidate; preflight selects valid reference once. On a separate accepted candidate inject mid-read refusal and ensure no second path begins.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
