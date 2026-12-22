---
document_id: "SDB-DOC-F992E8FC0357FB58A08A"
title: "D1C transaction execution and recovery semantics"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/72-d1c-transaction-execution"
contract_level: 3
design_path: "docs/implementation/72-d1c-transaction-execution.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F992E8FC0357FB58A08A-R159-01","REQ-F992E8FC0357FB58A08A-R160-01"]
test_ids: ["TEST-F992E8FC0357FB58A08A-R159-01","TEST-F992E8FC0357FB58A08A-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "39ccd1b2a8c648b831b4c8d1ce99954cb265f15127d5049c9e3563b7294b4fc5"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f0dc79df77e572ad53e3893a2588592403d45bf44abe8a5963f833c7f5c5a75b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-F992E8FC0357FB58A08A-R159-01","test":"TEST-F992E8FC0357FB58A08A-R159-01","status":"NotRun"},{"requirement":"REQ-F992E8FC0357FB58A08A-R160-01","test":"TEST-F992E8FC0357FB58A08A-R160-01","status":"NotRun"}]
---

# D1C transaction execution and recovery semantics

**Revision 051:** [Scoped design refinement](345-r051-foundation-bindings.md); applies only to the named first profiles.

**Revision 050:** [Scoped design refinement](341-r050-operator-evidence-contract.md); this takes precedence for its named first profiles only.

**Scope:** [embedded profile](70-d1c-typed-embedded-profile.md). The coordinator alone advances committed state. The durable provider cannot return an application commit; the volatile reference never claims that an append reached stable media.

| State | Admitted actions | Exit and evidence |
|---|---|---|
| Open / no transaction | Negotiate required capabilities; begin read or obtain exclusive write admission with deadline and budget. | Capture committed frontier, catalog and policy in one snapshot. On refusal before any accepted replay reservation/effect use NotAdmitted for that call only. |
| Read pinned | Bind typed operation under the captured catalog. Fetch or scan same snapshot. | Close releases pins; read-only finish neither emits WAL nor advances commit position. |
| Write collecting | One writer handle at a time; read current captured snapshot plus own overlay. A typed error on a staged call leaves earlier stage unchanged; caller can continue or explicitly abandon. | A staged count is tentative. One mutation batch, no savepoints, no independent intents; an empty write batch refuses without advancing frontier. |
| Validating | Freeze canonical request; authorize scope and effective policy again; check resource and schema; build final nonempty mutation batch. | Normal errors before terminal attempt follow the established NotAdmitted vs durable abort distinction. Same admitted key/digest returns original receipt, conflicting digest rejects, expired/unknown cannot mint a new attempt. |
| Deciding | Under writer authority append immutable chosen frames, then barrier. | Known durable commit or authorized durable abort only after proof. Sync/write error with uncertain side effects fences writer and reports UnknownOutcome; no speculative abort or second terminal write. |
| Publishing | Apply exactly the verified commit to an unpublished state, then publish state and matching outcome atomically. | If local materialization fails after verified durability, fence and recover; return no false abort. Reader pins preserve prior complete snapshot. |
| Recovering | Re-open through verified provider; validate authority, checkpoint and WAL; replay accepted terminal units. | No ordinary ready state for malformed required semantic records, duplicate decisions or an unproven frontier. Resolve from authorized durable receipts only. |

## Deterministic application

- Serialize read-write transactions from begin through terminal publication. Read-only snapshots linearize at snapshot acquisition; they may overlap a writer and see the old frontier while it is uncommitted. No unpinned reads, out-of-band catalog writes or upgrade from read-only; a new write transaction gets a fresh snapshot. Thus admitted serializable operations can be ordered by the write publication / read acquisition frontiers without predicate conflict detection in this profile. Compare [SQLite’s isolation documentation](https://www.sqlite.org/isolation.html) for precedent, not an assertion of equivalent implementation.
- Use one overlay entry per (ObjectID, canonical key). Later staged actions on that key replace its proposed final effect, never its original version. A delete of an absent key is a public NotFound before staging; put then delete of an originally absent key cancels that key’s proposed effect. On WAL encode one final mutation for each affected key; emit sorted by raw ObjectID and complete CV1 key bytes, which is *physical batch order*, not query order. Validate old version as the latest *live* row position in the committed base (absent when missing/tombstoned); reject duplicate keys inside a WAL batch.
- Every D1C durable write requires the [scoped replay key and retry contract](56-terminal-outcome-and-wal-decision-format.md), including one DDL create. Operation kind is exact CV1 Text `d1c.create` for reserved-target DDL and `d1c.write` for row-only batches. Validate it against the batch at terminal commit. Empty/no-net-effect write is refused without a commit; a standalone known abort requires the authorized replay reservation and durable evidence. Canonical logical request is one CV1 sequence containing Text `D1C.1`, Bytes(StoreID), Bytes(TenantID), Integer expected catalog epoch, and a sequence of final mutations in the order above. Each mutation is a CV1 sequence: Bytes(ObjectID), Integer mutation kind, Bytes(complete encoded CV1 key), Boolean old-version-present, Integer old position when present or Null otherwise, Integer physical value kind, Bytes(exact encoded physical value payload). Use the existing request digest domain; TxID/ordinals and result frontier are not in the preimage. API replay of an existing key uses the original request digest/receipt or the exact original frozen request, never re-creates its digest from a different snapshot. Check profile, tenant and epoch at admission; denial does not disclose another scope's receipts. A same-key retry returns proof rather than reevaluating prior business effect.
- Apply all mutations or none at next checked position. Catalog-only commits use reserved target and WAL Put rules; row-only commits forbid that target. Validation uses pre-commit state and fails if a durable required record contradicts it; it is a corrupt log, not a client-level constraint error which may be ignored. D1C does not support external intents; reject an intent frame inside a candidate committed batch. No replay-driven application callbacks.
- Abort-only WAL retains scoped evidence and advances physical coverage, not committed frontier or catalog epoch. Idle checkpoints keep both epochs and unexpired outcomes while changing only the storage generation. Restore verifies logical content and eligible outcomes in isolation; [promotion](75-d1c-implementation-gates.md) is separately fenced, uses fresh WriterID and must preserve or explicitly map any claimed comparable receipt scope. Never advertise backed-up history or receipt retention beyond proven coverage.

Use [ordered local commit](04-wal-and-local-commit.md), [terminal decisions](56-terminal-outcome-and-wal-decision-format.md), [restart protocol](57-restart-checkpoint-and-durability-evidence.md) and the [commit companion](../../crates/samueldb-transaction/src/commit.contract.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | L24: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L23: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L21: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L22: literal candidate | Review context |
| Resource safety | L23: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L22: literal candidate | Review context |
| Recovery | L1: D1C transaction execution and recovery semantics | Review section |
| Serialization | L21: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L23: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L23: literal candidate | Review context |
| Traceability | L23: literal candidate | Review context |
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
| Failure/recovery | L2–19, D1C transaction execution and recovery semantics; L8: **Scope:** [embedded profile](70-d1c-typed-embedded-profile.md). The coordinator alone advances committed state. The durable provider cannot return an application commit; the volatile reference never claims that an append reached stable media. | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

First durable profile scopes and finish ordering.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](65-wal-payload-and-chain-encoding.md) · [89-d1c-safe-provider-and-fencing.md](89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-F992E8FC0357FB58A08A-R159-01.** First D1C MUST keep one serialized writer with existing F1 terminal ordering and durable scoped Resolve. Do not route through volatile publication, optional multiwriter, savepoint, job or archive workflow; no ordinary success before scoped proof and coherent publication.

**TEST-F992E8FC0357FB58A08A-R159-01 (NotRun; verifies REQ-F992E8FC0357FB58A08A-R159-01).** NotRun: Trace original Commit across pre-admission refusal, P03 and P04. Assert live fence, verified publication once, and no optional extension or barrier substitution.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Mode3 candidate state sequence and supported branches. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](65-wal-payload-and-chain-encoding.md) · [89-d1c-safe-provider-and-fencing.md](89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md) · [407-r065-d1c-catalog-receipt-reconciliation.md](407-r065-d1c-catalog-receipt-reconciliation.md).

**REQ-F992E8FC0357FB58A08A-R160-01.** Mode3 first durable create MUST follow private qualified descriptor/capacity, checked H+1, standalone reserve submit, exact reachable barrier, qualified target use in normal terminal path and original scoped result; any uncertain physical phase fences. Baseline modes remain untouched; optional concurrent writer, savepoint, deadlock/job and archival qualification excluded.

**TEST-F992E8FC0357FB58A08A-R160-01 (NotRun; verifies REQ-F992E8FC0357FB58A08A-R160-01).** NotRun: Trace reserve-only restart, qualified named abort and successful exact create as separate paths under single writer. None of the first two advances catalog epoch; abort preserves burn; commit advances only once after proof/apply.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
