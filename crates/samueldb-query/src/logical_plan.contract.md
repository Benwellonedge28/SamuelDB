---
document_id: "SDB-DOC-059AE7B9EEF16BB978DC"
title: "Rust contract: crates/samueldb-query/src/logical_plan.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 14
package_revision: 216
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/logical_plan.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/logical_plan.contract.md"
implementation_path: "crates/samueldb-query/src/logical_plan.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-059AE7B9EEF16BB978DC-9E73E878F3","REQ-059AE7B9EEF16BB978DC-53D0C7ED15","REQ-059AE7B9EEF16BB978DC-R153-01","REQ-059AE7B9EEF16BB978DC-R153-02","REQ-059AE7B9EEF16BB978DC-R164-01","REQ-059AE7B9EEF16BB978DC-R168-01","REQ-059AE7B9EEF16BB978DC-R169-01","REQ-059AE7B9EEF16BB978DC-R170-01","REQ-059AE7B9EEF16BB978DC-R171-01","REQ-059AE7B9EEF16BB978DC-R172-01","REQ-059AE7B9EEF16BB978DC-R186-01","REQ-059AE7B9EEF16BB978DC-R192-01","REQ-059AE7B9EEF16BB978DC-R194-01","REQ-059AE7B9EEF16BB978DC-R215-01","REQ-059AE7B9EEF16BB978DC-R216-01"]
test_ids: ["TEST-059AE7B9EEF16BB978DC-2B1D6194EB","TEST-059AE7B9EEF16BB978DC-48C4A42302","TEST-059AE7B9EEF16BB978DC-E7C1DD2897","TEST-059AE7B9EEF16BB978DC-R153-01","TEST-059AE7B9EEF16BB978DC-R153-02","TEST-059AE7B9EEF16BB978DC-R164-01","TEST-059AE7B9EEF16BB978DC-R168-01","TEST-059AE7B9EEF16BB978DC-R169-01","TEST-059AE7B9EEF16BB978DC-R170-01","TEST-059AE7B9EEF16BB978DC-R171-01","TEST-059AE7B9EEF16BB978DC-R172-01","TEST-059AE7B9EEF16BB978DC-R186-01","TEST-059AE7B9EEF16BB978DC-R192-01","TEST-059AE7B9EEF16BB978DC-R194-01","TEST-059AE7B9EEF16BB978DC-R215-01","TEST-059AE7B9EEF16BB978DC-R216-01"]
referenced_requirement_ids: ["F17","F59","F62","F66","P099"]
prior_document_sha256: "9d900e0e8e7f2a04b10396be96571c5f2d73bba6c305534a3f37c8b7c62f425d"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4c0eaa2e7d3b025688e3beb49a9f53b7fef5baf11af3395fbb643aface3b16da"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-059AE7B9EEF16BB978DC-9E73E878F3","REQ-059AE7B9EEF16BB978DC-53D0C7ED15"],"dependency":["TEST-059AE7B9EEF16BB978DC-E7C1DD2897"],"verification":["TEST-059AE7B9EEF16BB978DC-E7C1DD2897"]}}
paired_requirement_tests: [{"requirement":"REQ-059AE7B9EEF16BB978DC-R153-01","test":"TEST-059AE7B9EEF16BB978DC-R153-01","status":"NotRun"},{"requirement":"REQ-059AE7B9EEF16BB978DC-R153-02","test":"TEST-059AE7B9EEF16BB978DC-R153-02","status":"NotRun"},{"requirement":"REQ-059AE7B9EEF16BB978DC-R164-01","test":"TEST-059AE7B9EEF16BB978DC-R164-01","status":"NotRun"},{"requirement":"REQ-059AE7B9EEF16BB978DC-R168-01","test":"TEST-059AE7B9EEF16BB978DC-R168-01","status":"NotRun"},{"requirement":"REQ-059AE7B9EEF16BB978DC-R169-01","test":"TEST-059AE7B9EEF16BB978DC-R169-01","status":"NotRun"},{"requirement":"REQ-059AE7B9EEF16BB978DC-R170-01","test":"TEST-059AE7B9EEF16BB978DC-R170-01","status":"NotRun"},{"requirement":"REQ-059AE7B9EEF16BB978DC-R171-01","test":"TEST-059AE7B9EEF16BB978DC-R171-01","status":"NotRun"},{"requirement":"REQ-059AE7B9EEF16BB978DC-R172-01","test":"TEST-059AE7B9EEF16BB978DC-R172-01","status":"NotRun"},{"requirement":"REQ-059AE7B9EEF16BB978DC-R186-01","test":"TEST-059AE7B9EEF16BB978DC-R186-01","status":"NotRun"},{"requirement":"REQ-059AE7B9EEF16BB978DC-R192-01","test":"TEST-059AE7B9EEF16BB978DC-R192-01","status":"NotRun"},{"requirement":"REQ-059AE7B9EEF16BB978DC-R194-01","test":"TEST-059AE7B9EEF16BB978DC-R194-01","status":"NotRun"},{"requirement":"REQ-059AE7B9EEF16BB978DC-R215-01","test":"TEST-059AE7B9EEF16BB978DC-R215-01","status":"Pass"},{"requirement":"REQ-059AE7B9EEF16BB978DC-R216-01","test":"TEST-059AE7B9EEF16BB978DC-R216-01","status":"Pass"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r215_evidence: {"scope":"independent private Q0 structural source fixture; no active Query package","status":"Pass","live_Q0_runtime":"NotRun","broader_maturity":"unchanged"}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
---

# Rust contract: crates/samueldb-query/src/logical_plan.rs

**Revision 023 SDL seam:** Authorized typed UIR stays in query; unbound frontend nodes are never accepted as executable plans. [Shared authority](../../../docs/implementation/107-sdl-universal-ir-and-authority.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/logical_plan.rs` · **Owner:** [query authority](../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../docs/implementation/features/F17.md), [F59](../../../docs/implementation/features/F59.md), [F62](../../../docs/implementation/features/F62.md), [F66](../../../docs/implementation/features/F66.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized bound expressions, catalog and named snapshot → typed logical plan with row references and obligations.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Attach stable field IDs, compatibility, predicate/mask, cardinality/order metadata and snapshot dependencies to every relevant node.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject unsupported mixes or unknown type/policy semantics before a physical plan can materialize data.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A visible projection over an unauthorized bound field fails before it appears in optimizer input, output or EXPLAIN.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Frozen prepared invocations across catalog changes (R072)

Material dependency includes stable IDs, semantic revisions of referenced functions/defaults/constraints, and ordered parameter/output contracts. Do not silently rebind names or substitute a new declared default, even if the result columns have the same names/types. Index-only physical improvements may preserve the exact manifest.

## Exact binary SQL set operations (R077)

SetOp records binary role order, kind and multiplicity, coherent snapshot, each ordered operand descriptor and output contract. Output is explicitly unordered. EXCEPT is not commutative; rewrites cannot move predicates past policy or replace set tuple equality with SQL predicate truth.

## Query semantics and completion (R080)

Keep ordered role identity and equality/coercion policy in bound semantics. EXCEPT A,B differs from EXCEPT B,A on A=[1], B=[] even with the same output type. Physical index substitution cannot alter role order.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-072](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-072), [M15-001](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m15-001).

Front ends lower into shared bound operator roles only after preserving their declared multiset, absence, type and comparison rules. Freeze the semantic profile with each node. A document Missing test may not lower to SQL IS NULL just because both plans have a nullable-shaped output; unrepresentable semantics refuse rather than shading shared UIR meaning.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input FullyBoundDependencies, OrderedRoleGraph and RequestedSemantics; output frozen typed logical manifest with no provider lease. Require congruent roles and explicit equality/order/absence/error contracts before physical planning. On unrepresentable semantics drop builder without solver effects. Fixture: EXCEPT L,R and R,L stay distinct; an equivalent index replacement does not modify the role manifest.

## Paired interface R089 · Q03

[Integration rule Q03](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q03) · [Counterpart](../../../crates/samueldb-query/src/statement.contract.md).

Q03 · Consumer of statement. Verify immutable bound read role and cut before constructing shared logical nodes; never repair missing role by guessing from projected row shape. Keep binary operand ordering and exact comparator/type fingerprints across physical replans. Fixture: EXCEPT left/right role reversal changes semantic identity; a staged write with the same output schema is still inadmissible.

## Implementation acceptance R096-QUERY-10

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C10 swapped noncommutative operands. Under separately qualified SQL-SET1 compare EXCEPT ALL L=[x,x],R=[x] and the swapped request. Bound role order has distinct manifest; first exact bag contains one x, second is empty only after required operands complete. Deliberately reuse L,R manifest for swapped request; binder/validator refuses before operator dispatch. Evidence includes ordered operand roles and exact multiplicity class.

## End-to-end schedule R102-Q03-1

[Implementation schedule Q03](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#q03) · [Step 2](../../../crates/samueldb-index-api/src/lib.contract.md#end-to-end-schedule-r102-q03-2) · [Step 3](../../../crates/samueldb-query/src/execution/spatial_join.contract.md#end-to-end-schedule-r102-q03-3). Documentary acceptance only; not executed.

Q03 role 1. In separately qualified optional exact planar spatial-join profile, bind left and right source roles, one coherent cut, exact named reference-space/axes and closed intersection predicate before planning. Fixture A's rectangle [0,2]×[0,2] touches B's [2,3]×[2,3] at one corner. A swapped axis version with identical coordinate bytes cannot use the same semantic manifest, and unsupported join composition refuses before candidates.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Record ordered role manifests, requested comparison/space/axis semantics, authorization dependencies and reference result contract from the optional planar spatial-join schedule. Independently compare fixture manifests after swapping axes and after a provider-only qualified physical change. The former is noninterchangeable; the latter must not rewrite bound semantic roles. Silent bound-role coercion blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Accept only admitted typed expressions, immutable catalog dependency roles and coherent snapshot identity through existing query-internal interfaces. Keep logical manifest independent of physical provider generation; publish only a scoped immutable plan, not a live lease. A provider cannot inject comparator or omission semantics into this layer, and failed role/contract equality prevents reuse rather than rebuilding a new meaning under the old plan identity.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Same immutable role order/cut/semantic witness permits compatible physical replan without rebinding. An EXCEPT role swap, changed comparator, or absent authoritative permission is distinct bound semantics, not fixed by output type match. Dispose private plan/rewrite readiness and retain caller ownership. Retry through explicit authorized fresh bind or qualified equivalent alternative, never reinterpret detached AST/role graph under current names.

## Master clause reconciliation R118 M09-072

[Pinned master clause M09-072](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L455-L455) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m09-072). Reviewed-partial; design only, runtime NotRun.

Keep model-specific logical role and its exact type/absence/ordering contract in shared UIR, including distinct image or temporal roles where meaningful. A structurally identical row projection from graph, document or relation cannot erase per-model scoping, multiplicity, lifecycle or missing-coverage semantics. Only semantic-preserving lowering under the selected profile may reuse a plan, not coincidental output shape.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later bound UIR/planning capability for admitted frontend/model operations; G1-V typed calls require exact authoritative descriptor binding, not general logical optimizer. Need immutable role/effect/cut/semantic manifest with unsupported-role and corrupted-input refusal proven. While gated do not claim bare syntax or exact typed read success as UIR parity; requalify semantic revision/comparator on changes.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Take captured scoped typed roles and stable dependencies from query binder/catalog evidence, then produce backend-independent exact UIR. No reverse dependency on SDL/SQL adapter implementation or storage family to define shared semantics. Query owns plan construction; effects and read publication remain assigned owners. Missing qualified comparator or operator profile refuses, never treat provider ordering or representation as implicit semantics.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Under optional SQL-SET1 bind EXCEPT ALL L=[1,1],R=[1] and reversed roles. Independent tuple-bag arithmetic yields one 1 and empty respectively, proving ordered role manifest cannot be reused across noncommutative swap even with same projection. Retain semantic/cut/role digests and exact duplicate-preserving result plus incompatible physical reroute rejection.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-021

**Plan fingerprint wide scope.**

- **Input and exact expected result:** Optional typed SQL-SET1 EXCEPT ALL with Integer bags L=[2^100,2^100], R=[2^100+1] yields two occurrences of 2^100; reversing roles yields single 2^100+1. Independent arbitrary-width occurrence table distinguishes both value identities and role order even if rounded displays coincide
- **Scope, failure and reviewer evidence:** Held manifest is exact logical evidence only, not generic SQL in G1-V or cross-model approval. Refuse semantically mismatched provider comparator/role order and show independent actual bag/metadata rather than approximate aggregate counts.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L57: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L83: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L95: Release qualification relevance R125 | Review section |
| Observability | L71: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L41: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-059AE7B9EEF16BB978DC-9E73E878F3 | 14 | requirement_group |
| REQ-059AE7B9EEF16BB978DC-53D0C7ED15 | 19 | requirement_group |
| TEST-059AE7B9EEF16BB978DC-2B1D6194EB | 24 | evidence_group |
| TEST-059AE7B9EEF16BB978DC-48C4A42302 | 71 | evidence_group |
| TEST-059AE7B9EEF16BB978DC-E7C1DD2897 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L48–53, Implementation handoff R087; L52: Input FullyBoundDependencies, OrderedRoleGraph and RequestedSemantics; output frozen typed logical manifest with no provider lease. Require congruent roles and explicit equality/order/absence/error contracts before physical planning. On unrepresentable semantics drop builder without solver effects. Fixture: EXCEPT L,R and R,L stay distinct; an equivalent index replacement does not modify the role manifest. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Attach stable field IDs, compatibility, predicate/mask, cardinality/order metadata and snapshot dependencies to every relevant node.; existing IDs REQ-059AE7B9EEF16BB978DC-9E73E878F3, REQ-059AE7B9EEF16BB978DC-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L102–107, Dependency and authority boundary R128; L106: Take captured scoped typed roles and stable dependencies from query binder/catalog evidence, then produce backend-independent exact UIR. No reverse dependency on SDL/SQL adapter implementation or storage family to define shared semantics. Query owns plan construction; effects and read publication remain assigned owners. Missing qualified comparator or operator profile refuses, never treat provider ordering or representation as implicit semantics.; existing IDs TEST-059AE7B9EEF16BB978DC-E7C1DD2897 | Review applicability and completeness |
| Failure/recovery | L84–89, Failure decisions R116; L88: Same immutable role order/cut/semantic witness permits compatible physical replan without rebinding. An EXCEPT role swap, changed comparator, or absent authoritative permission is distinct bound semantics, not fixed by output type match. Dispose private plan/rewrite readiness and retain caller ownership. Retry through explicit authorized fresh bind or qualified equivalent alternative, never reinterpret detached AST/role graph under current names. | Review applicability and completeness |
| Acceptance evidence | L108–113, Implementation evidence packet R133; L112: Under optional SQL-SET1 bind EXCEPT ALL L=[1,1],R=[1] and reversed roles. Independent tuple-bag arithmetic yields one 1 and empty respectively, proving ordered role manifest cannot be reused across noncommutative swap even with same projection. Retain semantic/cut/role digests and exact duplicate-preserving result plus incompatible physical reroute rejection.; existing IDs TEST-059AE7B9EEF16BB978DC-E7C1DD2897 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-059AE7B9EEF16BB978DC-9E73E878F3, REQ-059AE7B9EEF16BB978DC-53D0C7ED15 and existing verification identifiers TEST-059AE7B9EEF16BB978DC-E7C1DD2897 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized bound expressions and stable catalog/snapshot evidence → typed logical plan.

Controlling and related design paths: [query.md](../../../docs/implementation/crates/query.md) · [mod.contract.md](language/mod.contract.md) · [physical_plan.contract.md](physical_plan.contract.md) · [validation.contract.md](validation.contract.md).

### Normative behaviour and paired acceptance

**REQ-059AE7B9EEF16BB978DC-R153-01.** MUST carry stable field identity, scope and comparator/policy obligations with relevant nodes

**TEST-059AE7B9EEF16BB978DC-R153-01 (NotRun; verifies REQ-059AE7B9EEF16BB978DC-R153-01).** NotRun: Rename displayed field while retaining bound identity; verify plan continues to reference immutable identity, not reconstructed name.

**REQ-059AE7B9EEF16BB978DC-R153-02.** MUST refuse inert syntax or incomplete binding as executable logical plan

**TEST-059AE7B9EEF16BB978DC-R153-02 (NotRun; verifies REQ-059AE7B9EEF16BB978DC-R153-02).** NotRun: Pass neutral AST with a predicate field unresolved; assert no typed plan and no provider invocation.

### Applicability and remaining decisions

Query logical plan/UIR ownership, no source parser effect authority.

**Open before D4:** Typed dependency and planner-to-executor interface verification remains unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Applies only to the selected first G1-V Rust typed one-relation read candidate; no other language/optimizer, format, graph or execution-path semantics are activated.

Controlling design references: [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [357-r053-query-depth-contract.md](../../../docs/implementation/357-r053-query-depth-contract.md).

**REQ-059AE7B9EEF16BB978DC-R164-01.** The selected Rust typed plan MUST contain exactly one operation-scoped relation Scan, zero or one typed Filter, and one ordered Project naming an explicit output list; no second read cut, joins, aggregation or implicit column widening. Bind stable field IDs, types/nullability and schema/comparer/scope from the same selected root.

**TEST-059AE7B9EEF16BB978DC-R164-01 (NotRun; verifies REQ-059AE7B9EEF16BB978DC-R164-01).** NotRun: Submit a one-relation project then a similar plan with second relation or implicit extra projection field. The latter fails before touching a read port; the former retains requested column order.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed local SQL0-to-G1-V-Q0 intersection only. Full historical SQL0 design and native typed Q0 entry remain unmodified. No new dependencies, provider, public metadata surface or parsed authority granted.

Controlling design references: [98-sql0-binding-and-exact-predicates.md](../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [99-sql0-reference-plan-and-results.md](../../../docs/implementation/99-sql0-reference-plan-and-results.md) · [validation.contract.md](validation.contract.md).

**REQ-059AE7B9EEF16BB978DC-R168-01.** MUST lower the validated bridge to exactly the already-supported same-cut Scan → optional typed Filter → ordered explicit Project. Pin admitted PK order, stable object/field IDs, typed constant associations and original authority; no new Sort, Limit, continuation, independent descriptor reload or sequential execution of unbound syntax nodes.

**TEST-059AE7B9EEF16BB978DC-R168-01 (NotRun; verifies REQ-059AE7B9EEF16BB978DC-R168-01).** NotRun: Bind two named fields in order [b,a] at S1; replace a descriptor/name at S2. The admitted S1 attempt either yields [b,a] on its original authorized cut or refuses stale scope, never rebinds to S2.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Candidate SDL-0 edition 0.1 → local G1-V-Q0 only. Existing native Q0, SQL0 bridge, wider SDL design and dependency graph unchanged. No runtime admission or result qualification claimed.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-059AE7B9EEF16BB978DC-R169-01.** MUST lower supported SDL bridge statements into the same admitted Q0 Scan → optional Filter → ordered explicit Project at one pinned relation/cut. Preserve exact type tags and value normalization (including declared INT/DEC/RAT), ordered fields, private source-phase mapping and scoped authority. Broader OrderedLimit/Join nodes are not selected, and unsupported Q0 expression semantics refuse rather than approximate.

**TEST-059AE7B9EEF16BB978DC-R169-01 (NotRun; verifies REQ-059AE7B9EEF16BB978DC-R169-01).** NotRun: Bind DEC "12.30" and RAT "6/8" under matching declared columns; retain exact Decimal and Rational types. A request that requires comparing them by implicit coercion cannot produce a bound plan or other backend call.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Proposed SQLJ1-local G1-V narrow reference-only candidate. Preserves broader legacy SQL-J1 and all prior SQL0/SDL0/Q0 cells. No graph expansion, activation or runtime claim.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [103-sqlj1-plan-parity-and-failures.md](../../../docs/implementation/103-sqlj1-plan-parity-and-failures.md) · [catalog.contract.md](../../samueldb-catalog/src/catalog.contract.md).

**REQ-059AE7B9EEF16BB978DC-R170-01.** MUST bind two distinct local role slots to already authorized descriptors on the same owner Read, instance, scope, epoch, frontier and live policy basis. Stable input identities are role-qualified (role, ObjectID, FieldID); equal ObjectID in self join does not unify role or permit scopes. Preserve ON and WHERE as separately checked predicates and exact independent projection order.

**TEST-059AE7B9EEF16BB978DC-R170-01 (NotRun; verifies REQ-059AE7B9EEF16BB978DC-R170-01).** NotRun: Same object read with aliases L/R and output L.id,R.id retains two qualifiers and independent roles. A right descriptor from another parent or newer snapshot is refused before opening left scan even if bytes and labels match.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed G1-V-AGG0 / agg0-global first exact typed local global serial reducer; separate opt-in only. No production activation, format/graph change, broad language function recognition or runtime qualification.

Controlling design references: [aggregation.contract.md](execution/aggregation.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md).

**REQ-059AE7B9EEF16BB978DC-R171-01.** MUST pin one exact owner-qualified source descriptor and schema/comparator cut for the complete attempt, with single reference scan and approved global reducers; no filter. Fixed output is one row with columns following explicit reducer-role order; COUNT columns are non-null exact Integer, SUM columns nullable exact Integer; duplicate reducer descriptors explicitly remain distinct positional slots, independently charged.

**TEST-059AE7B9EEF16BB978DC-R171-01 (NotRun; verifies REQ-059AE7B9EEF16BB978DC-R171-01).** NotRun: Reducer request [SUM(x),COUNT(*),COUNT(x),SUM(x)] for [NULL,7,-7] yields ordered [Integer(0),Integer(3),Integer(2),Integer(0)] with four independently charged slots; for no qualifying rows returns [typed Integer Null,Integer(0),Integer(0),typed Integer Null] with identical output descriptor.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

G1-V-GROUP0 / agg0-grouped, synthetic typed local serial design only. Existing AGG0 and native/SQL/SDL profiles remain unchanged; no format, dependency, or runtime activation.

Controlling design references: [aggregation.contract.md](execution/aggregation.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [field.contract.md](../../samueldb-schema/src/field.contract.md).

**REQ-059AE7B9EEF16BB978DC-R172-01.** MUST pin one original authorized Relation descriptor/cut and produce exact typed Integer-key groups ordered numeric ascending with explicit Null group last when present. Output key is slot zero with declared source nullability; reducers occupy separate synthetic ordinal slots in stated order even if repeated, preserve AGG0 output typing, and create no Catalog fields. Empty scan produces zero groups with the same output descriptor.

**TEST-059AE7B9EEF16BB978DC-R172-01 (NotRun; verifies REQ-059AE7B9EEF16BB978DC-R172-01).** NotRun: On group keys [256,-2,2,NULL,-2] and reducers [COUNT(*),COUNT(*)], result keys are [-2,2,256,NULL] with [2,1,1,1] counts repeated in distinctly charged columns. Empty input returns zero rows with the key/measure types unchanged.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 186 — Proposed Q0-ORDER1 exact local ranking

For separately proposed Q0-ORDER1 only, a bound cell record carries one exact nullable Integer FieldId, qualified usage authorization, fixed ASC NULLS LAST, same immutable Relation and cut identity, and the existing filter and projection. The order field may be absent from the output projection, but not from binding and access checks; do not load candidate rows to decide whether that check is necessary. No implicit tie expressions or cross-profile lowering.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [physical_plan.contract.md](physical_plan.contract.md) · [sort.contract.md](execution/sort.contract.md) · [99-sql0-reference-plan-and-results.md](../../../docs/implementation/99-sql0-reference-plan-and-results.md).

**REQ-059AE7B9EEF16BB978DC-R186-01.** Q0-ORDER1 MUST bind order authorization before scanning even when the order field is not returned or the relation is empty.

**TEST-059AE7B9EEF16BB978DC-R186-01 (NotRun; verifies REQ-059AE7B9EEF16BB978DC-R186-01).** O-02: expose projected label but deny use of the Integer key on an empty relation; observe refusal and zero scan opens.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [sort.contract.md](execution/sort.contract.md).

**REQ-059AE7B9EEF16BB978DC-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-059AE7B9EEF16BB978DC-R192-01 (NotRun; verifies REQ-059AE7B9EEF16BB978DC-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

Produce existing native model Get of opaque KV ObjectRef and canonical Key; no separate authority carrier, projection, predicate, ORDER/LIMIT or scan.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [validation.contract.md](validation.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-059AE7B9EEF16BB978DC-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-059AE7B9EEF16BB978DC-R194-01 (NotRun; verifies REQ-059AE7B9EEF16BB978DC-R194-01).** Lookup intent cannot yield Scan plan even if expected cardinality one.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R215 — Independent private Q0 source candidate

**REQ-059AE7B9EEF16BB978DC-R215-01.** Retain one exact borrowed layout identity, its primary declaration, one explicit ordered projection and optional structurally checked predicate. No identity-only reconstruction, second source, plan rewrite, provider selection or public execution.

**TEST-059AE7B9EEF16BB978DC-R215-01 (Pass; verifies REQ-059AE7B9EEF16BB978DC-R215-01).** Observed in the independent Rust test harness against the exact Rev214 owner libraries: original_layout_frozen_roles_reference_filter_then_projection. Actual owner-derived same layout remains matched, primary ID retained, explicit reordered projection remains [role3,role1], and private guard evaluation is independently checked.

This is evidence for the stated local structural/evaluation helper only, not a live Q0 read, policy or attempt admission, complete result publication, runtime qualification, provider readiness, or a new build/profile selection. Existing document-level NotRun, historical requirements and outstanding gates remain unchanged. The private candidate source and its associated contract are colocated; the separate scratch test harness is not part of the repository source graph.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-059AE7B9EEF16BB978DC-R216-01.** Retain exactly one original borrowed layout identity and primary declaration, explicit ordered projection and optional checked predicate. Lower no other mode, expression source, second relation or independent input.

**TEST-059AE7B9EEF16BB978DC-R216-01 (Pass; verifies REQ-059AE7B9EEF16BB978DC-R216-01).** Observed host integration q0_real_owner_exact_order_pinned_cut_and_independent_charged_attempts: exact original pinned relation result, ordered requested projection and independent charged attempts preserve the original Read. No ordered supplemental profile or second relation qualified.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.
