---
document_id: "SDB-DOC-389816989B0810C35F7B"
title: "SDL-TS1: exact time-series buckets"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/141-sdl-ts1-time-series-profile"
contract_level: 3
design_path: "docs/implementation/141-sdl-ts1-time-series-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F40","F83"]
prior_document_sha256: "53b1e93da21b2768daf9db0d90a2196cb8d8f4cf5fd3939aee905d31fc351a76"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ecf08f3084718e769fed6cd9ec981cde6ca8049407b5827bf4cc2e1b25e0ef89"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-TS1: exact time-series buckets

**Revision 031 candidate · F40/F83 · design only.** SDL-TS1 summarizes an admitted local snapshot on one named event-time axis. It is not a subscription, bitemporal history view, civil calendar engine, current-clock query or forecasting system. The default typed relational profiles and other SDL profiles are unchanged. Require a separately qualified provider exposing authoritative typed time-series values and coverage.

```text
time_read = FROM SERIES ident TIME ident RANGE "[" param "," param ")"
            BUCKET EVERY param ORIGIN param [WHERE bool_expr]
            SELECT aggregate {"," aggregate} [INCLUDE EMPTY] [";"] EOF
aggregate = COUNT_ROWS | COUNT_VALUES "(" ident ")" | SUM "(" ident ")"
          | MIN "(" ident ")" | MAX "(" ident ")"
```

Terms reuse SDL-0 quoting/typed parameters and three-valued filtering. Extra keywords are edition specific. One declared event-time field, one qualified series, a finite half-open range, one strictly positive typed duration width, and an explicit origin are required. Range start/end and origin are named parameters of the same approved time-axis version; width is a compatible exact duration in integral axis ticks. No implicit unit conversion, timestamps parsed from text, timezone assumption, origin default, DST rounding, infinity or arbitrary host clock. An axis is a named logical tick coordinate, not automatically UTC, a commit position, or arrival time. UTC/civil/calendar conversions require the later qualified [temporal context](31-temporal-and-measurement-contexts.md) work. No GROUP BY multiple series, JOIN, ORDER BY alternatives, AVG, time-weighted interpolation, forecast, carry-forward or subscription action in this profile.

Example: `FROM SERIES sensor TIME observed RANGE [$start,$end) BUCKET EVERY $width ORIGIN $origin SELECT COUNT_ROWS, SUM(reading) INCLUDE EMPTY`. A host supplies exact typed parameters and one authorized snapshot. The grammar cannot open a time source, alter units or cross tenants. Explicitly reject duplicate aggregate+field projections. Effective output retains defined count/value types, selected context and deterministic ascending bucket bounds.

## Access and result scope

Bind series identity, axis version, sample ordering comparator, issued snapshot/epoch and aggregate/filter field rights before reading. COUNT_ROWS requires authorized population visibility; other aggregates also require access to contributing fields. If policy cannot provide a complete authorized scope, fail without partial counts or leakage of excluded rows. Check denial/expiry before exposing identifiers, cap resources and revalidate current authority at result publication. Preserve exact typed numerical semantics; no host double default.

[PostgreSQL date_bin](https://www.postgresql.org/docs/18/functions-datetime.html) provides precedent for explicit stride and origin; SDL-TS1 defines its own typed axis, clipping, coverage and acceptance. See [exact bucket arithmetic](142-sdl-ts1-buckets-and-exact-aggregates.md) and [coverage/fault handling](143-sdl-ts1-coverage-and-release.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: Access and result scope | Review section |
| Ownership | L19: literal candidate | Review context |
| Does not own | L15: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L13: literal candidate | Review context |
| Interfaces | L15: literal candidate | Review context |
| Behaviour | L15: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L15: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L15: literal candidate | Review context |
| Errors | L15: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L21: literal candidate | Review context |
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
