---
document_id: "SDB-DOC-BBC5B67A7C7F19C93394"
title: "Formal protocol obligations and bounded conformance"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M32-formal-protocol-obligations"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M32-formal-protocol-obligations.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F56"]
prior_document_sha256: "e3ab12b08de6f02afb7d9dfcd29b8f54c6e1202fd80bc4036b78056c392f23a6"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7abf3e04c11d5f007ac14f8bb04fcb9912ee7db6de6149671e6f7d79bda1fd77"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Formal protocol obligations and bounded conformance

**Revision 047:** [Scoped design refinement](../319-r047-formal-evidence-binding.md); this takes precedence for its named first profiles only.

**Design-only reconciliation of umbrella M32.** This specifies what to prove or model before implementing critical transitions; it supplies no executable model, checker output, or production proof. Use existing transaction, replication, storage, migration and testkit contracts. The [formal-methods baseline](../../correctness/FORMAL_METHODS.md), [failure model](../../correctness/FAILURE_MODEL.md), [evidence register](../features/F56.md) and [Safe Rust policy](../52-safe-rust-and-contract-governance.md) govern.

| Model | Minimal state and guarded actions | Safety condition and counterexample |
|---|---|---|
| Transaction, WAL and recovery | Staged record, append order, durability acknowledgment, commit frontier, crash before/after boundary, replay valid chain. | Acknowledge durable only after qualified condition; no partial visibility or invented commit. Counterexamples: response before sync; torn record with inferred success. |
| MVCC, checkpoint and reclamation | Snapshot pins, version order, prepared/committed visibility, checkpoint generation and reclaim bounds. | Reader never sees future/uncommitted data; keep versions and logs needed for visibility/recovery. Counterexamples: retiring pinned segment, stale manifest publish after newer install. |
| Locking and concurrency | Scoped range/mode, lease generation, wait edges and transaction state; guard grant, expiry, victim and resolution. | No incompatible active grants; victim rechecks generation and excludes prepared/durable/unknown. Counterexamples: stale wait edge, lease expiry treated as abort. |
| Replication, consensus and distributed decision | Scope, configuration/epoch, vote/ack sets, failed message ordering, committed/applied frontier; prepare, decide, recover and fence. | Qualified quorum/config and fencing before promotion; all authoritative participants agree on one valid decision. Counterexamples: stale leader accepts write; prepared participant aborts on timeout. |
| Migration and storage formats | Source/target digest and cutover epochs, typed mapping, required/optional format bits, qualified rollback. | Incompatible writer cannot mutate; exact values/receipts survive approved transition; rollback cannot invent retained history. Counterexamples: old writer mutates before negotiation; ignored required flag. |

Freeze scoped invariants and environment assumptions before proposing a transition. Record bounds, model/tool version, scheduling fairness and faults; liveness requires explicit assumptions such as eventual delivery and a recoverable quorum, never arbitrary endless partition. Verify small permutations and minimize counterexample traces; map each transition to implementation owner and observed runtime invariant. Exercise one intentionally violated fixture to establish checker sensitivity. Record seed, modeled and unmodeled cases, tool digest, result and reference to independent practical tests (physical power-loss where required). Bounded passes are not universal proof or runtime qualification. Block scope when critical obligations are unsupported, failed, skipped or evidenced for incompatible implementation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: literal candidate | Review context |
| Scope | L15: literal candidate | Review context |
| Ownership | L15: literal candidate | Review context |
| Does not own | L15: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: literal candidate | Review context |
| Invariants | L15: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L15: literal candidate | Review context |
| Interfaces | L5: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L15: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L15: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L5: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L15: literal candidate | Review context |
| Reliability | L5: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L5: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L15: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L5: literal candidate | Review context |
| Observability | L5: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L5: literal candidate | Review context |
| Testing | L15: literal candidate | Review context |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L5: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L5: literal candidate | Review context |
| Open issues | L15: literal candidate | Review context |
| References | L5: literal candidate | Review context |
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
