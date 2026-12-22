---
document_id: "SDB-DOC-4FDB2729EAA178851851"
title: "Replay under historical schema and one atomic group outcome"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/390-r058-offline-settlement-contract"
contract_level: 3
design_path: "docs/implementation/390-r058-offline-settlement-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F14","F27","F34","F35","F56"]
prior_document_sha256: "d300f0dbad6e130f85df6809b285cb5df8bb1fb690fef26c36d46cd13182023e"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "82a2a8a9e36f2be55bab66e9909d2b8402ab98e5bc6543e04d8ac2d5d539f6cf"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Replay under historical schema and one atomic group outcome

**Revision 079:** [Typed independent checkpoints](../../crates/samueldb-sync/src/checkpoint.contract.md) and [projection-specific delivery identities](../../crates/samueldb-cdc/src/change_record.contract.md) protect resume and settlement without widening STREAM2.

**Revision 066:** [Cutover fences and prior outcomes](408-r066-offline-schema-cutover.md) govern receipt access after codec retirement and fresh effect admission.

**Revision 058 candidate · F14/F27/F34/F35/F56.** Refines [provisional groups](200-offline-provisional-batches.md), [bounded reconnect](201-offline-bounded-reconnect.md), [conflict reviews](226-p082-offline-conflict-resolution.md) and [offline inbox](323-r048-offline-change-contract.md).

## Translate authority-approved shape, not historical identity

Authenticate envelope and decode exact original declared schema before deriving target intent. Hold the original operation identity and historical canonical digest stable. First compatibility permits only authority-published rename/metadata proof whose referenced stable IDs, exact types/comparators, keys/defaults/constraints, policy and base/effect meaning are unchanged. Bind new effect digest separately to original envelope, both descriptor generations and approved transform. If any dependency is unknown or changed, return SchemaReviewRequired without side effects or implicit resubmission; reviewed replacement uses a linked new identity. Fixture balance→amount with unchanged FieldID and shape replays once after lost reply. Changed scale or comparison returns review-required instead of interpreting old bytes as new.

## Settle the group, not a subset

Freeze ordered membership and member digests at original seal. Authority commits all accepted effects plus one group terminal receipt, or no effects plus a definitive whole-group conflict/refusal. Member diagnostic references do not grant independent acceptance or retries. Device verifies the complete scoped atomic receipt and applies provisional overlay removal, exact dedupe and delivery prefix advance in one local transaction. Partial/lost/unsigned response leaves the original group provisional. Review may produce a fresh linked group only; it never commits a subset under the old ID. Fixture debit and credit, stale credit plus truncated debit-only response: neither applies or clears provisional state. After an approved corrected group commits and response is lost, resolve that whole group without replay.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L9: Translate authority-approved shape, not historical identity | Review section |
| Does not own | L9: Translate authority-approved shape, not historical identity | Review section |
| Requirements | L11: literal candidate | Review context |
| Invariants | L15: literal candidate | Review context |
| Dependencies | L11: literal candidate | Review context |
| Data model | L1: Replay under historical schema and one atomic group outcome | Review section |
| Interfaces | L15: literal candidate | Review context |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L11: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L15: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L11: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | L15: literal candidate | Review context |
| Testing | L11: literal candidate | Review context |
| Acceptance criteria | L15: literal candidate | Review context |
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
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
