---
document_id: "SDB-DOC-B24D66E953BED1413F45"
title: "M17: Workload evidence for advisory controllers"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M17-workload-telemetry"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M17-workload-telemetry.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F74"]
prior_document_sha256: "7bd52d4aef9ec0d5dfbff5cd6f579d7fbb6198985a09e6beed53591e8428d1f9"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9e1dfc3574b92022c52712229df470a746d7407092e712c719844a32ad715523"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# M17: Workload evidence for advisory controllers

**Revision 059:** [Scoped design refinement](../399-r059-advisory-index-contract.md); applies only to the named candidate profiles.

**Revision 048:** [Scoped design refinement](../326-r048-adaptive-contract.md); this takes precedence for its named first profiles only.

**Proposed supplement; G6 controller qualification, no enabling by presence.** Retain [F74](../features/F74.md) guardrails. Use existing adaptive/observability contracts and Safe Rust.

## Inputs and states
A workload window carries admitted tenant/profile, policy and catalog epochs, collection interval ID, algorithm/measurement version, sampled operation classes, confidence, coverage and resource grants. Keep aggregations scope-separated. Start Collecting, validate as Qualified or Insufficient, then consume for advisory analysis; stale windows cannot justify activation.

## Flow
Count normalized admitted query/operation classes, reads and writes, predicate/selectivity summaries, scanned and returned work and measured vs estimated costs. Summarize access locality as bounded reuse-distance or ranked hot ranges using policy-safe bucket identities, not raw keys; disable unavailable signals without inventing zero. Attribute storage/memory/queue usage, index hits versus eligible usage, lock wait classes and wait durations using sampled aggregate counters. Compare like scope/profile and uncertainty before proposing regressions. Explanations indicate sampled versus counted facts and missing coverage. Persist any proposed recommendation through existing dry run, authorization, canary and revert states; a forecast never changes capacity, durability or semantics automatically.

## Failures and acceptance
Return InsufficientEvidence on cold start, unavailable signal, mixed epochs or unstable variance; exclude sensitive keys and unauthorized rows. Feed repeated scoped reads and distant reads and observe distinguishable locality summaries without exporting keys. Inject lock contention, ensure query latency alone is not called lock wait, and verify missing system samples remain explicit; inject changed tenant/policy epoch and verify old features cannot activate.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L10: literal candidate | Review context |
| Scope | L10: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L10: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L7: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L10: literal candidate | Review context |
| Algorithms | L10: literal candidate | Review context |
| State management | L9: Inputs and states | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Performance | L16: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L10: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Privacy | L16: literal candidate | Review context |
| Errors | L15: Failures and acceptance | Review section |
| Reliability | L15: Failures and acceptance | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L10: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L10: literal candidate | Review context |
| Observability | L1: M17: Workload evidence for advisory controllers | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L7: literal candidate | Review context |
| Testing | L1: M17: Workload evidence for advisory controllers | Review section |
| Implementation plan | L10: literal candidate | Review context |
| Acceptance criteria | L1: M17: Workload evidence for advisory controllers | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L15: Failures and acceptance | Review section |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L7: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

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
| Failure/recovery | L16–19, Failures and acceptance; L17: Return InsufficientEvidence on cold start, unavailable signal, mixed epochs or unstable variance; exclude sensitive keys and unauthorized rows. Feed repeated scoped reads and distant reads and observe distinguishable locality summaries without exporting keys. Inject lock contention, ensure query latency alone is not called lock wait, and verify missing system samples remain explicit; inject changed tenant/policy epoch and verify old features cannot activate. | Review applicability and completeness |
| Acceptance evidence | L16–19, Failures and acceptance; L17: Return InsufficientEvidence on cold start, unavailable signal, mixed epochs or unstable variance; exclude sensitive keys and unauthorized rows. Feed repeated scoped reads and distant reads and observe distinguishable locality summaries without exporting keys. Inject lock contention, ensure query latency alone is not called lock wait, and verify missing system samples remain explicit; inject changed tenant/policy epoch and verify old features cannot activate. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
