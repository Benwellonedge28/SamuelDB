---
document_id: "SDB-DOC-8AEBE59ED7073983D24B"
title: "Known commit read floor and preservation of original outcomes"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/353-r052-durable-client-compatibility"
contract_level: 3
design_path: "docs/implementation/353-r052-durable-client-compatibility.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8AEBE59ED7073983D24B-R166-01","REQ-8AEBE59ED7073983D24B-R195-01"]
test_ids: ["TEST-8AEBE59ED7073983D24B-R166-01","TEST-8AEBE59ED7073983D24B-R195-01"]
referenced_requirement_ids: ["F04","F12","F19","F25","F27","F61"]
prior_document_sha256: "a892039bf7633d3abf3105ad159bd3066a894a79eca21f226857d5044efe88bd"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "eea87d00856e45862382b41710fd676d88dda0679c28f99ff4efdc88825b8d2f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-8AEBE59ED7073983D24B-R166-01","test":"TEST-8AEBE59ED7073983D24B-R166-01","status":"NotRun"},{"requirement":"REQ-8AEBE59ED7073983D24B-R195-01","test":"TEST-8AEBE59ED7073983D24B-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# Known commit read floor and preservation of original outcomes

**Revision 056:** [Scoped design refinement](378-r056-replica-read-contract.md); applies only to the named candidate profiles.

**Revision 055:** [Scoped design refinement](371-r055-transfer-tool-contract.md); applies only to the named candidate profiles.

**Revision 052 candidate · F04/F12/F19/F25/F27/F61.** Refines [durable receipts](114-sdl-w1-durable-retry-and-receipts.md), [read isolation](master-subdesigns/M14-read-isolation-profiles.md), [migration/backup](11-backup-migration-ops.md) and [per-range import receipts](264-p088-import-replay-and-receipts.md). Adds no negotiated wire or storage format by itself.

## A verified receipt may be a read floor, not a new grant

Optional first local ReadAtLeast authorizes the new read and separately resolves authorized authentic committed receipt evidence. Translate exact verified commit position only within the same store incarnation and coordinate scheme. Capture snapshot at or above floor only when published manifest and reachable state establish it; raw WAL offset is insufficient. Bounded wait or explicit unavailable if lagging; never silently return older. An existing pinned transaction is not advanced, so return SnapshotTooOld. Abort, unknown/expired receipt or denied scope cannot supply floor. Fixture receipt at 18 with published cut 17 cannot succeed until 18 is verified and readable, while existing cut 17 keeps its view. A restored clone at 19 with distinct incarnation rejects the old request.

## Migration preserves provenance and retry exclusion

Seal exact source receipt coverage at the verified cut, keyed by origin incarnation, tenant, operation namespace, original key and digest. Retain original commit/abort identity with foreign-history provenance; a target lookup never relabels the outcome as target work. Reconcile origin receipt universe/covered windows and unresolved admitted operations independently of row counts. Unresolved items block unless original owner remains independently reachable and the target provably rejects duplicate admission. Publish authorized staged rows and sealed outcome coverage under the same migration authority decision. An omitted receipt is unavailable coverage, not abort or permission to repeat. Fixture lost reply at pre-fence 12 resolves original commit after cutover without target mutation; remove receipt while preserving all data rows and qualification must fail.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Ownership | L15: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L11: literal candidate | Review context |
| Scalability | L11: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L13: Migration preserves provenance and retry exclusion | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L11: literal candidate | Review context |
| Testing | L11: literal candidate | Review context |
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
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Rev166 design scope reconciliation only. An authorized mode-3 original-key Resolve MUST support lost acknowledgement without requiring the client to know the internal selected ObjectID or derived digest; read-only Resolve cannot reserve or retry a write. Existing byte assignments and activation are unchanged.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](56-terminal-outcome-and-wal-decision-format.md).

**REQ-8AEBE59ED7073983D24B-R166-01.** An authorized mode-3 original-key Resolve MUST support lost acknowledgement without requiring the client to know the internal selected ObjectID or derived digest; read-only Resolve cannot reserve or retry a write.

**TEST-8AEBE59ED7073983D24B-R166-01 (NotRun; verifies REQ-8AEBE59ED7073983D24B-R166-01).** Lose first response after a qualified reservation-only append; exact scoped key lookup returns unresolved and never reveals the allocated ID as committed or increases H.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 195 — Candidate design closure

### Proposed CLIENT-EXCHANGE0: Pure one-connection, one-exchange correlation, retry and exact foreign-page continuity model
Native fixed-size fixture state: explicit route request kind Direct/Remote, profile identity D32, target scope[16], endpoint label[16] not network address, connection generation u64, session epoch u64, next u64 correlation or Exhausted, zero or one pending exchange, Idle/CheckedOut/Quarantined/Closed. Route selector matches requested kind/profile and target exact fixture permitted candidate; no ambient discovery/fallback. One exchange only in this scoped cell, not a product concurrency limit. Checkout if Idle, current tuple complete, previous exchange drained and same scope/profile/generation; sets CheckedOut and lease nonreused generation token. Register correlation from Next, issue then checked increase or Exhausted (max can issue once). Pending contains fixture mutation identity (scope[16],key[16],digest D32,logical owner[16]), transport generation and ID, phase Prepared or HandedOff. Mark handoff only by exact fixture event. Complete response must match both generation+ID and pending; owner outcome marker may yield KnownDecision or Unknown; foreign/late callback unchanged. Disconnect Prepared => local no-dispatch candidate; HandedOff => retain original operation tuple Unknown, no replacement key; no live mutation. Quarantine returned connection with pending or uncertain drain, no reuse. Idle only confirmed current transport drain with no pending/unknown slot; operation resolution may remain external and cannot be synthesized by pooling. Exact durable resolution evidence must match original key/digest/owner/scope with current synthetic permission marker; terminal existing disposition not new submit. Same-key changed digest → conflict. Exposure separate: denied/expired resolution never fabricate abort or output private receipt.
Read-only foreign source fixture page model: source adapter identity, incarnation, exact pinned cut, projection D32, continuation expected ordinal u64 and complete marker. Each page matches full scope and expected ordinal, checked next; terminal EOF only with complete current matching final-page marker, otherwise Incomplete/Gap. No payload access, federation, source provider, authentication or actual cursor/pin. At terminal or gap return close-candidate not actual cleanup. O(1) fixed scalar per operation under live Resource work grant; no lists/heap or networking. Each step returns new candidate state or old unchanged; no pending completion mutates replacement generation.

### Selected roles and dependency closure
The proposed selector client-exchange0-reference is default off; exact selected client roles: lib.rs, client.rs, connection.rs, error.rs, pool.rs, transaction.rs, foreign_source.rs. Normal direct edges client→Resource and client→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 22 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun.

### Independent fixture acceptance
CE0-01 Direct profile L with available remote candidate R does not route network on local unavailability; remote explicit R qualifies fixture route only. CE0-02 checkout idle G7, issue ID=MAX once then Exhausted. Prepared cancellation returns local no-dispatch; after handoff disconnect retains K Unknown. Reopen G8 with new ID7, old G7/7 response ignored. CE0-03 return unconfirmed-drain connection with pending exchange -> Quarantined; later matching clean drain and no pending under current generation permits Idle, old-generation proof cannot. CE0-04 original K,digest D actor outcome matching scope permitted -> Known terminal candidate; D' conflicts; denied resolution remains nondisclosing and no new submit. CE0-05 foreign source C page ordinal0 then C+1 page1 -> Gap, no complete result; C page0 then exact final page1 with complete marker -> complete fixture boundary. No owner calls or sockets.

No authority is transferred by this model. A positive fixture output is a deterministic expected observation or candidate transition; actual owner permission, custody, publication or proof must be independently acquired in the broader profile, not constructed from supplied booleans or hashes. Applicability limited to this selected fixture graph. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [client.md](crates/client.md) · [Cargo.toml.contract.md](../../crates/samueldb-client/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-client/src/lib.contract.md) · [client.contract.md](../../crates/samueldb-client/src/client.contract.md) · [connection.contract.md](../../crates/samueldb-client/src/connection.contract.md) · [error.contract.md](../../crates/samueldb-client/src/error.contract.md) · [pool.contract.md](../../crates/samueldb-client/src/pool.contract.md) · [transaction.contract.md](../../crates/samueldb-client/src/transaction.contract.md) · [foreign_source.contract.md](../../crates/samueldb-client/src/foreign_source.contract.md) · [310-client-stream-and-telemetry-reconciliation.md](310-client-stream-and-telemetry-reconciliation.md) · [378-r056-replica-read-contract.md](378-r056-replica-read-contract.md) · [411-r069-sdk-recovery-journal.md](411-r069-sdk-recovery-journal.md) · [admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../crates/samueldb-error/src/error_code.contract.md).

**REQ-8AEBE59ED7073983D24B-R195-01.** CLIENT-EXCHANGE0 MUST implement precisely the selected bounded reference algorithm and preserve the separation from actual live authorities.

**TEST-8AEBE59ED7073983D24B-R195-01 (NotRun; verifies REQ-8AEBE59ED7073983D24B-R195-01).** CLIENT-EXCHANGE0: all independent fixture vectors defined above must match expected outputs and negative controls, with no forbidden owner/provider invocation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
