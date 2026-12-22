---
document_id: "SDB-DOC-F496FCACD723051A236B"
title: "Query rewrites and comparer-bound index eligibility"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 164
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/322-r048-query-index-contract"
contract_level: 3
design_path: "docs/implementation/322-r048-query-index-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F496FCACD723051A236B-R164-01"]
test_ids: ["TEST-F496FCACD723051A236B-R164-01"]
referenced_requirement_ids: ["F08","F17","F18","F59","F83"]
prior_document_sha256: "09149ba55076039d11117c503fcfc6a7fdeb8857f7abd680c43ef17aff40dfb5"
source_revision: "Rev145"
coverage_status: "R164 typed reference Query and advisory index design; Q0 scoped gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5a9549967f8bfedd2cb3c00ae5efe2f7565c0204d17b8547ff1f78358d101fb0"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-F496FCACD723051A236B-R164-01","test":"TEST-F496FCACD723051A236B-R164-01","status":"NotRun"}]
---

# Query rewrites and comparer-bound index eligibility

**Revision 048 candidate · F08/F17/F18/F59/F83.** Refines [SQL0 predicates](98-sql0-binding-and-exact-predicates.md), [SQLJ1 parity](103-sqlj1-plan-parity-and-failures.md), [query and indexes](07-query-runtime-and-indexes.md), [prepared semantic identity](317-r047-query-wire-evolution.md), and [online index qualification](208-p071-online-index-qualification.md).

## Preserve guarded errors

Bind and authorize every referenced expression before optimization, including guards that always skip execution. Derive effects, totality, evaluation phase and possible errors from trusted typed descriptors, not connector claims. Reorder, eliminate or push down a subtree only if it is pure, deterministic and total on the full authorized domain and the guards, reachability, order and source-phase observations of remaining fallible terms stay unchanged. For left joins also prove the existing ON-versus-WHERE and null-extension parity; do not let predicate totality erase this requirement. Otherwise retain the reference evaluation and source checks, or refuse if not available. Fixture: FALSE AND fallible-comparison suppresses the comparison error; UNKNOWN AND comparison that returns a typed failure may not; unauthorized field binding denies before either evaluation.

## Hash eligibility versus exact identity

Define a versioned EqualityKey projection for an admitted comparator with obligation comparator-equal implies identical key bytes. Materialize only through ordered authoritative inputs; collision refinement is still necessary but cannot repair missing candidates in another bucket. The admitted exact decimal comparator uses normalized coefficient and exponent and one canonical zero while retaining optional separate presentation scale in the value. Do not convert through floating point. Null is a separate descriptor/class, never a SQL equals match. Open old generations only if their comparator/projection version matches; otherwise rebuild or fall back to qualified exact scan. Fixture: 1.0 and 1.00 both match query value 1.000 with metadata preserved; forced collision with 2.0 is filtered by the authoritative comparator.

## Prove partial-index coverage for each query

Partial membership uses bound P=TRUE only. After current policy and read-cut verification, prove Q=TRUE implies P=TRUE in the initial profile only when the same bound P occurs as a positive top-level conjunction term in Q. Require pure total P, identical catalog fields/types/comparator and frozen parameters, and the applicable membership generation. Do not infer range implication or introduce a partial/unknown union. A complete ready index generation proves membership, not coverage of arbitrary Q. Fixture: indexed P amount>0 supports amount>0 AND group=7; cannot support amount>0 OR group=7 when a group-7 amount is Null.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L11: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | L5: Preserve guarded errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: Query rewrites and comparer-bound index eligibility | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Design-only first G1-V adjunct. The reference implementation is the only selected query path; no physical provider, online activation, dependency, format, write, runtime claim or D4 promotion is implied.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md) · [index_descriptor.contract.md](../../crates/samueldb-index-api/src/index_descriptor.contract.md) · [index_error.contract.md](../../crates/samueldb-index-api/src/index_error.contract.md) · [index_provider.contract.md](../../crates/samueldb-index-api/src/index_provider.contract.md) · [index_scan.contract.md](../../crates/samueldb-index-api/src/index_scan.contract.md).

**REQ-F496FCACD723051A236B-R164-01.** First G1-V preflight MUST remain reference-only, single-relation and limited to its existing typed read grammar with exactly matching scope/catalog, immutable snapshot, predicate, overlay and exact comparator/key semantics. Reject partial coverage absent identical pure total bound positive conjunct and compatible NULL policy; reject unsupported/mixed predicates and unproved coverage; never change visible rows, order, status, page sizing, continuation, error precedence or completion, and perform no alternate provider dispatch.

**TEST-F496FCACD723051A236B-R164-01 (NotRun; verifies REQ-F496FCACD723051A236B-R164-01).** NotRun: Run the pinned Integer key fixture -1,2,256 at page size two with applicable and stale descriptor evidence; both return -1,2 then 256, same end and cursor scope. Switch to changed overlay, mismatched comparator and zero effective capacity independently; existing reference refusal remains authoritative.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.
