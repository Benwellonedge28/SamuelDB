---
document_id: "SDB-DOC-64DDA45D36E8F8F947AD"
title: "G2 restart, checkpoint, and readiness contract"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/57-restart-checkpoint-and-durability-evidence"
contract_level: 3
design_path: "docs/implementation/57-restart-checkpoint-and-durability-evidence.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-64DDA45D36E8F8F947AD-R159-01","REQ-64DDA45D36E8F8F947AD-R160-01"]
test_ids: ["TEST-64DDA45D36E8F8F947AD-R159-01","TEST-64DDA45D36E8F8F947AD-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "1d4c519f123ad0ad560e9d2b905ec59e5fa6fa145c380f004ccd3735594b10ed"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f7662554dda26cdbf05b36074e2139c4c6cd0053f31dc67ff178b84e75d3ccfa"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-64DDA45D36E8F8F947AD-R159-01","test":"TEST-64DDA45D36E8F8F947AD-R159-01","status":"NotRun"},{"requirement":"REQ-64DDA45D36E8F8F947AD-R160-01","test":"TEST-64DDA45D36E8F8F947AD-R160-01","status":"NotRun"}]
---

# G2 restart, checkpoint, and readiness contract

**Revision 050:** [Scoped design refinement](341-r050-operator-evidence-contract.md); this takes precedence for its named first profiles only.

**Revision 019:** [write and recovery order](90-d1c-genesis-rotation-and-ack.md) requires persistence proof for recovered readable active bytes and separates an interrupted rotation from a valid append target.
**Revision 011 candidate.** Applies to one qualified writer, F1 native store, A/B authority descriptors and checked file/directory publication. See [storage protocol](03-native-storage-protocol.md), [Rev002 crash matrix](../design/24-crash-recovery-matrix.md), and [durable outcome registry](56-terminal-outcome-and-wal-decision-format.md). SQLite [atomic commit documentation](https://www.sqlite.org/atomiccommit.html) is background for media assumptions, not proof for SamuelDB.
 
## Recovery inputs and authority selection
Inputs: known store identity/trusted directory, qualified provider capability evidence and actual lock/fence; at most two authority descriptors with generation/digest/store identity; immutable candidate manifests and ordered sealed/active log chain; trusted prior independent frontier when available; allowed formats/keys and resource/retention context. State machine: Closed → FenceRequired → ValidateAuthority → VerifyRequiredChain → RecoverUncommittedTail → ReapplyVerifiedDecisions → ConfirmEvidence → Ready or Quarantine/Unsupported. Only a verified writer may append. A consistent older descriptor may be used after a provably incomplete new publication **only** if it remains authoritative by provider evidence and all required log and independently known acknowledged edges are available; a higher valid descriptor referencing broken required data is not permission to silently roll back. Ambiguous authority, mismatched store, fork, stale fence, unknown mandatory bit, missing necessary log or contradictory decision → no read-write readiness. Offer authorized diagnostics and isolated verified restore later; never “repair” in place to become Ready.
 
## Three integrity classes
Sealed files and checkpoint-referenced records: strictly authenticate/validate schema, bytes, expected identity and required order; missing, truncated or corrupt fails closed. Active uncommitted tail: incomplete records can be discarded only after establishing a verified prefix and that no required decision or validated following record depends on those bytes. A full valid decision surviving without client response replays once; incomplete no-decision effects are not visible. Ambiguous active corruption: if bytes cannot be proven irrelevant (especially potentially acknowledged history), quarantine; never search arbitrary offsets for more magic bytes and replay a guessed suffix. A provided earlier receipt/frontier is corroborating evidence when authenticated and scoped. The system cannot prove no historical ACK vanished after a medium violates its qualified persistence contract; do not claim recovery beyond verified evidence or convert missing outcomes to false definite abort.
 
## Ordered checkpoint and disablement rules
Freeze version store + catalog + required outcome/index scopes at one frontier with snapshot readers and WAL pins. Write/canonicalize new immutable data and log positions, verify byte/digest/ownership, sync files, then stage manifest and sync/publish authority on qualified provider with directory/metadata barrier. Release old manifest and log only after a verified successor and min of recovery/backup/reader/CDC/replica/receipt retention references. If budget is exhausted, wait, pause optional jobs, return ResourceExhausted or fail safely; never silently discard pins. If host cannot give contract-grade persistence via Safe Rust, G2 durable flag is denied before opening. No read-ready result that silently bypasses verification. An authorized, isolated forensic tool is not ordinary read mode or promotion.
 
## Required proofs
Inject process kill, short write and sync error before/after decision and descriptor replacement; check complete old or new authorities, not torn mixture. Distinguish test platform assumptions from physical power-loss qualification. An acknowledged frontier must reappear on a qualified medium or cause an explicit integrity/unavailability alert with no ordinary ready state. Repeat replay twice; resulting logical roots and authorized outcome statuses match. Restore requires verified source chain with no missing eligible receipts, fresh writer identity and explicit promotion outside local replay. No side effects on external applications.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L8: Recovery inputs and authority selection | Review section |
| Does not own | L8: Recovery inputs and authority selection | Review section |
| Requirements | L14: Ordered checkpoint and disablement rules | Review section |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L12: literal candidate | Review context |
| Data model | L9: literal candidate | Review context |
| Interfaces | L12: literal candidate | Review context |
| Behaviour | L14: Ordered checkpoint and disablement rules | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | L15: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | L8: Recovery inputs and authority selection | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L18: literal candidate | Review context |
| Acceptance criteria | L12: literal candidate | Review context |
| Traceability | L9: literal candidate | Review context |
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
| Failure/recovery | L9–11, Recovery inputs and authority selection; L10: Inputs: known store identity/trusted directory, qualified provider capability evidence and actual lock/fence; at most two authority descriptors with generation/digest/store identity; immutable candidate manifests and ordered sealed/active log chain; trusted prior independent frontier when available; allowed formats/keys and resource/retention context. State machine: Closed → FenceRequired → ValidateAuthority → VerifyRequiredChain → RecoverUncommittedTail → ReapplyVerifiedDecisions → ConfirmEvide […] | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Readiness MUST remain unavailable if verified prefix evidence cannot also establish safe writer continuation; valid older authority may still require a verified successor. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [90-d1c-genesis-rotation-and-ack.md](90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-64DDA45D36E8F8F947AD-R159-01.** Readiness MUST remain unavailable if verified prefix evidence cannot also establish safe writer continuation; valid older authority may still require a verified successor.

**TEST-64DDA45D36E8F8F947AD-R159-01 (NotRun; verifies REQ-64DDA45D36E8F8F947AD-R159-01).** At P06 recover from an old manifest selecting valid sealed WAL; refuse append until qualified successor.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Recovery MUST prove continuity across selected snapshot and retained standalone reservation suffix before writer readiness. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-64DDA45D36E8F8F947AD-R160-01.** Recovery MUST prove continuity across selected snapshot and retained standalone reservation suffix before writer readiness.

**TEST-64DDA45D36E8F8F947AD-R160-01 (NotRun; verifies REQ-64DDA45D36E8F8F947AD-R160-01).** Checkpoint H=2, surviving qualified reserve 03 not yet checkpointed; replay sets H=3, next 04.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
