---
document_id: "SDB-DOC-5E317EB588642BF2C290"
title: "Comparable benchmark evidence contract"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/320-r047-comparable-benchmark-contract"
contract_level: 3
design_path: "docs/implementation/320-r047-comparable-benchmark-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F26","F56","F75"]
prior_document_sha256: "54e2eeaf7d855008aafec3e3410facb6361ad8658e84e55e4ef484ee6018da18"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ba4dd2c8758efb1ee2c23dac8c13bdd9c247676e2325a266303126ca94fc9b7b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Comparable benchmark evidence contract

**Revision 047 candidate · F26/F56/F75.** Controls result comparability, not engine behavior or performance claims. Refines [M46 workload comparisons](master-subdesigns/M46-workload-comparison-design.md) and [release readiness](61-release-readiness-and-open-provider-gates.md).

## Scenario identity and acceptance

A published comparison binds comparison ID, engines and exact versions/builds, declared semantics, configuration digests, hardware/OS/storage profile, dataset and generator identity, seed, concurrency and client access path, workload script and query plan capture, warmup frequency, sample window, and stop condition. Declare durability acknowledgment semantics and transaction isolation by externally tested guarantee, not a name match; also define timeout, retries, data-generation accuracy, and whether preparation/import is included. Pre-register resource limits and the primary metric. Check output digest or domain oracle before counting success. Decide equivalence before collecting results: nonmatching durability/isolation/result semantics receive separate labeled series with no relative ranking.

Keep numerator as successful operations with the specified outcome, and include failures, unknowns and cancellations in their own counts. A latency histogram must expose its measurement clock, scope, min/count, percentile estimator and raw sample/digest reference; never compute a pooled percentile from averaged percentiles. Include all runs as predefined, including startup/cold/warm cases when in the scenario, or label the planned scope as excluded. Interrupted runs are reported as incomplete with reason, not silently resampled. For a setup change, generate a new scenario identity and do not overwrite the earlier corpus.

## Fault and compatibility fixtures

For one exact ledger workload, compare two acknowledged fsync-equivalent profiles with the same dataset, isolation and query result digest. A memory-only mode is a separate comparison even when throughput doubles. Two fixtures each return 200 requests but one contains 20 timeout-unknowns: its successful numerator is 180, not 200. A platform or format upgrade retains prior evidence as history but requires its own measured configuration record.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L13: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L13: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L11: Fault and compatibility fixtures | Review section |
| Observability | L1: Comparable benchmark evidence contract | Review section |
| Testing | L1: Comparable benchmark evidence contract | Review section |
| Acceptance criteria | L1: Comparable benchmark evidence contract | Review section |
| Traceability | L13: literal candidate | Review context |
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
| Acceptance evidence | L6–11, Scenario identity and acceptance; L8: A published comparison binds comparison ID, engines and exact versions/builds, declared semantics, configuration digests, hardware/OS/storage profile, dataset and generator identity, seed, concurrency and client access path, workload script and query plan capture, warmup frequency, sample window, and stop condition. Declare durability acknowledgment semantics and transaction isolation by externally tested guarantee, not a name match; also define timeout, retries, data-generation accuracy, and wh […] | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
