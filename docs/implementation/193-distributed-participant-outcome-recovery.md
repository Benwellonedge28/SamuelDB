---
document_id: "SDB-DOC-3F5438982BEE0EC2BF6D"
title: "DT1: prepared participant outcome recovery"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/193-distributed-participant-outcome-recovery"
contract_level: 3
design_path: "docs/implementation/193-distributed-participant-outcome-recovery.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "45c46f23fe6f19268922d22c88614558d752ed0bb16b1faa8e6cfbbcfa95afbd"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a4ff2ce267ebaf24075ee56f3bfee8d34150c5b4d04e0fbb6f79d356e480497d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# DT1: prepared participant outcome recovery

**Revision 078:** [Decision and application evidence](../../crates/samueldb-distributed/src/transaction.contract.md) report terminal state separately from tracked participant application.

**Revision 057:** [Scoped design refinement](382-r057-cross-shard-transaction-contract.md); applies only to the named candidate profiles.

**Revision 047:** [Scoped design refinement](315-r047-transaction-recovery-contract.md); this takes precedence for its named first profiles only.

A participant transitions Unseen → Prepared → CommitApplied or AbortApplied. Abort may also fence delayed prepare from Unseen by durable tombstone. Authentic Commit without an exactly matching durable local prepare is an integrity failure, not permission to synthesize effects. ResolveDecision uses scoped TxID/coordinator proof reference and returns authenticated decision, Undecided or Unavailable. ApplyDecision binds receipt to verified terminal proof digest, local incarnation, durable apply position and exact effect coverage.

On restart, reconstruct intents and reservations before serving conflicting work; a prepared intent is not a visible final value. Reestablish current ownership and resolve against admitted historical configuration and authoritative committed decision evidence. Unreachable coordinator, expired leases and cancelled user request leave the participant prepared; retry with bounded backoff and expose scoped InDoubt. Unrelated work can proceed only when conflict exclusion remains proved. Handoff carries every unresolved intent and fence, or blocks affected transfer; new ownership epochs cannot erase predecessor obligations.

On commit, atomically record effects, terminal state and receipt. On abort, atomically record terminal and discard intents; resources are released once durable evidence exists. Duplicate matching proof returns existing disposition with no second effect. Missing prepare, digest disagreement or conflicting proofs quarantine affected writes for verified recovery. GC requires evidence of coordinated application, fenced retry-window closure, retention and backup safety; old scope identities remain nonreusable even after details are reclaimed.

Faults: terminate after prepare ACK, after proof receive, before local apply barrier and after barrier but before reply. Recovery always reaches at most one effect; a partition and expired timers never authorize local abort. Deliver Abort before delayed Prepare and prove tombstone fences it. Restore an in-doubt checkpoint and require proof before any affected publication.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L11: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L15: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | L11: literal candidate | Review context |
| Concurrency | L9: literal candidate | Review context |
| Scalability | L11: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L9: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L1: DT1: prepared participant outcome recovery | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L9: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L11: literal candidate | Review context |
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
| Failure/recovery | L2–18, DT1: prepared participant outcome recovery; L10: A participant transitions Unseen → Prepared → CommitApplied or AbortApplied. Abort may also fence delayed prepare from Unseen by durable tombstone. Authentic Commit without an exactly matching durable local prepare is an integrity failure, not permission to synthesize effects. ResolveDecision uses scoped TxID/coordinator proof reference and returns authenticated decision, Undecided or Unavailable. ApplyDecision binds receipt to verified terminal proof digest, local incarnation, durable apply pos […] | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
