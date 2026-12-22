---
document_id: "SDB-DOC-315AACFD6E38C32BC415"
title: "P040: exact columnar materialized views"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/256-p040-columnar-materialized-views"
contract_level: 3
design_path: "docs/implementation/256-p040-columnar-materialized-views.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-315AACFD6E38C32BC415-R166-01"]
test_ids: ["TEST-315AACFD6E38C32BC415-R166-01"]
referenced_requirement_ids: ["F17","F47","P040"]
prior_document_sha256: "7711841854b5e2e7672dff8cac6dd5c23f8e84c6162265a1a80c0bf7fd7cb9c6"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "de19263b3f43e9c15667fd8c1da8eef692e1fa198540ac25742c78d2278a9fae"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-315AACFD6E38C32BC415-R166-01","test":"TEST-315AACFD6E38C32BC415-R166-01","status":"NotRun"}]
---

# P040: exact columnar materialized views

**Revision 075:** [Exact-cut selection](../../crates/samueldb-model/src/relational/view.contract.md) and [pinned manifest readers](../../crates/samueldb-query/src/execution/incremental_view.contract.md) distinguish retained historical results from newer refreshes.

**F47/F17 candidate.** Bind view ID, exact typed plan, source cut and schema/comparator, current policy scope and declared freshness. Immutable stripe has row span, field/type IDs, bounded column buffers, verified monotonic offsets with proven final length, and presence versus validity maps where admitted. Missing is not present Null. Start with authorized reference scan at exact cut; verify typed row multiset and ordered projection only when specified.

Refresh consumes exact authoritative ordered commits and deduplicates by scoped applied event identity. Retract and add contributions only where the aggregate rule qualifies; otherwise rebuild under a new pinned cut or mark ineligible. Publish stripes, manifest and claimed applied frontier in one transaction. Storage cache cannot advertise newer data than its proof. Catalog/policy invalidation, corruption and change gaps refuse service or use independently authorized exact base plan. External columnar interchange separately qualifies exact precision and null/missing transport; no claimed Arrow compatibility.

Fixtures: exact SUM parity, duplicate replay, crash before frontier publish, forged offset and revocation. Wrong scope cannot read cached stripes or infer hidden totals.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L5: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L5: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L5: literal candidate | Review context |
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


## Revision 166 — Architecture and owner boundary reconciliation

Scoped cross-owner design clarification only. Original revision text and byte assignments remain intact. No source, format, provider, graph or profile activation; applicable acceptance remains NotRun.

Controlling design references: [222-p054-exact-sql-grouping.md](222-p054-exact-sql-grouping.md).

**REQ-315AACFD6E38C32BC415-R166-01.** View refresh MUST publish same-scoped exact successor data image and verified frontier together under current policy and dependency closure; missing preceding authoritative effect cannot be bridged by a correctly formed later batch.

**TEST-315AACFD6E38C32BC415-R166-01 (NotRun; verifies REQ-315AACFD6E38C32BC415-R166-01).** NotRun: Replay committed D8 then receive valid D10 without D9; exact cut remains D8, no duplicate aggregate effect, and current status is not asserted.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
