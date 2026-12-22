---
document_id: "SDB-DOC-874E118A6828B2AF96C2"
title: "M09: Key expiration, ingestion time and qualified downsampling"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M09-expiration-and-downsampling"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M09-expiration-and-downsampling.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F40","F69"]
prior_document_sha256: "0bfbbfcc8b7675c764e5c9564f82f041b1b4cb66eec297a9128f8e748412299d"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b01a1ebc9983af89f0fcd9ea8326babe58be910c346f75bf5402e3321418f41a"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# M09: Key expiration, ingestion time and qualified downsampling

**Revision 050:** [Scoped design refinement](../338-r050-model-operator-contract.md); this takes precedence for its named first profiles only.

**Revision 047:** [Scoped design refinement](../318-r047-model-canonical-and-exact-semantics.md); this takes precedence for its named first profiles only.

**Status:** proposed G6 data-model additions. Retain shared [key–value contract](../../data-model/KEY_VALUE_MODEL.md), [F40 windows](../features/F40.md), [F69 derived views](../features/F69.md) and governance; expiry does not become a second commit clock.

## Key expiration
A descriptor defines expiry policy/version, evidence clock/context, scoped key and half-open validity. Capture an authorized as-of time witness at the applicable request boundary and bind it to the version/profile; old recorded snapshots are not reinterpreted using current wall clock. A valid record can be visible before judged expired; qualified read at/after expiry reports expired-as-absent under the policy, while explicit historical visibility is governed and retained. Expiry is not immediate physical erasure. Cleanup proposes an ordinary checked tombstone against expected key/version and validated scope, then reclamation respects MVCC, CDC, backup, holds and retention. Concurrent renewal must invalidate stale cleanup. Unknown clock evidence or hold policy rejects automatic cleanup, not unconditional delete.

## Observations and downsampling
Carry source event time, authority-observed ingestion time (with timezone/precision/evidence context) and durable recorded commit coordinate separately; retransmission does not manufacture a second accepted original observation. Define downsample plan by exact time context, half-open anchored buckets, aggregate/profile version, qualified source cut, optional grouping and scoped output, plus declared gap/missing/null distinctions. Snapshot once and derive only authorized values. First profile exact count and exact SUM; average requires explicit exact rational or qualified rounded result with context. Late accepted events can append versioned correction/retraction under policy; old output remains valid at its original cut. Store frontier, provenance, label approximation/coverage and atomically publish qualified result plus state; no in-place rewrite of authoritative raw logs. Missing retention blocks full historical equivalence rather than silently filling buckets.

## Evidence
Exercise boundary at expiry, renewal racing tombstone, legal hold, unknown clock and old recorded snapshot, preserving no false physical-erasure claim. Test event time earlier than ingestion/recorded time, duplicate source delivery, window boundary at exactly 10:05, intentionally empty bucket distinct from unknown coverage, late correction and exact parity to a full scan at the same frontier.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L10: literal candidate | Review context |
| Scope | L10: literal candidate | Review context |
| Ownership | L13: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L10: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L10: literal candidate | Review context |
| Interfaces | L10: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L13: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L10: literal candidate | Review context |
| Security | L10: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L10: literal candidate | Review context |
| Extensibility | L13: literal candidate | Review context |
| Configuration | L10: literal candidate | Review context |
| Observability | L15: Evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L10: literal candidate | Review context |
| Testing | L15: Evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L15: Evidence | Review section |
| Traceability | L10: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
