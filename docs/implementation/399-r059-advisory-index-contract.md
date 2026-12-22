---
document_id: "SDB-DOC-01BD303CD58E6F446702"
title: "Complete index-use evidence and scoped cache locality"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 164
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/399-r059-advisory-index-contract"
contract_level: 3
design_path: "docs/implementation/399-r059-advisory-index-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-01BD303CD58E6F446702-R164-01"]
test_ids: ["TEST-01BD303CD58E6F446702-R164-01"]
referenced_requirement_ids: ["F02","F18","F26","F46","F52","F74"]
prior_document_sha256: "1094ed3faab481126e628f436ef25229925ec0aeeddacc754852205ec183c5e6"
source_revision: "Rev145"
coverage_status: "R164 typed reference Query and advisory index design; Q0 scoped gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "081ff39a3a645d9c05efd115e8cdf923eee1892843330696afd9aaa14982d826"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-01BD303CD58E6F446702-R164-01","test":"TEST-01BD303CD58E6F446702-R164-01","status":"NotRun"}]
---

# Complete index-use evidence and scoped cache locality

**Revision 059 candidate · F02/F18/F26/F46/F52/F74.** Refines [index recovery](263-p080-index-rebuild-and-recovery.md), [scoped cache](225-p074-scoped-cache-admission.md), [workload telemetry](master-subdesigns/M17-workload-telemetry.md) and [adoption evidence](199-adaptive-promotion-and-rollback.md).

## Zero use must be evidenced, not inferred

Count authorized admitted iterator opens separately from successfully refined output contributions, keyed to exact descriptor/generation and sealed comparable workload. Collector absence, missed window or mixed generations means Unknown, not zero. Removal recommendation requires verified complete relevant coverage, no constraint/unique/replication/control dependency, and a qualified fallback for every dependent query profile. It cannot drop, retire or steal snapshot pins. Fresh owner approval follows [exact dependency fencing](400-r059-adaptive-policy-contract.md). Fixture no recorded opens on a uniqueness index and no opens for ordinary index during instrumentation outage: both ineligible with distinct scoped reason; complete zero-use may recommend only.

## Measure locality within an authorized cache scope

For one exact cache class/generation, measure bounded reuse distance as count of distinct admitted entries touched since prior touch, bucketed into fixed approved thresholds from private ephemeral cache-owned recency. Persist only scoped aggregate bucket evidence, not hot key identities/digests or cross-tenant recency. Missing/evicted history or restart is Unknown; it cannot imply cold access or desired cache increase. Resize suggestion requires authorized memory budget and controlled comparison. A,B,A in same scope yields reuse distance 1 for second A; B in another tenant does not affect it. Missing retained state refuses measurement.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Complete index-use evidence and scoped cache locality | Review section |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L7: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L11: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L11: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L1: Complete index-use evidence and scoped cache locality | Review section |
| Testing | L1: Complete index-use evidence and scoped cache locality | Review section |
| Acceptance criteria | L1: Complete index-use evidence and scoped cache locality | Review section |
| Traceability | L1: Complete index-use evidence and scoped cache locality | Review section |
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

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md) · [index.contract.md](../../crates/samueldb-index-api/src/index.contract.md) · [index_provider.contract.md](../../crates/samueldb-index-api/src/index_provider.contract.md) · [322-r048-query-index-contract.md](322-r048-query-index-contract.md).

**REQ-01BD303CD58E6F446702-R164-01.** Advisory accounting MUST NOT count first G1-V proof checks as physical iterator opens, output contributions or provider qualification. Any optional diagnostic remains bounded and scope-safe; no sampling can establish runtime readiness or trigger action.

**TEST-01BD303CD58E6F446702-R164-01 (NotRun; verifies REQ-01BD303CD58E6F446702-R164-01).** NotRun: Measure one eligible and one ineligible private proof with no provider selected: zero opens in verified instrumentation, no contributed output and no build/drop recommendation authorized by proof.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.
