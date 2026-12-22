---
document_id: "SDB-DOC-117B8211A4134D722138"
title: "Foundations and authority"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/01-foundations"
contract_level: 1
design_path: "docs/design/01-foundations.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "35bae27da2050ac7ded548f039f0d2a40bd0fc96e22a356534cb3d9f004acb3e"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4d4b6b53c9dfb52b4928fc94f3435122f83f02430b9aa7b43bcf22ef408c65c5"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Foundations and authority
**Status: proposed.** SamuelDB is an independent, native Rust database with a universal long-term data model and arbitrary-precision numeric semantics. Embedded and distributed deployments compose the same authorities. Vimbai is a consumer, never a dependency.

## Boundary and API contract
Only numeric owns exact arithmetic; only types defines equality and comparability; only encoding defines canonical bytes. Catalog owns object identity and schema history; transaction owns commit outcomes. Storage provides durable primitives but does not decide visibility. Security owns authorization, and all access paths consume it. The composition root chooses registered providers; core must not discover untrusted plugins or depend on a storage implementation. A provider returns an explicit capability/version report; unsupported modes fail closed rather than switching to weaker guarantees.

Open takes a typed deployment profile, policy limits, provider set and expected format/capabilities. Return stable database identity and ephemeral writer incarnation. Clones/restores must create a separate incarnation before writes. Namespace, tenant, object, transaction, snapshot, commit position, idempotency key and checkpoint are distinct types. Use checked counters, explicit exhaustion and rollover protocols. No arbitrary business ceilings; finite machine resources and wire envelopes are real and enforced.

## Resources, observability and errors
Budget the tenant, operation and subtask, including decoding, decompression, exact arithmetic, query search, memory, I/O, spill, network and snapshots. Reserve before allocation; prevent a child and parent overcommitting the same pool. Release reservations on cancellation/abort and account for background maintenance. Typed errors distinguish invalid, unsupported, denied, conflict, exhausted, corruption, unavailable and outcome unknown. Redact tenant existence and secrets. Return retry advice only if replay safety is known. Start serving after validation and recovery; drain/cancel before shutdown; a forced exit always re-enters recovery.

## Evidence
Run equivalent lifecycle suites over volatile and native providers; use simulated time, dropped transport, exhausted quotas and cancellation at boundaries. Reject hidden capability downgrades; instrument remaining reservations and verify zero leakage. Compile-time dependency audits forbid product names and dependencies from foundations into consumers.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Scope | L4: Boundary and API contract | Review section |
| Ownership | L1: Foundations and authority | Review section |
| Does not own | L1: Foundations and authority | Review section |
| Requirements | L5: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L5: literal candidate | Review context |
| Architecture | L5: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L13: literal candidate | Review context |
| Data model | L5: literal candidate | Review context |
| Interfaces | L4: Boundary and API contract | Review section |
| Behaviour | L5: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L13: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L5: literal candidate | Review context |
| Resource safety | L9: Resources, observability and errors | Review section |
| Security | L5: literal candidate | Review context |
| Privacy | L10: literal candidate | Review context |
| Errors | L9: Resources, observability and errors | Review section |
| Reliability | L10: literal candidate | Review context |
| Recovery | L10: literal candidate | Review context |
| Persistence | L5: literal candidate | Review context |
| Serialization | L5: literal candidate | Review context |
| Compatibility | L5: literal candidate | Review context |
| Extensibility | L5: literal candidate | Review context |
| Configuration | L7: literal candidate | Review context |
| Observability | L9: Resources, observability and errors | Review section |
| Interoperability | L7: literal candidate | Review context |
| Compliance | L7: literal candidate | Review context |
| Testing | L12: Evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Evidence | Review section |
| Traceability | L9: Resources, observability and errors | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L5: literal candidate | Review context |
| References | L9: Resources, observability and errors | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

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
