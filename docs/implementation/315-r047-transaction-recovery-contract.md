---
document_id: "SDB-DOC-BA786742898F985BA785"
title: "Cross-shard serializability, membership application and receipt milestones"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/315-r047-transaction-recovery-contract"
contract_level: 3
design_path: "docs/implementation/315-r047-transaction-recovery-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F13","F29","F30","F31","F33"]
prior_document_sha256: "d488cd27d4dc7a98694a84e16e4b9165bed8a2f785c9b8132d3fb558f60d06e9"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6d3bf810ddc832519533276a3d480fd86a185fed6a650e9b2eada6eb7123dfbb"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Cross-shard serializability, membership application and receipt milestones

**Revision 081:** [Replay boundary](../../crates/samueldb-recovery/src/replay.contract.md) distinguishes checkpoint membership, WAL continuity and partial private application.

**Revision 057:** [Scoped design refinement](388-r057-cross-shard-implementation-handoff.md); applies only to the named candidate profiles.

**Revision 056:** [Scoped design refinement](379-r056-replicated-authority-contract.md); applies only to the named candidate profiles.

**Revision 054:** [Scoped design refinement](364-r054-admin-command-contract.md); applies only to the named candidate profiles.

**Revision 047 candidate · F13/F29/F30/F31/F33.** Refines [DT1](192-distributed-durable-decision-fencing.md), [participant recovery](193-distributed-participant-outcome-recovery.md), [local predicate checks](205-p021-serializable-predicate-conflicts.md), [elections](274-p027-multi-region-elections.md), and the [R046 commit domain](311-distributed-and-science-evidence-reconciliation.md).

## Conservative serializable write profile

Acquire one exclusive durable permit per qualified enrolled commit domain before pinning any transaction read snapshot. All writes affecting enrolled data, even local maintenance/admin/single-shard writes, use the same permit; unsupported dynamic out-of-domain effects refuse. Keep it through a durable abort, or irrevocable commit plus durably verified application before another conflicting writer snapshots. Failover reconstructs permit ownership from authority; no timeout unlock. Direct historical reads still require their existing certified cut. During migration, refuse domains whose local writers are not all enlisted. Fixture: two transactions read opposite shards and update disjoint keys. Kill one after durable decision but before application; the other cannot use a snapshot obtained ahead of its permit or commit on the earlier world.

## One qualified membership rule

Use the [published Raft extended paper §6](https://web.stanford.edu/~ouster/cgi-bin/papers/raft-extended.pdf) transitions for this profile. The latest durable local configuration governs consensus even before commitment. Joint entry requires separate old and new majorities. Append final only after joint commit; the final entry commits under the new configuration. This supersedes the R045 requirement that the final entry also use the joint quorum. When safe uncommitted suffix replacement occurs, recompute configuration from surviving log and last-included snapshot configuration; removed leaders step down upon final commitment. Block client traffic while locally unstable without blocking consensus RPCs. Do not mix transition algorithms in one group or change an in-progress group through rolling configuration. Fixture: old ABC, new BCD, joint commits with B+C; after final append, C+D can commit final under the proper leader/log conditions, but an old A+B quorum cannot. Reorder/crash immediately before each commitment; no incompatible committed prefix or stale client ACK.

## Separate decision evidence from applied completion

First distinguish immutable scoped DecisionRecorded evidence from CommitApplied. The former may record Commit while materialization is pending; only the latter acknowledges write completion after durable application evidence from every writing participant. Policy and query frontier checks remain separate. Bind requested milestone in negotiated operation and digest; older clients must not interpret decision evidence as completion. Resolve by original authenticated identity/digest and advance only application status, never mutate the decision or reexecute. Fixture: lose reply after authoritative commit with B unapplied; resolution returns original decision pending, then applied after B, while duplicate proof does not reapply A.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L15: literal candidate | Review context |
| Does not own | L15: literal candidate | Review context |
| Requirements | L19: literal candidate | Review context |
| Invariants | L23: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L23: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L23: literal candidate | Review context |
| Errors | L15: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L15: literal candidate | Review context |
| Observability | L21: Separate decision evidence from applied completion | Review section |
| Testing | L21: Separate decision evidence from applied completion | Review section |
| Acceptance criteria | L21: Separate decision evidence from applied completion | Review section |
| Traceability | L19: literal candidate | Review context |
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
