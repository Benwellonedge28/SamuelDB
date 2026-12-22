---
document_id: "SDB-DOC-933353D7150B253DA7C1"
title: "Client restart recovery before first mutation dispatch"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/411-r069-sdk-recovery-journal"
contract_level: 3
design_path: "docs/implementation/411-r069-sdk-recovery-journal.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-933353D7150B253DA7C1-480DB002B3"]
referenced_requirement_ids: []
prior_document_sha256: "365b2c4648145468ea0aeebe873ebb04cee9c15366ed30207f44cdc7dae9037b"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "348e5971260c803d0f9284417f2b055d106d90bfbfa90a2ecc14dbc37a5d7965"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-933353D7150B253DA7C1-480DB002B3"]}}
---

# Client restart recovery before first mutation dispatch

**Revision 069 · design-only candidate.** SDK-REC1 is an optional, qualified client journal profile supplementing [SDK-O1](196-sdk-opaque-operation-and-reconnect.md) and [durable receipts](114-sdl-w1-durable-retry-and-receipts.md). This does not add a server wire code, durable outcome authority or guarantee that the application consumed a result exactly once.

## Journal and transport ownership

A caller-owned protected journal, or equivalent qualified application transaction, owns one nonreusable recovery slot per original scope/key/digest and negotiated profile. Store only the opaque resolution reference, digest and protocol/retry-scope coordinates needed for Resolve, plus journal generation/state. Do not persist authentication credentials, raw request bodies, prepared runtime handles or result rows in this profile. Bind the opaque reference to intended endpoint authority and tenant, not a transport connection ID or current user selection. Journal attests latest complete slot and qualified persistence; a readable older record after torn append is insufficient. Owner or process fence controls slot writes; if client processes can share a journal, require qualified exclusive mutation/dispatch ownership, not the assumption that one process is alive.

| Durable local state | Live action and restart behavior |
|---|---|
| Armed | Exact recovery reference verified durable before any transfer to transport. On restart it proves no handoff only with complete latest-state and owner-fence evidence. It has no server-side admission meaning. |
| MayDispatch | Commit this before giving any request or retrying transport queue the ability to send. Only the exactly matching live submitter that acquired the state transition may hand off once; no automatic mutation on later restart. On recovery, Resolve even if no send took place. |
| TerminalObserved | Record only validated same-scope server terminal proof when currently permitted; a failed local cache update does not change the server disposition. The prior Resolve reference stays recoverable. |
| Forgotten | Explicit caller decision after verified delivery to the application or acknowledged historical uncertainty. Forgetting is not a server cancel, request key reuse or outcome-absence proof. |

Write transitions compare expected durable state, scope/digest and owner generation. A failed or uncertain barrier before transfer stops that live attempt even if subsequent inspection reveals MayDispatch; do not give over the request or assume it was sent. Reopen the original slot under qualification, then use its conservative recovery behavior. A torn/corrupt/latest-unverifiable journal stops mutation and exposes a local recovery-evidence error, not NotSent. A network retry framework must not receive an independently reusable mutation payload: only the authorized same-identity replay path may resubmit, and only if authority explicitly confirms eligibility and the caller provides identical canonical request. SDK-REC1 never reconstructs the payload from general application state.

## Resolve and application consumption

Reauthenticate and authorize lookup through a fresh connection; match original scope/key/digest and negotiated semantics. A different deployment answering the same address does not replace origin authority. At scope denial reveal no receipt presence. A lost result, expired replay window, unavailable lookup or unknown remains uncertain, not a reason to issue a new effect. A server terminal known to the live caller remains authoritative even when local caching fails. Local consumption of that terminal can repeat; applications needing exactly-once processing must atomically record consumption with their own governed side effects or make those effects idempotent. Transport ACK, disconnect and SDK handle release cannot forget a slot. Cleanup follows current custody/retention and must not turn unknown into absent.

## Acceptance and files

- Fault before durable Armed or while recording MayDispatch with lost sync reply: no transport handoff. Readable torn predecessor does not become known NotSent.
- Crash after confirmed MayDispatch but before enqueue: after restart no auto-Apply even if provider later proves it was never sent; require Resolve and original replay rules.
- Server commits, response arrives, and local TerminalObserved cache barrier fails: durable effect remains one, client restart resolves original result, no regenerated statement. Two clients racing the same slot grant one transport owner.
- [Transaction client](../../crates/samueldb-client/src/transaction.contract.md), [connection](../../crates/samueldb-client/src/connection.contract.md) and [process crash](../../tests/fault/process_crash.contract.md) carry admission, recovery and proof obligations. Server-side evidence is governed separately.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L5: Journal and transport ownership | Review section |
| Does not own | L16: literal candidate | Review context |
| Requirements | L16: literal candidate | Review context |
| Invariants | L16: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L5: Journal and transport ownership | Review section |
| Behaviour | L25: literal candidate | Review context |
| Integration | L7: literal candidate | Review context |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L16: literal candidate | Review context |
| Resource safety | L20: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L16: literal candidate | Review context |
| Recovery | L1: Client restart recovery before first mutation dispatch | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L16: literal candidate | Review context |
| Testing | L22: Acceptance and files | Review section |
| Acceptance criteria | L22: Acceptance and files | Review section |
| Traceability | L16: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-933353D7150B253DA7C1-480DB002B3 | 22 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–18, Journal and transport ownership; L8: A caller-owned protected journal, or equivalent qualified application transaction, owns one nonreusable recovery slot per original scope/key/digest and negotiated profile. Store only the opaque resolution reference, digest and protocol/retry-scope coordinates needed for Resolve, plus journal generation/state. Do not persist authentication credentials, raw request bodies, prepared runtime handles or result rows in this profile. Bind the opaque reference to intended endpoint authority and tenant,  […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–18, Journal and transport ownership; L8: A caller-owned protected journal, or equivalent qualified application transaction, owns one nonreusable recovery slot per original scope/key/digest and negotiated profile. Store only the opaque resolution reference, digest and protocol/retry-scope coordinates needed for Resolve, plus journal generation/state. Do not persist authentication credentials, raw request bodies, prepared runtime handles or result rows in this profile. Bind the opaque reference to intended endpoint authority and tenant,  […] | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L23–30, Acceptance and files; L25: - Fault before durable Armed or while recording MayDispatch with lost sync reply: no transport handoff. Readable torn predecessor does not become known NotSent.; existing IDs TEST-933353D7150B253DA7C1-480DB002B3 | Review applicability and completeness |

Open evidence-location review: requirements, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
