---
document_id: "SDB-DOC-6BD0A4109FC27A717E56"
title: "Revision 040: cross-lane decisions and evidence"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/203-cross-lane-decisions-and-evidence"
contract_level: 3
design_path: "docs/implementation/203-cross-lane-decisions-and-evidence.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "a950dda773c31d278c295b234c21803c96eb8fe40f0416b9dc66024bf45fa0d0"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5b9a4bb34883552f39291410e1495976633bb0f40e7c278f44f0561ddaf0f899"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Revision 040: cross-lane decisions and evidence

This tranche specifies six narrow candidate profiles/two-document workstreams. It does not close all detail for any broad feature or qualify an implementation. See the [100-task queue](202-parallel-design-backlog.md) for follow-on work and the [feature/master audit](163-design-completion-matrix.md) for independent completeness tracking.

| Lane | Designs | Existing authority retained | Release blockers |
|---|---|---|---|
| Exact interval/units | [Intervals](190-exact-rational-intervals.md), [Units](191-exact-measurement-unit-profiles.md) | Numeric, canonical encoding, typed schema and catalog | Byte registry allocation, checked byte oracle, corpus and target qualification |
| Distributed outcome | [Decision](192-distributed-durable-decision-fencing.md), [Recovery](193-distributed-participant-outcome-recovery.md) | Transaction, qualified consensus log, per-participant storage | Proven membership and barriers, isolation/visibility frontier, crash and partition qualification |
| Conditional KV and ranges | [CAS](194-typed-kv-compare-and-swap.md), [Ranges](195-kv-exact-snapshot-iteration.md) | Model, query and one transaction authority | Existing comparator/absence proof, durable outcome and snapshot/continuation qualification |
| Client outcomes | [SDK](196-sdk-opaque-operation-and-reconnect.md), [CLI/REST](197-scope-preserving-cli-rest.md) | Security authorization, transaction proof, W1 transport separation | Required provider and transport, exact cross-adapter vectors |
| Adaptive plans | [Feedback](198-adaptive-plan-feedback-and-shadow.md), [Rollback](199-adaptive-promotion-and-rollback.md) | Optimizer selects equivalent physical plan only | Tenant isolation, comparer and measurement evidence, qualified publication guard |
| Offline synchronization | [Batches](200-offline-provisional-batches.md), [Reconnect](201-offline-bounded-reconnect.md) | Local durability and separately authoritative destination transaction | Durable origin chain, enrollment/rotation and reconciliation/crash qualification |

The shared invariant is not to reinterpret purpose across authorities: a staged operation is not committed, a local offline commit is not accepted elsewhere, a prepared participant cannot decide, a reply is not durability, and an adaptive choice cannot change any of these. Never choose an unsupported lower-security/precision profile as a hidden fallback. Exact result representation, snapshot and error semantics travel separately from transport. Open a fresh scope or explicitly refuse on stale evidence at any boundary. A qualified integration test must independently observe all applicable authorities before reporting a system-wide guarantee.

## Existing authority seams and proposed test sources

| Designs | Existing contracts | Proposed Rust test and companion |
|---|---|---|
| [Design 190](190-exact-rational-intervals.md), [Design 191](191-exact-measurement-unit-profiles.md) | [Primary seam](../../crates/samueldb-numeric/src/interval.contract.md), [Companion owner seam](../../crates/samueldb-numeric/src/units.contract.md) | `tests/integration/exact_intervals_and_units.rs` · [Contract](../../tests/integration/exact_intervals_and_units.contract.md) |
| [Design 192](192-distributed-durable-decision-fencing.md), [Design 193](193-distributed-participant-outcome-recovery.md) | [Primary seam](../../crates/samueldb-distributed/src/coordinator.contract.md), [Companion owner seam](../../crates/samueldb-distributed/src/recovery.contract.md) | `tests/fault/distributed_prepared_recovery.rs` · [Contract](../../tests/fault/distributed_prepared_recovery.contract.md) |
| [Design 194](194-typed-kv-compare-and-swap.md), [Design 195](195-kv-exact-snapshot-iteration.md) | [Primary seam](../../crates/samueldb-model/src/key_value/entry.contract.md), [Companion owner seam](../../crates/samueldb-model/src/key_value/namespace.contract.md) | `tests/integration/kv_cas_and_pinned_range.rs` · [Contract](../../tests/integration/kv_cas_and_pinned_range.contract.md) |
| [Design 196](196-sdk-opaque-operation-and-reconnect.md), [Design 197](197-scope-preserving-cli-rest.md) | [Primary seam](../../crates/samueldb-client/src/transaction.contract.md), [Companion owner seam](../../crates/samueldb-cli/src/output.contract.md) | `tests/compatibility/opaque_outcome_adapters.rs` · [Contract](../../tests/compatibility/opaque_outcome_adapters.contract.md) |
| [Design 198](198-adaptive-plan-feedback-and-shadow.md), [Design 199](199-adaptive-promotion-and-rollback.md) | [Primary seam](../../crates/samueldb-adaptive/src/observation.contract.md), [Companion owner seam](../../crates/samueldb-adaptive/src/rollback.contract.md) | `tests/integration/adaptive_shadow_and_rollback.rs` · [Contract](../../tests/integration/adaptive_shadow_and_rollback.contract.md) |
| [Design 200](200-offline-provisional-batches.md), [Design 201](201-offline-bounded-reconnect.md) | [Primary seam](../../crates/samueldb-sync/src/offline.contract.md), [Companion owner seam](../../crates/samueldb-sync/src/reconciliation.contract.md) | `tests/fault/offline_reconnect_disposition.rs` · [Contract](../../tests/fault/offline_reconnect_disposition.contract.md) |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L14: literal candidate | Review context |
| Ownership | L16: Existing authority seams and proposed test sources | Review section |
| Does not own | L16: Existing authority seams and proposed test sources | Review section |
| Requirements | L14: literal candidate | Review context |
| Invariants | L14: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L14: literal candidate | Review context |
| Errors | L14: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L14: literal candidate | Review context |
| Observability | L1: Revision 040: cross-lane decisions and evidence | Review section |
| Testing | L1: Revision 040: cross-lane decisions and evidence | Review section |
| Acceptance criteria | L1: Revision 040: cross-lane decisions and evidence | Review section |
| Traceability | L16: Existing authority seams and proposed test sources | Review section |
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
