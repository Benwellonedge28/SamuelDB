---
document_id: "SDB-DOC-1E0017CA068635EE1680"
title: "D1C genesis, append, rotation and receipt order"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 159
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/90-d1c-genesis-rotation-and-ack"
contract_level: 3
design_path: "docs/implementation/90-d1c-genesis-rotation-and-ack.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1E0017CA068635EE1680-R159-01"]
test_ids: ["TEST-1E0017CA068635EE1680-R159-01"]
referenced_requirement_ids: []
prior_document_sha256: "72f5014b8b8026a39c6f2ed5286d3b704bc01de4a07640bb13752ce78dc8a142"
source_revision: "Rev145"
coverage_status: "R159 G2-D1/D1C scoped durable reconciliation; D4 remains held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1bb879245527c5324dbce24d5494ca302e75b4f18cdf7c9d37f3b38a731402a3"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-1E0017CA068635EE1680-R159-01","test":"TEST-1E0017CA068635EE1680-R159-01","status":"NotRun"}]
---

# D1C genesis, append, rotation and receipt order

**Revision 052:** [Scoped design refinement](352-r052-transaction-decision-fences.md); applies only to the named first profiles.

**Revision 051:** [Scoped design refinement](346-r051-wal-checkpoint-contract.md); applies only to the named first profiles.

**Revision 047:** [Scoped design refinement](314-r047-storage-recovery-authority.md); this takes precedence for its named first profiles only.

**Revision 019 proposal.** Refines [D1 authority slots](64-store-bootstrap-and-authority-slots.md), [WAL bytes](65-wal-payload-and-chain-encoding.md) and [D1C transaction semantics](72-d1c-transaction-execution.md), using the [qualified file provider](89-d1c-safe-provider-and-fencing.md). The on-disk field assignments do not change. “Verified” here includes matching provider barriers, not merely readable bytes.

## Four ordered protocols

| Protocol | Required sequence | What counts as published |
|---|---|---|
| Genesis | Authorize empty private root → acquire stable writer fence → create/verify root namespace, metadata and object directories → write Store.meta and empty active WAL plus generation-0 manifest → file barriers and necessary parent barriers → write/sync slot A candidate → atomic replace → root barrier → revalidate referenced identities | A verified genesis and its active log are reachable; only then Ready. Partially initialized directory is not a recreatable empty store. |
| Local commit or named abort | Bind scope, digest, base frontier and live fence → reserve mutation/decision batch and publication state → append exact frames to current **already reachable** active WAL in order → verify terminal record → qualified file barrier covering required prefix → publish result/versions coherently → send response | Transaction alone emits Committed or known durable abort. Abort does not advance commit frontier. Manager pre-reserves apply/publication work. A filesystem callback or write result is not caller success. |
| Rotation | Quiesce new append admission → finish or resolve any in-flight terminal step → seal a nonempty active file with existing EndOfSegment bytes and barrier → create/sync successor header → barrier containing WAL directory if namespace changed → verify new manifest referencing required sealed chain and fresh active header → sync manifest file+directory → publish parity slot via sync+atomic replace+root barrier → activate successor append | The authoritative successor slot references old history and reachable fresh active object. A header-only active has no EndOfSegment; replace it without a fabricated sealed edge, retaining existing previous digest. |
| Checkpoint and release | Freeze logical cut and outcome coverage at one verified point → stage segment/outcome objects and any needed retained log anchors → each applicable file and directory barrier → publish successor manifest and slot in that order → verify selected successor and all active pins | Old roots/WAL remain pinned until the full [checkpoint retention proof](57-restart-checkpoint-and-durability-evidence.md) permits reclamation. Do not couple terminal success to checkpoint completion for an already reachable WAL. |

Manifest creation does not authorize sector overwrite and is not a writer lease. Put terminal frames and their batch within one valid active segment as D1 requires. If rotation is needed, complete it **before** admitting the batch. Reject an oversized request under the negotiated grant; never split an atomic decision across files as a hidden fallback.

## Recovery-specific decisions

1. **Older manifest still calls a valid sealed file active.** This can arise after the old file was sealed but before slot publication. If the selected manifest points at that exact file and its terminal seal, prefix and predecessor validate, treat the file as sealed for recovery: replay verified logical units, never append after its seal. While fenced, build/select a verified successor before admitting writes; preserve old physical and logical proof. This is not arbitrary discovery of orphan successors. An invalid seal in the required/ambiguous region refuses.
2. **Complete terminal marker is readable after process restart.** Reading bytes from the OS cache is not proof they reached media. Before exposing a recovered durable decision, verify chain, digest, scope, qualified file persistence and reachability under the new fence. For active bytes not already established as durable, re-establish the file barrier (and required namespace proof) before Ready or durable Resolve. If this cannot be done, refuse readiness and keep outcome unknown rather than report abort.
3. **Incomplete or ambiguous active suffix.** A scanner accepts a fully verified prefix; it may discount only a provably nonterminal incomplete extension outside required history. Required corruption, competing terminal evidence or uncertain classification fails closed. In the first provider profile, **no in-place truncation of a partial physical frame for reopening writes is qualified by this design**. Offer authorized diagnostics or isolated verified restoration; normal write admission remains unavailable until a separate append-resumption/repair capability is proved. A fully valid set of nonterminal frames without partial bytes may be sealed after contiguous validation without emitting a synthetic abort.
4. **Fresh writer.** Takeover creates a fresh WriterID for newly allocated WAL objects and does not resume logical append under a retired identity. A qualified owner may finish only verified physical retirement of a fully framed unsealed old object, preserving every prior byte and its original writer identity. Policy must also accept all required predecessor and receipt-coverage evidence before opening the new writer. Copying a root does not authorize its writable opening; relocation follows [B1 promotion](79-d1c-restore-and-promotion.md).

Known after the barrier but not yet applied is neither abort nor ordinary Ready. On apply failure, fence and recover from validated evidence without losing authorization scope. Client transport timeout requires authorized Resolve of the old operation identity, not submission as a new operation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L25: literal candidate | Review context |
| Ownership | L27: literal candidate | Review context |
| Does not own | L20: literal candidate | Review context |
| Requirements | L24: literal candidate | Review context |
| Invariants | L20: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L20: literal candidate | Review context |
| Behaviour | L11: Four ordered protocols | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L20: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L25: literal candidate | Review context |
| Errors | L20: literal candidate | Review context |
| Recovery | L22: Recovery-specific decisions | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L26: literal candidate | Review context |
| Observability | L26: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L26: literal candidate | Review context |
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
| Failure/recovery | L23–32, Recovery-specific decisions; L25: 1. **Older manifest still calls a valid sealed file active.** This can arise after the old file was sealed but before slot publication. If the selected manifest points at that exact file and its terminal seal, prefix and predecessor validate, treat the file as sealed for recovery: replay verified logical units, never append after its seal. While fenced, build/select a verified successor before admitting writes; preserve old physical and logical proof. This is not arbitrary discovery of orphan su […] | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Applies only to the selected local synthetic G2-D1/D1C provider profile. No implementation, capability qualification, physical guarantee, new format field, or change to G1-V follows.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](89-d1c-safe-provider-and-fencing.md) · [64-store-bootstrap-and-authority-slots.md](64-store-bootstrap-and-authority-slots.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md).

**REQ-1E0017CA068635EE1680-R159-01.** A partial genesis MUST remain distinguishable from an empty provisioned root; readiness and reuse MUST NOT follow from cleanup attempts without validated current slot and namespace evidence.

**TEST-1E0017CA068635EE1680-R159-01 (NotRun; verifies REQ-1E0017CA068635EE1680-R159-01).** NotRun: Stop after creating Store.meta and generation-zero manifest but before verified slot publication. Restart must refuse ordinary new bootstrap and retain the existing names for diagnosis.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.
