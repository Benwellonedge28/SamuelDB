---
document_id: "SDB-DOC-FBC7FBC6C5FC541EF726"
title: "Terminal outcomes and candidate WAL decision registry"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/56-terminal-outcome-and-wal-decision-format"
contract_level: 3
design_path: "docs/implementation/56-terminal-outcome-and-wal-decision-format.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-FBC7FBC6C5FC541EF726-R159-01","REQ-FBC7FBC6C5FC541EF726-R160-01"]
test_ids: ["TEST-FBC7FBC6C5FC541EF726-R159-01","TEST-FBC7FBC6C5FC541EF726-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "b62417d522da7861c7210956e7e7eec7af6043eaf3c52a52e0c979b9983b8028"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "51b5c1993c588865d870a9c96e77aac459265cd3f22c78a3a797f4c63456a88f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-FBC7FBC6C5FC541EF726-R159-01","test":"TEST-FBC7FBC6C5FC541EF726-R159-01","status":"NotRun"},{"requirement":"REQ-FBC7FBC6C5FC541EF726-R160-01","test":"TEST-FBC7FBC6C5FC541EF726-R160-01","status":"NotRun"}]
---

# Terminal outcomes and candidate WAL decision registry

**Revision 052:** [Scoped design refinement](352-r052-transaction-decision-fences.md); applies only to the named first profiles.

**Revision 012 D1:** [exact ordered decision payloads](65-wal-payload-and-chain-encoding.md) and [checkpoint outcome/fence fields](66-manifest-and-checkpoint-payloads.md) narrow the candidate physical layout; terminal semantics below still govern.

**Revision 011 scoped to G2 local durable store.** Reconciles [local WAL](04-wal-and-local-commit.md), [format registry](20-format-and-wire-registries.md), and [durable abort evidence](master-subdesigns/M14-durable-abort-evidence.md). Candidate IDs below are for qualification; no existing byte compatibility promise. Only transaction owns a durable operation decision.

## Identity and decisions
Each accepted replayable operation binds authenticated tenant, operation kind, workflow/client identity, applicable server-issued retry window, scoped key and canonical request digest. Ordinary local TxHandle may exist without a replayable key; do not fabricate an external receipt when none was admitted. Unknown/expired remains unsafe to retry as new. Same admitted key/digest resolves original outcome; same key with different digest conflicts; an expired window never permits key reuse as first submission within that expired window. Scope and policy reauthorize lookups without disclosing another tenant's presence. Request ID in an in-process or transport session is not durable identity.
 
Allowed results: Committed(bytes of canonical receipt), DefinitelyAborted(scoped durable receipt when promised), NotAdmitted(proven refusal of the original call, not historical absence), UnknownOutcome/Expired, Denied. NotAdmitted can be returned synchronously **before** any accepted replay reservation/decision/effect and must not be inferred from a later record lookup with no proof. Resolve with a current authorized known key returns a durable known decision or UnknownOutcome; ordinary “not found” cannot authorize fresh execution. A committed operation never produces abort. No commit-dependent effect from an aborted operation.
 
## Physical decision proposal, deliberately negotiated
- Preserve F1 framing, CV1 values, F1 kind 0x0013 Commit and 0x0014 EndOfSegment. Propose **WAL required feature bit 1 (AbortEvidenceV1)** and WAL kind **0x0015 TxAbort** when that capability required; earlier versions without it reject at capability/open, not silently skip. This bit is WAL-specific and does not supersede P1’s existing encrypted-file bit 0. Verify format registry through candidate tests and approve version before publishing.
- Encode TxAbort payload fields in sequence using v1 bounded structural integers/little endian or length-prefixed CV1 where variable: transaction ID; scoped tenant ID; retry window epoch; operation-kind and opaque operation identity canonical CV1 sections; request digest; reason category registry (enum: validation/policy/conflict/cancel/budget); optional sanitized diagnostic reference; bound begin ordinal presence+ordinal. Record binds writer incarnation through enclosing authenticated or structural F1 scope. No plaintext revoked secrets, mutable SQL, partial application record or commit position in abort. It advances **physical ordinal only**. When a sealed WAL object contains only abort evidence and no commit markers, commit-interval metadata is explicitly empty (both position fields use the zero sentinel in the proposed F1 chain convention and the actual scanned object must contain no commit); it does not create an artificial committed coordinate. Physical ordinals and receipt retention still cover this file. A TxBegin link is required if prior durable begin for same attempt exists; a before-begin validation refusal can allocate durable outcome-only abort without synthesizing committed data. Abort does not require a successful WAL barrier before responding with a non-definitive error, but an irrevocable retry receipt requires confirmation that the abort was durably recorded.
- Hold coordinator's admission logic through durable decision. At most one terminal decision per operation identity/digest in the WAL and outcome snapshot (a retry returns same receipt, not a second effective decision). If persistence is uncertain, fence write authority and resolve by recovery; no response claiming definitely aborted. Discovering conflicting terminal evidence is Corrupt/Quarantine, not choosing whichever record had higher ordinal. Query/audit/outbox data become visible only with verified Commit; terminal-abort receipt may be looked up through its own authorized channel.
- Checkpoint and restore keep unexpired outcome receipts, expired-window fences, compatible format features and proof that retained coverage supports replay. No silent resetting an admitted key by clearing a memory cache or changing host configuration. Independent application side effects are never replayed by the WAL; durable intent publish/dispatch use separate contracts.
 
## Evidence
Fixture sequences: validation rejection with terminal abort; conflicting same key/different digest; cancellation before decision and after barrier; corrupt duplicate eventual decision; crash after physical abort append but before sync; stale client retry after re-open and after lease expiry. Compare receipt identity, committed frontier, exact state and intent count. Unsupported readers reject required-bit sample before writing. No implementation or runtime tests exist in this ZIP.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L10: literal candidate | Review context |
| Ownership | L17: literal candidate | Review context |
| Does not own | L10: literal candidate | Review context |
| Requirements | L12: literal candidate | Review context |
| Invariants | L10: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L12: literal candidate | Review context |
| Interfaces | L10: literal candidate | Review context |
| Behaviour | L15: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L16: literal candidate | Review context |
| Scalability | L16: literal candidate | Review context |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L12: literal candidate | Review context |
| Security | L10: literal candidate | Review context |
| Errors | L12: literal candidate | Review context |
| Recovery | L10: literal candidate | Review context |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L15: literal candidate | Review context |
| Observability | L20: Evidence | Review section |
| Testing | L20: Evidence | Review section |
| Acceptance criteria | L20: Evidence | Review section |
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
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Receipt promises and historical absence.

Controlling design references: [65-wal-payload-and-chain-encoding.md](65-wal-payload-and-chain-encoding.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md) · [89-d1c-safe-provider-and-fencing.md](89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-FBC7FBC6C5FC541EF726-R159-01.** Known durable result MUST require exact original scoped decision and qualified persistence; NotAdmitted is positive original-call pre-reservation proof only; absence, expiry and timeout MUST NOT permit fresh execution.

**TEST-FBC7FBC6C5FC541EF726-R159-01 (NotRun; verifies REQ-FBC7FBC6C5FC541EF726-R159-01).** NotRun: Compare proven first-call refusal, P03 readable but unbarriered Commit, and P04 verified but unpublished Commit; record distinct receipt/Ready decisions and unchanged original operation.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Amend mode3 standalone evidence into receipt semantics without altering earlier modes. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [65-wal-payload-and-chain-encoding.md](65-wal-payload-and-chain-encoding.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md) · [89-d1c-safe-provider-and-fencing.md](89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md) · [407-r065-d1c-catalog-receipt-reconciliation.md](407-r065-d1c-catalog-receipt-reconciliation.md).

**REQ-FBC7FBC6C5FC541EF726-R160-01.** Mode3 MUST classify reservation as physical allocation evidence, neither terminal nor committed state: no externally issued ID until scoped reachable barrier; reserve-only authorized retry unresolved. A committed or durable-aborted terminal still requires existing matching proof. Mode1/2 and G1-V effects and bytes MUST remain unchanged.

**TEST-FBC7FBC6C5FC541EF726-R160-01 (NotRun; verifies REQ-FBC7FBC6C5FC541EF726-R160-01).** NotRun: Use original D1C.1 scoped create twice after a verified reserve-only P04-equivalent boundary; no second reserve/receipt appears; existing old-mode fixture meaning unchanged.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
