---
document_id: "SDB-DOC-545AEAF94FB4EC060332"
title: "SDL-W1: durable handoff and exact outcome resolution"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/114-sdl-w1-durable-retry-and-receipts"
contract_level: 3
design_path: "docs/implementation/114-sdl-w1-durable-retry-and-receipts.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-545AEAF94FB4EC060332-R166-01"]
test_ids: ["TEST-545AEAF94FB4EC060332-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "3751efdf70df8fcbf3f40ceec3cc38336776e7f6ec45c89ef98fb4c140306afd"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e06d9e7062750562b2d686c32d95a7c5fe8c2f4de221d4d6799824cfd138fabf"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-545AEAF94FB4EC060332-R166-01","test":"TEST-545AEAF94FB4EC060332-R166-01","status":"NotRun"}]
---

# SDL-W1: durable handoff and exact outcome resolution

**Revision 052:** [Scoped design refinement](353-r052-durable-client-compatibility.md); applies only to the named first profiles.

**Revision 024 proposal.** Scope is the optional local D1C adapter; it introduces neither a wire protocol nor a new request digest regime. G1-V still returns in-process Volatile results only. [D1C commit and retry](72-d1c-transaction-execution.md) and [terminal outcomes](56-terminal-outcome-and-wal-decision-format.md) control persistence truth.

## Why capture the reference before attempting Apply

The D1C request hash describes frozen normalized mutations with original versions, not arbitrary SDL text, abstract intent, or guard source. The same SDL text evaluated against different rows can yield a different digest and write set. A text retry, a text hash or an after-the-fact screenshot of a client timeout cannot prove the original outcome. The SDL adapter must not generate a fresh execution for a timed-out request.

| Call in the local host contract | Input/output | Safety rule |
|---|---|---|
| Prepare | Authorized profile, source and typed parameters → short-lived PreparedWrite + optional durable Resolve reference (scope, issued key and frozen effect digest) | Retain the single writer and pinned snapshot only within a bounded grant/deadline; do not present Prepare as user approval or terminal reservation. No terminal I/O. If the grant expires, discard all suggestions and release writer. |
| ApplyPrepared | Same scoped opaque single-use PreparedWrite, unchanged capability and epoch | Check token, scope, writer/fence and resource state before admission; consume the token once. Enforce the typed effect exactly, with no parsing or evaluation of new source. After possible terminal action, return known authorized result when supportable or UnknownOutcome with original Resolve reference. |
| Resolve | Existing scoped reference and digest under current authorization | Query authoritative terminal evidence, even after reopen. Return earlier commit/abort or Unknown/Expired as justified; no SQL or SDL evaluation and no implicit new attempt. |

A prepared token is runtime authority, private to an in-process host and bound to its held writer; the Resolve reference is not a transferable privilege and carries no row data. G1-V uses the same local preparation discipline but returns no durable Resolve reference and never queries disk. Reinforce current security scope for each Resolve to avoid exposing past operations.

## D1C-issued identity and uncertainty

- Use the existing D1C tenant, approved client, operation kind (`d1c.create` or `d1c.write`) and durable receipt window. For this first SDL adapter the trusted writer issues an opaque Bytes key as WriterID (16 octets) followed by a checked monotonic local u64 sequence in little endian. Sequence starts at 1 for this key namespace and never wraps. Reserve this key namespace for the adapter’s approved ClientID; other clients cannot mint it or present their own keys via SDL-W1. Admission requires existing provider proof that fresh WriterIDs are not reused, and allocator state lives for that writer incarnation. A restart obtains a fresh WriterID; if uniqueness is unproved, deny durable SDL writes. This is an allocation convention carried in existing CV1 Bytes, not a new disk field.
- Final native mutations use existing D1C request-digest domain and byte rules, including expected catalog epoch, original row versions and existing scope. Preserve the original offer in trusted host memory before Apply, and the original Resolve reference through the caller’s approved application mechanism if recovery across application restart is needed. Do not log raw parameters, plaintext rows or credentials. Digest binds the identity check of frozen effect under the admitted identity, not historical SDL source or the reason a guard passed.
- An Apply call proven refused before terminal reservation/admission follows existing pre-effect refusal; payload not yet submitted does not mean any superficially similar operation failed. If the key was possibly admitted and the marker/barrier is unknown, fence as needed and only resolve the original identity. Missing evidence does not grant permission to issue an equivalent new transaction. A returned known abort requires verified persisted terminal evidence when durable semantics are promised. A guard refusal during Prepare does not create that evidence.
- No checksum, frontend exception, language version, application network timeout or resource deadline can overturn an accepted durable decision. The coordinator keeps final publication and response ordering; the language adapter remaps them without changing meaning. Reference a historical restore only under historical receipt-coverage authority; never use it as permission to retry in the live store.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: literal candidate | Review context |
| Ownership | L17: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L21: literal candidate | Review context |
| Interfaces | L1: SDL-W1: durable handoff and exact outcome resolution | Review section |
| Behaviour | L22: literal candidate | Review context |
| Integration | L1: SDL-W1: durable handoff and exact outcome resolution | Review section |
| Concurrency | L17: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L24: literal candidate | Review context |
| Resource safety | L21: literal candidate | Review context |
| Security | L17: literal candidate | Review context |
| Errors | L23: literal candidate | Review context |
| Recovery | L9: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L24: literal candidate | Review context |
| Observability | L21: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L22: literal candidate | Review context |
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
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Scoped cross-owner design clarification only. Original revision text and byte assignments remain intact. No source, format, provider, graph or profile activation; applicable acceptance remains NotRun.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](56-terminal-outcome-and-wal-decision-format.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md).

**REQ-545AEAF94FB4EC060332-R166-01.** SDL-W1 host adaptation MUST use existing authorized original-key Resolve after lost initial response, preserve frozen request identity when known and never recreate a mode3 create merely to recover the internally assigned digest/ID.

**TEST-545AEAF94FB4EC060332-R166-01 (NotRun; verifies REQ-545AEAF94FB4EC060332-R166-01).** NotRun: A mode3 create reserved ID then dropped first response; authorized Resolve with known original key reports scope-safe Unknown, original burn remains, and host invokes no prepare or execute.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
