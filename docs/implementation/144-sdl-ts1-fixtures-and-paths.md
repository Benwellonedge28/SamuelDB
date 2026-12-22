---
document_id: "SDB-DOC-55395D47F3B8631A1A23"
title: "SDL-TS1 reference buckets, refusal cases and planned files"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/144-sdl-ts1-fixtures-and-paths"
contract_level: 3
design_path: "docs/implementation/144-sdl-ts1-fixtures-and-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "7bfccfb715d3f1d33ef3eb8dc7b97d659e95be3a81542cd45c41ac7062494b16"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dbb9082694cbe0a5e08f9d5ad4f2bf680e3982d638ee1638c2fdf8550572acff"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-TS1 reference buckets, refusal cases and planned files

**Design only.** Synthetic signed tick axis, origin 0, width 10, range [-12,34). All samples use one declared time-axis version. Stable sample identifiers 1–8 in the typed key comparator. Seed the readings as exact Decimal (nullable).

| Sample ID | Event tick | Reading |
|---:|---:|---:|
| 1 | -11 | 0.1 |
| 2 | -10 | 2.0 |
| 3 | -1 | -2.00 |
| 4 | 0 | 0.2 |
| 5 | 4 | 0.1 |
| 6 | 10 | Null |
| 7 | 20 | 12.3 |
| 8 | 34 | 99 |

Query example: `FROM SERIES sensor TIME observed RANGE [$s,$e) BUCKET EVERY $w ORIGIN $o SELECT COUNT_ROWS, COUNT_VALUES(reading), SUM(reading), MIN(reading), MAX(reading) INCLUDE EMPTY` with authorized fields. Sample 8 is outside requested range. COUNT outputs are Integer; arithmetic/extremes below are exact Decimal, or typed Null.

| Nominal bucket | Effective [start,end) | COUNT_ROWS | COUNT_VALUES | SUM | MIN | MAX |
|---|---|---:|---:|---:|---:|---:|
| [-20,-10) | [-12,-10) | 1 | 1 | 0.1 | 0.1 | 0.1 |
| [-10,0) | [-10,0) | 2 | 2 | 0 | -2 | 2 |
| [0,10) | [0,10) | 2 | 2 | 0.3 | 0.1 | 0.2 |
| [10,20) | [10,20) | 1 | 0 | NULL | NULL | NULL |
| [20,30) | [20,30) | 1 | 1 | 12.3 | 12.3 | 12.3 |
| [30,40) | [30,34) | 0 | 0 | NULL | NULL | NULL |

## Refusal and boundary cases

| Case | Setup | Expected evidence |
|---|---|---|
| TS01 | -11, -10, -1, 0 and exact boundary at 10 | Mathematical floor places -11 in -20, not -10. Endpoints follow half-open rule. |
| TS02 | omit INCLUDE EMPTY on full verified fixture | Last bucket omitted; null-only bucket at 10 remains as a matched-row bucket. |
| TS03 | use range [0,0) or reverse [2,1) | Empty authorized result without scan for first; invalid range for second. |
| TS04 | width 0, negative, wrong duration axis or untyped scalar | Typed refusal before scan. |
| TS05 | origin shifts to 3 with width 10 | Bucket at x=-10 starts -17; same data may legitimately belong to different explicitly named buckets. |
| TS06 | two distinct sample IDs at same tick | Count and reduce both; duplicate required ID fails instead of hidden dedup. |
| TS07 | coverage gap intersects nominal empty bucket | No verified success or synthetic zero; incomplete scope remains incomplete. |
| TS08 | very large index or many empty buckets exceed work budget | Refuse before unsupported expansion; no cut to a smaller translated range. |
| TS09 | Attempt SUM over one mixed numeric descriptor or a hidden field | Typed/scope refusal; no implicit float and no count leak. |
| TS10 | Revocation after buffer materialization | No ordinary result; authorized prior responses unaffected. |
| TS11 | Try local time zone calendar month, CDC watermark or arbitrary multi-series aggregation | Explicit unsupported feature, no conversion into fixed-window snapshot by default. |

| Source path | Owner | Work |
|---|---|---|
| `crates/languages/samueldb-language-api/src/surface/time_series.rs` | language-api | [Sibling contract](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md). Carry unbound source, typed range/width/origin parameter references, aggregate descriptors and coverage request without data access or timezone inference. |
| `crates/languages/samueldb-sdl/src/parser/time_series.rs` | sdl | [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md). Parse bounded SDL-TS1 grammar to EOF, preserving explicit axes, half-open range, reducer and empty-bucket flags. |
| `crates/samueldb-query/src/execution/time_buckets.rs` | query | [Sibling contract](../../crates/samueldb-query/src/execution/time_buckets.contract.md). Reduce a verified authorized range by exact signed floor buckets with clipped bounds and typed reducers. Do not mint completeness from an unknown coverage region. |

Run independent exact arithmetic and typed reference scans in existing [SDL conformance](../../tests/integration/sdl_conformance.contract.md), [model interoperability](../../tests/integration/model_interoperability.contract.md) and [numeric roundtrip](../../tests/integration/numeric_roundtrip.contract.md). No runtime, qualified clocks, devices or data providers proved here.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L27: Refusal and boundary cases | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L16: literal candidate | Review context |
| Errors | L1: SDL-TS1 reference buckets, refusal cases and planned files | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Failure/recovery | L28–52, Refusal and boundary cases; L30: &#124; Case &#124; Setup &#124; Expected evidence &#124; | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
