---
document_id: "SDB-DOC-B3AD73E70D1B38BD9493"
title: "M14: Durable abort records and pre-decision rollback"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M14-durable-abort-evidence"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M14-durable-abort-evidence.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-B3AD73E70D1B38BD9493-822A5B4516"]
referenced_requirement_ids: ["F04","F11"]
prior_document_sha256: "ffd30818b53f5efab6c9e4fd0dbffe50ee20a4ef7133c76522fde17044f846c9"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dc103ba0eb95a5a65befad5a1f53d1e3fdf502bff955b39de06b8a25d4790951"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-B3AD73E70D1B38BD9493-822A5B4516"]}}
---

# M14: Durable abort records and pre-decision rollback

**Status:** proposed logical abort-record profile. For the first local candidate byte-registry extension use [Revision 011 terminal outcome and WAL decisions](../56-terminal-outcome-and-wal-decision-format.md); this logical document does not itself assign a format. Local transaction remains sole decision authority. See [F11](../features/F11.md), [F04](../features/F04.md), and [format registry](../20-format-and-wire-registries.md).

## Contract
Definite abort evidence is a scoped outcome record referencing operation identity/retry window, canonical request digest, root transaction identity, writer generation, validated decision class and evidence format, with safe reason and no sensitive input. Its order is within the qualified log or durable outcome store; it never consumes a visible commit position, publishes staged effects, or fabricates a successful commit receipt. A physical abort frame is supported only after explicit feature negotiation, approved registry allocation and compatible recovery readers; existing profiles may persist equivalent standalone authoritative terminal outcome evidence according to the local commit contract. Unknown frame types fail under registry policy; neither a new type number nor ordinary WAL truncation is confirmation of abort.

## Flow
Before durability is possible, cancel or reject validation, discard root staging without publishing, and record definite terminal outcome if the operation identity contract promises durable replayable disposition. Bind it to the same fenced authority and verify persistence barrier before claiming that terminal outcome durable. Recovery verifies integrity, scope, identity and predecessor frontier; recording/flush uncertainty stays Unknown/Resolve until qualified evidence establishes committed or definitely aborted. A Commit decision already durable cannot be undone by an abort record, later timeout, lease expiry or rollback request; conflicting durable decisions quarantine the affected authority. A torn uncommitted suffix does not by itself authorize a definitely-aborted receipt for a particular scoped key. Readers never replay staged effects or outbox from abort evidence. Savepoint/closed child rollback is staged-only and not root abort. Preserve published abort evidence under receipt retention, then retire through documented window expiration fences.

## Acceptance
- Validation failure before marker yields one durable scoped abort result where promised; repeated key+digest resolves the same refusal and no row/index/audit intent appears as committed.
- Terminate during abort recording; recover from qualified proof or report Unknown, never invent a definite result from a missing frame.
- Present abort after known commit or with mismatched digest/scope: preserve committed truth and reject or quarantine incompatible evidence.
- Raw cancellation after published commit cannot emit a new abort decision; rollback before decision still discards stages and pins.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Scope | L6: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L6: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L6: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L6: literal candidate | Review context |
| Interfaces | L6: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L6: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L6: literal candidate | Review context |
| Resource safety | L6: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Privacy | L6: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Reliability | L6: literal candidate | Review context |
| Recovery | L1: M14: Durable abort records and pre-decision rollback | Review section |
| Persistence | L1: M14: Durable abort records and pre-decision rollback | Review section |
| Serialization | L6: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L6: literal candidate | Review context |
| Observability | L6: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L6: literal candidate | Review context |
| Testing | L11: Acceptance | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Design decisions | L6: literal candidate | Review context |
| Risks | L12: literal candidate | Review context |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-B3AD73E70D1B38BD9493-822A5B4516 | 11 | evidence_group |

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
| Acceptance evidence | L12–18, Acceptance; L13: - Validation failure before marker yields one durable scoped abort result where promised; repeated key+digest resolves the same refusal and no row/index/audit intent appears as committed.; existing IDs TEST-B3AD73E70D1B38BD9493-822A5B4516 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
