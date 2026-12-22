---
document_id: "SDB-DOC-63B6745207F328E48DF8"
title: "Workload comparisons and numerical scale fixtures"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M46-workload-comparison-design"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M46-workload-comparison-design.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "1dcb7ee32da7230280df538f01a4afdb619bf325de70fce72f7ac39404311dc5"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "45860e41f495ba62a231fa7da384b99b4d013f5ebd54dfe2f292575e73d330f5"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Workload comparisons and numerical scale fixtures

**Revision 047:** [Scoped design refinement](../320-r047-comparable-benchmark-contract.md); this takes precedence for its named first profiles only.

**Master clauses:** M39-073 and M46-001 through M46-008. **Status:** planned evidence only. This design specifies fair comparison and scale coverage; it reports no benchmark, implementation, runtime qualification, or change to native Safe Rust dependencies.

## Comparison matrix

| External reference (independent process only) | Comparable case | Required boundaries |
|---|---|---|
| PostgreSQL | Typed relational reads, range scans, scoped writes and coupled constraints | Match isolation, commit acknowledgment policy, selected numeric domains, row visibility, and index coverage. |
| SQLite | Embedded exact fixture, read/write, reopen | Record process boundary, transaction/isolation mode, journaling, filesystem/device and acknowledged frontier; compare protected modes only when equivalent. |
| DuckDB | Analytical filter/group/sort and exact reference outputs | Match schema/precision, compression, storage placement, output cardinality and spill grant. |
| RocksDB | Key-value lookup/range, scoped batch and acknowledged recovery | Match comparator, durability/barrier, key/value widths and lifecycle. Compare an admitted subset, not system-wide semantics. |
| Neo4j | Scoped graph traversal over typed vertices/edges | Match graph snapshot, edge direction/multiplicity, authorization/filter policy and depth/termination bounds before comparing. |

External products are independent benchmark subjects, not linked, wrapped or embedded as SamuelDB components. Do not pick a weaker system mode simply because it runs faster. Disclose unmatched modes and classify them NotComparable. Benchmarks do not authorize invoking an external service or prove the semantics of the comparator product.

## Reproducible run envelope

Record implementation revision; platform/device/resource grants; toolchain; dataset generator seed, distributions and checksum; typed features/precision; read and commit consistency; durability fences; memory, cache state, concurrent reader/writer count and I/O path; manual overrides; warmup, measured samples, repetitions and error denominators. Separate cold and warmed runs. Verify result digest, accepted outcomes and exact types against independent oracle before including counters. Report latency distribution, throughput, budget/exhaustion/refusal and recovery visibility, with excluded or incomparable cells explicit. Keep runtime safety integrity, power-loss proofs and benchmark performance evidence independently gated.

## Scale fixtures

Admit patterned signed magnitudes of 10,000 and 100,000 digits where the explicit test budget permits. Exercise parse/format, canonical round-trip, sign and normalization, portable digest and checked-operation subset; test both admitted and deliberately budget-denied variants. These are fixture sizes, not maxima or guaranteed throughput; when refused record which explicit work/allocation grant failed and verify no partial visible result. Use a validated mathematical oracle or separately qualified differential checker for expected precision; never add a native/FFI implementation dependency for test convenience.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L25: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L17: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: literal candidate | Review context |
| Invariants | L25: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L5: literal candidate | Review context |
| Data model | L21: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L21: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L21: literal candidate | Review context |
| Scalability | L21: literal candidate | Review context |
| Performance | L5: literal candidate | Review context |
| Determinism | L19: Reproducible run envelope | Review section |
| Resource safety | L21: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L21: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L21: literal candidate | Review context |
| Persistence | L21: literal candidate | Review context |
| Serialization | L25: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L5: literal candidate | Review context |
| Interoperability | L17: literal candidate | Review context |
| Compliance | L5: literal candidate | Review context |
| Testing | L1: Workload comparisons and numerical scale fixtures | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L25: literal candidate | Review context |
| Traceability | L5: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | L21: literal candidate | Review context |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L24–28, Scale fixtures; L26: Admit patterned signed magnitudes of 10,000 and 100,000 digits where the explicit test budget permits. Exercise parse/format, canonical round-trip, sign and normalization, portable digest and checked-operation subset; test both admitted and deliberately budget-denied variants. These are fixture sizes, not maxima or guaranteed throughput; when refused record which explicit work/allocation grant failed and verify no partial visible result. Use a validated mathematical oracle or separately qualifie […] | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
