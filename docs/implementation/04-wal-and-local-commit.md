---
document_id: "SDB-DOC-D8B2169106C215BF6A37"
title: "WAL, local commit, durability and recovery"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/04-wal-and-local-commit"
contract_level: 3
design_path: "docs/implementation/04-wal-and-local-commit.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "b1c420f963397aca4a0e864dde9ff33fe803eb11e31ca664c41f4931c9c1cd77"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "44ea67bda07cc1c01f7c5a71f183f43e438f40dfe536ec30a75ac0c4c6e29fce"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# WAL, local commit, durability and recovery

**Revision 052:** [Scoped design refinement](352-r052-transaction-decision-fences.md); applies only to the named first profiles.

**Revision 041:** [Bounded refinement](205-p021-serializable-predicate-conflicts.md) adds exact behavior for the applicable profile; provider qualification is independent.
**Owners:** transaction, WAL, MVCC, checkpoint, recovery. **Gate:** G2. Serializable scope is one native store. An existing active WAL may be read during recovery, never concurrently by an independent writer.

## Batch payload (binary fields per contract 03)
TxBegin: tx_id, start_snapshot_position, catalog_epoch, policy_epoch, retry_window, request_digest, operation-key presence and bounded typed operation-key bytes. Mutation: tx_id, object_id, mutation kind(u8), typed key bytes, optional old-version coordinate, typed value bytes or chunk descriptor; tombstone value length zero. Intent: tx_id, intent kind(u16), deterministic ordering ordinal and typed payload. Commit: tx_id, assigned commit_position, start/end ordinal, count, request_digest and batch digest. Commit binds every included ordered plaintext mutation/intent frame and header identity through a domain-separated digest. Segment end binds final frame ordinal, commit frontier and predecessor digest; seal/sync before starting a successor. WAL writes never use transaction IDs to infer ordering. Physical/audit outbox external delivery may occur later, but durable intent is part of commit.

## State transition
Open→Validating: freeze staged operations and check access, catalog and read observations with coordinator held. Validating→Aborted on proven validation fail: no commit marker; persist terminal outcome when operation identity promised, via [the Revision 011 candidate decision registry](56-terminal-outcome-and-wal-decision-format.md). No proven abort can be inferred solely from an unverified incomplete active suffix. Validating→Recording: assign next position, append begin/records/decision. Recording→Durable only after append barrier returns success or verified recovery establishes durable fact. Durable→Applied atomically publish catalog, rows, indexes and scoped outcomes at one frontier. Applied→Replied sends receipt; failing to reply does not abort. If persistence may have succeeded, enter Uncertain and close admission for that writer; recovery resolves. Never keep admitting while a failed barrier leaves commit order ambiguous.

## Read and validation
Snapshot isolation sees own writes plus visible committed versions and validates write-write conflict/constraints. Serializable extends conflict check to all recorded point and range dependencies, including empty predicate matches; an unprovable access path records a whole-object dependency. Maintain bounded mutation journal for active snapshots. If required validation coverage is pruned or budget exhausted, return Serialization retry on a fresh snapshot. Read-only serializable transactions use coherent snapshot assigned before subsequent commits and no hidden external dependencies. Savepoint captures staging frontier and leaves already-known dependencies conservatively recorded; no external effects before parent decision.

## Checkpoint and tail handling
Flush every new immutable object first, then manifest, then authority slot with file and directory barrier. Retain WAL needed by old authority, oldest snapshot, backup, CDC replicas and unexpired outcome windows. Determine first safe frame floor from minimum frontier. A valid full pre-barrier tail commit may survive; treat verified decisions as committed if chain complete, never expose a partial mutation. Invalid bytes inside declared sealed/required durable range quarantine; only an incomplete uncommitted active suffix qualifies for truncation. A short unacknowledged malformed suffix can be discarded only when no valid marker or independently required frontier follows. Replay uses captured mutations and idempotent apply at positions, no host-time or SDK effects.

## Test cases
Each step in Rev002 crash matrix plus duplicate receipt, stale writer, checkpoint with old reader pinned, invalid epoch after DDL, same key after expired window, and provider injecting uncertain sync. Verify exact state at each acknowledged frontier and deterministic replay totals.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L15: literal candidate | Review context |
| Does not own | L6: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Invariants | L6: literal candidate | Review context |
| Dependencies | L15: literal candidate | Review context |
| Data model | L9: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L15: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L6: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L15: literal candidate | Review context |
| Security | L6: literal candidate | Review context |
| Errors | L12: literal candidate | Review context |
| Recovery | L1: WAL, local commit, durability and recovery | Review section |
| Serialization | L12: literal candidate | Review context |
| Compatibility | L9: literal candidate | Review context |
| Observability | L12: literal candidate | Review context |
| Testing | L20: Test cases | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Failure/recovery | L2–8, WAL, local commit, durability and recovery; L7: **Owners:** transaction, WAL, MVCC, checkpoint, recovery. **Gate:** G2. Serializable scope is one native store. An existing active WAL may be read during recovery, never concurrently by an independent writer. | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
