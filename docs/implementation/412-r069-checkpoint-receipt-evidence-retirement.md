---
document_id: "SDB-DOC-0440A927652D83838D7E"
title: "Checkpoint receipt proof before retiring WAL evidence"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/412-r069-checkpoint-receipt-evidence-retirement"
contract_level: 3
design_path: "docs/implementation/412-r069-checkpoint-receipt-evidence-retirement.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0440A927652D83838D7E-R166-01"]
test_ids: ["TEST-0440A927652D83838D7E-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "d164da1549d01f0aae23ca0298839a4ff925e574b0b2026e8158065d5bc8ce8f"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6ea57589ce435cd60866fae92b737fd956bd525060d6e2a00ce05343ab59e2ba"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-0440A927652D83838D7E-R166-01","test":"TEST-0440A927652D83838D7E-R166-01","status":"NotRun"}]
---

# Checkpoint receipt proof before retiring WAL evidence

**Revision 069 · design-only refinement.** D1C mode 2, retry epoch 1 without pruning. Refines [restart and checkpoint](57-restart-checkpoint-and-durability-evidence.md), [physical payloads](66-manifest-and-checkpoint-payloads.md), [concurrent checkpoint publication](346-r051-wal-checkpoint-contract.md) and [catalog/receipt reconciliation](407-r065-d1c-catalog-receipt-reconciliation.md). No new format, receipt retention window, or permission to retire WAL is implied.

## Independent reconciliation from the old anchor

1. Pin the previous independently qualified OutcomeRoot/physical coverage anchor, ordered WAL dependencies, and candidate exact data/catalog/read and terminal physical coordinates. Only verified empty genesis supplies the empty outcome base. Derive expected receipts by walking the contiguous qualified **physical** decision suffix, traversing authenticated object/rotation ancestry instead of guessing ordinal continuity across files. Include every eligible committed and aborted outcome at or before the proposed terminal cut, including abort-only records not advancing logical position. Required evidence beyond that cut still belongs to the active chain.
2. Merge prior entries and suffix decisions by the existing scoped outcome order, under checked memory/work grants. Compare exact canonical identity, request digest, TxID, terminal kind, result or abort evidence, and original terminal locator against candidate entries. No count-only test, normalization that drops origin, or candidate inventory used as its own oracle. Refuse duplicate terminal decisions or conflicting facts; do not accept repeated physical history as a benign duplicate input. Confirm logical frontier, exact terminal coverage and mode-2 no-pruning/fence invariants. Use the existing descriptor-receipt cross-check as an additional gate, not as proof of complete coverage for data writes and aborts.
3. The candidate may be structurally valid but not verified: missing independent inputs or exhausted proof leaves publication blocked and pins held; contradictions with verified evidence quarantine it. Protect bound receipts from unrelated tenant lookup or raw logs. This rule does not weaken accounting or custody for failed stages.

## Publication and retirement are distinct decisions

Store-private checkpoint verification only permits proceeding to authority publication. Compare pinned ancestry and current writer fence under the checkpoint handoff; verify required post-base chain, durable new members, and qualified authority-slot plus namespace barriers. Reopen/revalidate exact published root and coverage before releasing candidate-specific proof pins. Uncertain publication resolves the same attempted checkpoint decision; no reclamation while old versus new root remains unknown. Evidence never grants a newer root permission to pretend the old branch is recoverable.

Reclamation enumerates actual surviving authority roots and explicit owners: other eligible A/B authority, active chain, backup / restore / proof jobs, readers and other retained references. Do not treat “second slot” as automatically old/obsolete; qualification decides whether it can still require an object. Retire only members outside the complete dependency set, using a separate authorized cleanup decision against current ownership, protection and provider identity. Delay credit until actual cleanup proof; keeping a pin or bytes is safer than claiming successful deletion. Neither retirement nor replay may turn an exact committed outcome into NotAdmitted or add a supported prune window.

## Fault fixtures and owner seams

- Old root at c20 has commit receipt A. Abort B occurs after its physical cursor at the same c20. Candidate covers physical B but contains only A: refuse despite valid bytes, unchanged data cut and correct catalog cross-check. Same count but substituted locator also refuses. Matching successor resolves A and B even after individually eligible WAL objects retire.
- Crash after new slot installation but before namespace proof. Outcome coverage must still resolve; no cleanup from readable candidate alone. When publication verifies, keep WAL still pinned by an eligible older slot or in-progress backup. Drop that reference and run a separately authorized retirement decision.
- [Coordinator](../../crates/samueldb-checkpoint/src/coordinator.contract.md), [validation](../../crates/samueldb-checkpoint/src/validation.contract.md), [replay](../../crates/samueldb-recovery/src/replay.contract.md), [retry](../../crates/samueldb-transaction/src/retry.contract.md) and [crash recovery tests](../../tests/integration/crash_recovery.contract.md) carry the evidence duties. This is a design acceptance checklist, not passed runtime tests.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Ownership | L8: literal candidate | Review context |
| Does not own | L13: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | L7: literal candidate | Review context |
| Data model | L8: literal candidate | Review context |
| Interfaces | L8: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L13: literal candidate | Review context |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L1: Checkpoint receipt proof before retiring WAL evidence | Review section |
| Testing | L1: Checkpoint receipt proof before retiring WAL evidence | Review section |
| Acceptance criteria | L1: Checkpoint receipt proof before retiring WAL evidence | Review section |
| Traceability | L7: literal candidate | Review context |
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
| Acceptance evidence | L18–24, Fault fixtures and owner seams; L20: - Old root at c20 has commit receipt A. Abort B occurs after its physical cursor at the same c20. Candidate covers physical B but contains only A: refuse despite valid bytes, unchanged data cut and correct catalog cross-check. Same count but substituted locator also refuses. Matching successor resolves A and B even after individually eligible WAL objects retire. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Rev166 design scope reconciliation only. R069 mode-2 retirement MUST remain scoped to mode 2; mode-3 must never treat terminal-only matching outcome proof as sufficient to forget a standalone reservation or its original coordinate. Existing byte assignments and activation are unchanged.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md).

**REQ-0440A927652D83838D7E-R166-01.** R069 mode-2 retirement MUST remain scoped to mode 2; mode-3 must never treat terminal-only matching outcome proof as sufficient to forget a standalone reservation or its original coordinate.

**TEST-0440A927652D83838D7E-R166-01 (NotRun; verifies REQ-0440A927652D83838D7E-R166-01).** Candidate exact terminal receipts and F match, but omits earlier reserve-only 02. Refuse mode-3 completeness and keep source pins; existing mode-2 result unchanged.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
