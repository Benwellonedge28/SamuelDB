---
document_id: "SDB-DOC-212967051C6F2384721B"
title: "Wire, streaming APIs, bindings and developer tools"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/10-wire-sdk-and-studio"
contract_level: 3
design_path: "docs/implementation/10-wire-sdk-and-studio.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "3dfb4c7cb5b6badd87777a13528ff7a390a4a4dd67aef327648eb7373175292c"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fc83367ab4f2f7c290bf84ae06368ab413c6b9c55e551e47c0aa310ae5240256"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Wire, streaming APIs, bindings and developer tools

**Revision 053:** [Scoped design refinement](359-r053-operator-depth-contract.md); applies only to the named candidate profiles.

**Revision 039:** [Candidate profile supplement](184-w1-capability-negotiation.md) narrows the initial gate without silently enabling previously unsupported capabilities.

> **Revision 009 — [Safe Rust only](52-safe-rust-and-contract-governance.md).** Use the same versioned exact typed wire/IPC surface as other clients; server issues logical session tokens and owns lifecycle. Never ship a native ABI or FFI bridge.

**Owners:** protocol/server/client/cli/extension API. **G3 first network:** TLS plus framed protocol in native Rust. Human-facing tools use same typed contracts, not direct-disk privilege.
 
SDB-W1 prefix: 4-byte ASCII SDB1; u8 major, u8 kind, u16 flags, u32 payload length, u64 in-session request/stream ID (network byte order); exact frame boundary. Initial kinds: 01 Hello, 02 Chosen, 03 Authenticate, 04 AuthResult, 10 Request, 11 Result, 12 Error, 20 StreamOpen, 21 StreamData, 22 StreamCredit, 23 StreamEnd, 24 Cancel, 30 ResolveOutcome; refuse unknown critical kind/mode. Use maps keyed by CV1 text with named schema fields; encode successes/errors as typed values and preserve exact tags. Hello names supported major/minor/features and frame limit; Chosen returns intersection and effective bounds. No mutation until authenticated, bound to authorized tenant and supported profile. Required supported flag cannot silently disappear mid-session; terminate stream or rebind with explicit capability change. Client-sent write supplies durable operation identity/window and request digest independent of assigned request ID.
 
Request includes operation kind, typed parameters, scope, deadline/credit, expected context and receipt reference when applicable. Start result with stable typed envelope. Credit expressed in bytes and batches; at most negotiated credit in flight, bounded queue, one terminal StreamEnd status; cancel stops runtime callers then returns terminal disposition and binds commit truth. On lost transport resolve using durable key; retries follow error advice. Optional REST adapter maps aborted conflicts to 409, unauthorized scope to policy-masked 401/403/404, too-large to 413, exhausted to 429 or 503 as cause, and unknown commit to 503 with opaque resolution token; do not treat response code alone as safe to repeat. REST uses tagged exact lexical strings for large numbers and versioned routes. HTTP idempotence does not replace database evidence; see [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110).
 
Embedded Rust uses typed blocking façade and streaming iterators, server can add async adapter. C interoperability uses typed W1/REST across a process boundary, with scoped session/receipt IDs and stable wire errors; there are no native linkage or raw-memory contracts. Python integer/decimal/rational adapter retains exact values; JS uses BigInt/tagged strings; Java BigInteger/BigDecimal and rational pair; Go big.Int/Rat and decimal tagged pair. There is no native FFI option. Review licenses and the Safe Rust dependency closure; external platform/client frameworks remain behind the protocol. Language-neutral CLI exposes open/profile, verify, schema plan, protected backup/restore preview, execute and outcome; return meaningful exit codes with redacted diagnostics. Studio, schema designer, query workbench and observability read authenticated API; show profile, precision and preview, explicit write scope and final receipt. Extension host negotiated in 16.
 
## Required tests
Truncated frames and oversized prefix reject before allocation. Reorder response IDs safely. Credit overrun, revoked midstream, expired tokens, duplicate requests and uncertainty. Cross-SDK load exact values >2^53, preserve scale, avoid cancellation double-free; CLI and Studio reflect same receipt and policy. TLS/remote identity approvals independent of library exists.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | L15: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L1: Wire, streaming APIs, bindings and developer tools | Review section |
| Behaviour | L15: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L11: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L11: literal candidate | Review context |
| Serialization | L1: Wire, streaming APIs, bindings and developer tools | Review section |
| Compatibility | L11: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | L17: Required tests | Review section |
| Acceptance criteria | L13: literal candidate | Review context |
| Traceability | L13: literal candidate | Review context |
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
