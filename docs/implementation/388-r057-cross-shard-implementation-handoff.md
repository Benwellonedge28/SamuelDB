---
document_id: "SDB-DOC-66DC133E1F457D479344"
title: "Seventh implementation handoff: bounded cross-shard transactions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/388-r057-cross-shard-implementation-handoff"
contract_level: 3
design_path: "docs/implementation/388-r057-cross-shard-implementation-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F12","F13","F23","F29","F33","F56","F77"]
prior_document_sha256: "34185da5352cee3a4a431153a92b51f8d74adcad11f7140bdb08c6b089ce2119"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "211dfb8548802f02ffed19e36cae7cfb957c7dad0ea9b15ec1cec4537e135423"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Seventh implementation handoff: bounded cross-shard transactions

**Revision 086:** [Distributed companion workstream](417-r086-optional-profile-implementation-handoff.md#distributed) connects dependency gates to file-specific recovery and coverage evidence.

**Revision 057 candidate · F12/F13/F23/F29–F33/F56/F77.** Starts only after independently qualifying the [single-group replication path](380-r056-single-group-replication-handoff.md). For the first topological profile use one consensus-backed transactional commit domain, one authoritative decision log, statically bounded participant scopes, and an expressly admitted isolation contract. Do not infer strict global real-time order, partition availability, or broad range/predicate locking from atomic outcome.

| Work unit | Existing source contracts | Exit criterion |
|---|---|---|
| Route and enroll | [Routing](../../crates/samueldb-distributed/src/routing.contract.md), [coordinator](../../crates/samueldb-distributed/src/coordinator.contract.md), [canonical partition rules](360-r053-distributed-depth-contract.md) | Pin exact authorized topology, effect scope and participant incarnations; same-operation retry cannot change list, route or effect digest. Unknown or out-of-domain scope refuses before effects. |
| Prepare and attest | [Transaction](../../crates/samueldb-distributed/src/transaction.contract.md), [DT1 authority](192-distributed-durable-decision-fencing.md), [participant recovery](193-distributed-participant-outcome-recovery.md) | Each participant durably escrows intents and required validation evidence once; an unproven prepare is not a failed/aborted decision. Neither receipt or lock expiry releases intent. |
| Decide, resolve and apply | [Recovery](../../crates/samueldb-distributed/src/recovery.contract.md), [replicated application](379-r056-replicated-authority-contract.md), [receipt milestones](315-r047-transaction-recovery-contract.md) | One irrevocable Commit or Abort from qualified decision quorum. Preserve immutable outcome through retry. Applied evidence is separate: never acknowledge completed effects for a missing participant. |
| Coordinated visibility and topology | [Distributed query](../../crates/samueldb-distributed/src/query.contract.md), [rebalance](../../crates/samueldb-distributed/src/rebalance.contract.md), [certified cut](311-distributed-and-science-evidence-reconciliation.md) | A read pins certified compatible frontier; no mixing shard heads. Reshape plans cannot race a live participant generation fence; post-cutover authorization and read readiness are checked separately. |

## First fault and acceptance matrix

- Lose decision quorum after one or more prepares. Keep unresolved evidence and report truthful unknown status; no participant-visible new effect is treated as cross-domain atomic success. Restore authority and apply exact proof once.
- Cut after Commit is durable but before all apply. Compare DecisionRecorded versus CommitApplied; only certified participant-converged snapshots see this effect. A canceled request is never automatically reported aborted.
- Attempt an authorized move, pause with unresolved prepare and try to publish replacement writes. Fencing, verified transfer/recovery, and current policy all must hold. Old owners reject stale mutation. Failure of placement or proof is not grounds to weaken consistency or move data to another location.
- Test an unrelated healthy shard separately and distinguish scoped service readiness from cross-shard guarantee. Keep profile prerequisites and matrix fixtures separate from production distribution or fault drills.

These are planned reference tests, not qualified engine results. This handoff does not expand Rust paths or modify the repository.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L16: literal candidate | Review context |
| Does not own | L17: literal candidate | Review context |
| Requirements | L18: literal candidate | Review context |
| Invariants | L17: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: Seventh implementation handoff: bounded cross-shard transactions | Review section |
| Behaviour | L16: literal candidate | Review context |
| Integration | L1: Seventh implementation handoff: bounded cross-shard transactions | Review section |
| Concurrency | L16: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L18: literal candidate | Review context |
| Errors | L18: literal candidate | Review context |
| Recovery | L18: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L19: literal candidate | Review context |
| Observability | L16: literal candidate | Review context |
| Testing | L14: First fault and acceptance matrix | Review section |
| Acceptance criteria | L14: First fault and acceptance matrix | Review section |
| Traceability | L16: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–14, Seventh implementation handoff: bounded cross-shard transactions; L8: &#124; Work unit &#124; Existing source contracts &#124; Exit criterion &#124; | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L15–24, First fault and acceptance matrix; L17: - Lose decision quorum after one or more prepares. Keep unresolved evidence and report truthful unknown status; no participant-visible new effect is treated as cross-domain atomic success. Restore authority and apply exact proof once. | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
