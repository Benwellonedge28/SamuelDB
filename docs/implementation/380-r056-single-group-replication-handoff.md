---
document_id: "SDB-DOC-4D94551EC07C8A611D04"
title: "Sixth implementation handoff: one replicated group, no sharding"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/380-r056-single-group-replication-handoff"
contract_level: 3
design_path: "docs/implementation/380-r056-single-group-replication-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F12","F13","F29","F30","F31","F56","F75"]
prior_document_sha256: "c4cc0d177f1aff22cc7c81ced040d98b5376fd0cfda06436db80bd2abbd04f4e"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f58bdfb0e563e3df87969bb415f1313d49f5629df4f9540bbb89e6f33a94cb21"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Sixth implementation handoff: one replicated group, no sharding

**Revision 057:** [Scoped design refinement](388-r057-cross-shard-implementation-handoff.md); applies only to the named candidate profiles.

**Revision 056 candidate · F12/F13/F29/F30/F31/F56/F75.** Requires the independently qualified [local durable path](355-r052-durable-implementation-handoff.md), [server boundary](368-r054-first-server-handoff.md) and [fenced recovery practices](374-r055-recovery-and-movement-handoff.md). Begin with bounded synthetic peer transport and one commit domain. Cross-shard transactions, elastic split, edge synchronization, protected/multi-region runtime and historical reads remain separately selectable and qualified.

| Step | Existing planned seams | Must be observable before advancement |
|---|---|---|
| Establish admitted group | [Replica](../../crates/samueldb-replication/src/replica.contract.md), [membership](../../crates/samueldb-cluster/src/membership.contract.md), [replication profile](12-replication-and-placement.md) | Tie store/member incarnations, group identity, committed configuration and epoch to one authority. Stale/cross-role/unknown peers do not change term or state. |
| Replicate and apply | [Stream](../../crates/samueldb-replication/src/stream.contract.md), [acknowledgement](../../crates/samueldb-replication/src/acknowledgement.contract.md), [apply](../../crates/samueldb-replication/src/apply.contract.md) | Establish durable matched prefix, quorum witness under applicable membership, ordered deterministic local apply and scoped receipt before acknowledgement. Local sync or follower catch-up alone does not acknowledge application success. |
| Read and recover | [Verified replica](../../crates/samueldb-replication/src/verification.contract.md), [repair](../../crates/samueldb-replication/src/repair.contract.md), [consistency feature](features/F31.md) | Named read policy, exact required authority/apply cut and scope. Rejoin after crash only after current compatible manifest/prefix proof; corruption has no automated fallback to stale valid bytes. |

## Integration invariant

A local provider may store replicated log/state and satisfy the local portion of a persistence proof. It cannot generate a competing standalone transaction result while the store is enrolled. Only a verified replicated decision may cross into application apply through the local owner seam, bound to group term/index, scope, canonical command digest and current writer fence. Order application and durable receipt publication on the same proven decision. Reject stale prepared results and uncertain identity; preserve durable evidence for same-request resolution.

## First verification order

1. Independently enumerate small election, restart, append and reply orderings. Separate expected durable-state witness from client observation and from a synthetic liveness result.
2. Test crash after durable quorum but before client reply; verify same original decision resolves correctly after recovery. Isolate former leader; verify no new strong read or commit success without current proofs.
3. Simulate follower loss, compaction, incomplete snapshot and incompatible incarnation. Verify no shortcut from catch-up or manifest bytes to voter membership or read readiness.
4. Repeat failure semantics on real approved independent providers before production. Test configuration transitions and role changes only by their named qualified rule. One group passing does not qualify cross-shard commit, cloud failover or a production multi-region recovery objective.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: literal candidate | Review context |
| Ownership | L15: literal candidate | Review context |
| Does not own | L15: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L13: Integration invariant | Review section |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: Sixth implementation handoff: one replicated group, no sharding | Review section |
| Behaviour | L15: literal candidate | Review context |
| Integration | L1: Sixth implementation handoff: one replicated group, no sharding | Review section |
| Concurrency | L15: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L15: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L15: literal candidate | Review context |
| Errors | L15: literal candidate | Review context |
| Recovery | L20: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L15: literal candidate | Review context |
| Testing | L17: First verification order | Review section |
| Acceptance criteria | L19: literal candidate | Review context |
| Traceability | L15: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–13, Sixth implementation handoff: one replicated group, no sharding; L8: &#124; Step &#124; Existing planned seams &#124; Must be observable before advancement &#124; | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L18–25, First verification order; L20: 1. Independently enumerate small election, restart, append and reply orderings. Separate expected durable-state witness from client observation and from a synthetic liveness result. | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
