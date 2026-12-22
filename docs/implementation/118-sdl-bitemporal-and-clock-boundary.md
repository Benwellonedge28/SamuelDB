---
document_id: "SDB-DOC-49134594C3323AE5C73B"
title: "Later SDL temporal evolution: valid time, recorded time and clock claims"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/118-sdl-bitemporal-and-clock-boundary"
contract_level: 3
design_path: "docs/implementation/118-sdl-bitemporal-and-clock-boundary.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "da4d4629e5309a6356869c0985e05425822b4679fcdb3fb7396610c3f35a3bf5"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "19c2d801ece72fd2876f3dcc9ee49c0f20f36cc8d16439754460891a019eb885"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Later SDL temporal evolution: valid time, recorded time and clock claims

**Not enabled in SDL-T1.** Keep this design separate from [exact commit history](116-sdl-t1-historical-query-profile.md). A commit position is an ordered coordinate within one authority lineage. Recorded time is when knowledge was visible in that lineage; valid time is when a fact applies in the modeled world. Neither is automatically a device wall-clock reading, business event time, change-feed delivery time or filesystem timestamp. [SQL Server’s temporal-query documentation](https://learn.microsoft.com/en-us/sql/relational-databases/tables/temporal/query-data) provides precedent for a documented system-time axis; SamuelDB’s two-axis typed design does not claim that dialect or isolation behavior.

## Candidate later axes

| Axis | Required context | Prohibited shortcut |
|---|---|---|
| Recorded | Verified store/domain and history lineage, immutable commit coordinate, covered epochs and known authority. | Pretend wall-time or commit number is comparable across independent databases or forks. |
| Valid | Declared semantic type (civil date or instant), calendar/zone/version where applicable, interval endpoints, explicit treatment of infinity and overlap policy. | Infer time zone, change correction earlier than its record, merge open and closed endpoints, or conflate event-time fields with a model’s valid-time interval. |
| Wall-clock targeting | An independently qualified mapping from named time scale/precision to committed points, versioned conversion rules and explicit selection rule, proof of eligible coverage and precision. | Pick “nearest,” trust a clock jump, interpret an ambiguous local timestamp automatically, or assume H1 contains a trustworthy wall-clock index. |

## Candidate bitemporal read/correction semantics

A later bitemporal profile chooses **both** `recorded_through` and `valid_at` explicitly or via a documented typed parameter default. At a verified recorded frontier choose versions admitted by that frontier and not superseded within it. Test the valid-time predicate only on those versions; interval endpoints are half-open `[start,end)`. A correction appends a recorded version/supersession and may split a valid interval; do not retroactively erase what an earlier recorded frontier could see. Superseding versions and interval invariants update in one authorized transaction; derived indexes cannot create new visibility. If versions overlap and the model allows overlap, the result can contain all matching facts in a declared stable order; if the model forbids overlap and required data contradicts that rule, fail rather than arbitrarily pick a version. Temporal joins require coherent read scope, explicit axis alignment and interval intersection rules. Query privacy, recorded evidence, retained versions and erasure remain governed independently: no reconstruction of lawfully erased/unavailable history through alternate cutoff syntax.

Illustrative future interface only: `FROM prices AS RECORDED THROUGH COMMIT 18 VALID AT DATE "2026-08-01" SELECT item, value`. This is not executable SDL-T1. The future syntax is not the schema. Exact instants with ambiguous local offset, unbound timezone versions, non-monotonic mappings or unavailable history require explicit refusal unless a qualified selection policy resolves the ambiguity. Calendar source, units, leap-day/offset rules and published uncertainty need pinned semantics before enabling TIMESTAMP syntax.

See [temporal contexts](31-temporal-and-measurement-contexts.md), [temporal relationships](38-temporal-relationships-and-recursion.md) and [typed temporal context](../../crates/samueldb-types/src/temporal_context.contract.md). No protected, cross-store or time-target completeness claim in this revision.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | L15: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L17: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: Later SDL temporal evolution: valid time, recorded time and clock claims | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L15: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L15: literal candidate | Review context |
| Errors | L17: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | L15: literal candidate | Review context |
| Testing | L15: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L15: literal candidate | Review context |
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
