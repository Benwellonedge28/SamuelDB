---
document_id: "SDB-DOC-9AE0305DEC1BF0989C91"
title: "SDL-V1 exact fixtures, refusals and planned paths"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/135-sdl-v1-fixtures-and-paths"
contract_level: 3
design_path: "docs/implementation/135-sdl-v1-fixtures-and-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "c0792cb7bcbbcac5233df929b4477bf47e8b0a3c7b3fc086a882e1acf8d62303"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c13eae763d1609b62ccded8e0064e8e67954f1eb032fbb510b4e2ba9a6f990e4"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-V1 exact fixtures, refusals and planned paths

**Design only.** These expected outputs were checked against a mathematical reference, not a SamuelDB runtime. Seed one authorised synthetic Decimal vector relation (two typed ordered dimensions, same SpaceID/version), unique Integer key and Boolean enabled flag. Seed separately typed views for the Rational and wide Integer cases. Query targets are separately typed and scope-qualified.

| Key | Decimal vector | Enabled | Visible |
|---:|---|---|---|
| -1 | (3,4) | true | yes |
| 2 | (0,0) | true | yes |
| 9 | (-3,4) | true | yes |
| 12 | (0.10,0.20) | true | yes |
| 20 | (0,1) | false | yes |
| 22 | (0.001,0) | true | no |

The hidden candidate row must not appear and the profile does not report that it was a nearer match. The included null-less enabled filter is a positive fixture; wrong shape/types, unqualified policy and inaccessible vectors are tested separately. Exact output uses (ID, squared distance), with Decimal or Rational tags retained in actual typed output.

| Case | Inputs | Expected ordered output |
|---|---|---|
| V01 | Decimal q=(0,0), enabled, TOP 3 | `[(2, 0), (12, 0.05), (-1, 25)]` |
| V02 | Decimal q=(0,0), enabled, TOP 4 | `[(2, 0), (12, 0.05), (-1, 25), (9, 25)]` |
| V03 | Decimal q=(0,0), without enabled filter, TOP 3 | `[(2, 0), (12, 0.05), (20, 1)]` |
| V04 | Decimal q=(0.1,0.2), enabled, TOP 1 | `[(12, 0)]` |
| V05 | Decimal q=(0,0), enabled, TOP 0 | `[]` |
| V06 | Decimal q=(0,0), enabled, TOP 8 | `[(2, 0), (12, 0.05), (-1, 25), (9, 25)]` |
| V07 | Rational q=(1/3,1/3), TOP 2 | `[(6, 1/9), (8, 1/9)]` |
| V08 | Integer q=(9007199254740992,0), TOP 2 | `[(7, 0), (5, 1)]` |

## Required rejection and state cases

| Case | Scenario | Assertion |
|---|---|---|
| VN01 | Vector length 3 for dimension 2 | Reject before scoring. No projection to a matching prefix. |
| VN02 | Same length but wrong embedding-space version or component type | Explicit incompatible descriptor; never coerce or infer equal space. |
| VN03 | Broken required vector field in authoritative snapshot | No ordinary exact success or silent omission. |
| VN04 | Unauthorized use of score, vector, filter or stable tie key | Nondisclosing denial including under TOP 0. |
| VN05 | An omitted candidate could tie kth score | Cannot claim a proof when lower bound equals the kth score and stable key could displace it. With materialized exact candidates resolve by key. |
| VN06 | Same approximate candidates after exact rerank, but eligible row was omitted | Not ExactComplete. Disable the candidate plan or use complete exact scan. |
| VN07 | Budget expires after finding k provisional rows | Return typed refusal, no partial exact data. |
| VN08 | Writer changes vector between query bind and fetch | Same pinned snapshot is used for every scoring/projection read. No falling back to latest. |
| VN09 | Revocation before result publication or implicit mode change due to deadline | No ordinary delivery; never auto-select approximate mode. |
| VN10 | Metric name, shape or normalization profile unsupported | Refuse without contacting model services or interpreting its input as host floats. |

## Proposed source and companion paths

| Source path | Owner | Work |
|---|---|---|
| `crates/languages/samueldb-language-api/src/surface/vector_search.rs` | language-api | [Sibling contract](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md). Carry explicit exact metric, typed target parameter, filter, requested k and projection without binding provider or profile authority. |
| `crates/languages/samueldb-sdl/src/parser/vector_search.rs` | sdl | [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md). Parse the complete opted-in SDL-V1 search form and verify EOF under bounded syntax grants. No vector evaluation or model invocation. |
| `crates/samueldb-query/src/execution/exact_nearest.rs` | query | [Sibling contract](../../crates/samueldb-query/src/execution/exact_nearest.contract.md). Rank typed authorized candidates by exact squared distance and stable key under one coherent pinned snapshot. Publish only complete result. |

Use existing [exact numeric round trip](../../tests/integration/numeric_roundtrip.contract.md), [SDL conformance](../../tests/integration/sdl_conformance.contract.md), [authorization](../../tests/security/authorization.contract.md) and scoped [retrieval](../../crates/samueldb-query/src/retrieval.contract.md) seams. Re-test every mode separately with typed snapshot fixtures. No new crate, executable, public format or selected ANN dependency.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L14: literal candidate | Review context |
| Requirements | L14: literal candidate | Review context |
| Invariants | L14: literal candidate | Review context |
| Dependencies | L50: literal candidate | Review context |
| Data model | L3: literal candidate | Review context |
| Interfaces | L14: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L50: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L1: SDL-V1 exact fixtures, refusals and planned paths | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L50: literal candidate | Review context |
| Compatibility | L3: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L1: SDL-V1 exact fixtures, refusals and planned paths | Review section |
| Acceptance criteria | L3: literal candidate | Review context |
| Traceability | L42: Proposed source and companion paths | Review section |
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
| Failure/recovery | L2–27, SDL-V1 exact fixtures, refusals and planned paths; L4: **Design only.** These expected outputs were checked against a mathematical reference, not a SamuelDB runtime. Seed one authorised synthetic Decimal vector relation (two typed ordered dimensions, same SpaceID/version), unique Integer key and Boolean enabled flag. Seed separately typed views for the Rational and wide Integer cases. Query targets are separately typed and scope-qualified. | Review applicability and completeness |
| Acceptance evidence | L2–27, SDL-V1 exact fixtures, refusals and planned paths; L4: **Design only.** These expected outputs were checked against a mathematical reference, not a SamuelDB runtime. Seed one authorised synthetic Decimal vector relation (two typed ordered dimensions, same SpaceID/version), unique Integer key and Boolean enabled flag. Seed separately typed views for the Rational and wide Integer cases. Query targets are separately typed and scope-qualified. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
