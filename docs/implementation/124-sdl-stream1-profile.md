---
document_id: "SDB-DOC-EDD2AE37F457846114EC"
title: "SDL-STREAM1: local committed-change subscriptions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/124-sdl-stream1-profile"
contract_level: 3
design_path: "docs/implementation/124-sdl-stream1-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EDD2AE37F457846114EC-R195-01"]
test_ids: ["TEST-EDD2AE37F457846114EC-R195-01"]
referenced_requirement_ids: ["F34","F83"]
prior_document_sha256: "6d629ea8bbf4de24e0e5035d6952b5337cd3e9d75d0196fb3bcc95bc228ea4a7"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "98fb3105eb453a4ef3eec9feb63b76d490ebc7eec32ba0a8bba16d2f0045319e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-EDD2AE37F457846114EC-R195-01","test":"TEST-EDD2AE37F457846114EC-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
---

# SDL-STREAM1: local committed-change subscriptions

**Revision 027 design candidate.** This is the first SDL streaming surface over [F34 change data capture](features/F34.md) and [F83 native SDL](features/F83.md). It requires a separately qualified D1C local durability path **and** a CDC source that can produce verified committed row effects and their exact before/after images. It does not imply CDC at G2 just because D1C storage is available. No network/webhook, durable restart resume, snapshot bootstrap, distributed delivery, event-time windows, writeback, uncommitted CDC, or exactly-once side effects.

## Admitted request

```text
subscribe = SUBSCRIBE ident [WHERE bool_expr] EMIT CHANGES [PROJECT ident {"," ident}]
            (FROM NOW | AFTER param) [";"] EOF
```

The source is one authorized typed relation in the implicit `main` namespace. Expressions and lexical exactness reuse SDL-0; the streaming keywords are reserved for this profile only. Projection is descriptor order when absent and explicit requested order when listed; duplicate field IDs reject. Subscriptions have no LIMIT, joins, historical query text, arbitrary file paths, network endpoints or user callbacks. The source descriptor remains fixed for the lease. Default projection does not mean silently omitting masked fields.

- **FROM NOW** means capture the authoritative published frontier under the CDC pin acquisition boundary. The stream visits eligible commits strictly after that captured frontier. No starting snapshot is emitted and existing rows are not reissued as inserts. Atomically pin the necessary source evidence or refuse; a poll of the latest file position followed by a later independent pin is not enough.
- **AFTER $cursor** means resume from a **trusted acknowledged** cursor for the same bound stream within the same engine incarnation and retained scope. Starting cursor may represent the FROM NOW base; it has no implied application effect. Unacknowledged delivery receipts are not resumable checkpoints. Pin expiry or lost history returns explicit ResnapshotRequired/Gap; never restart at NOW without a separate explicit start.
- Qualify the exact declared predicate, bound parameter values, projected fields, typed nullable states, source identity, scope and resource envelope before starting. No execution of arbitrary code inside filter. Access to a projected or filter field must hold in every relevant image. If a policy cannot provide authorized views of both old/new memberships and their permitted disclosure, refuse the profile. Do not mask an unknown predecessor into a false membership decision.
- This lease supports process-local acknowledgements and in-process reconnect only. Process exit invalidates cursor authority rather than silently widening scope or rewriting the start frontier. A durable resumable cursor, cross-writer relocation, authenticated wire serialization and snapshot-bootstrap handoff are later separately qualified capabilities.

The SDL frontend lowers a subscription request only; CDC owns committed evidence; stream owns credit and delivery; security owns authorization. A subscription has no write handle and never converts a provisional sync mutation or TxAbort to a data change. See [row transitions](125-sdl-stream1-change-semantics.md), [flow and cursor rules](126-sdl-stream1-credit-resume-and-gaps.md), and [fixtures and file plan](127-sdl-stream1-fixtures-and-paths.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: literal candidate | Review context |
| Ownership | L17: literal candidate | Review context |
| Does not own | L15: literal candidate | Review context |
| Requirements | L16: literal candidate | Review context |
| Invariants | L15: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L12: literal candidate | Review context |
| Interfaces | L19: literal candidate | Review context |
| Behaviour | L8: literal candidate | Review context |
| Integration | L17: literal candidate | Review context |
| Concurrency | L14: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L14: literal candidate | Review context |
| Security | L12: literal candidate | Review context |
| Errors | L12: literal candidate | Review context |
| Recovery | L15: literal candidate | Review context |
| Serialization | L17: literal candidate | Review context |
| Compatibility | L12: literal candidate | Review context |
| Observability | L14: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L16: literal candidate | Review context |
| Traceability | L12: literal candidate | Review context |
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


## Revision 195 — Candidate design closure

SDL-STREAM1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun.

Controlling grammar production (existing edition, no new syntax):

subscribe = SUBSCRIBE ident [WHERE bool_expr] EMIT CHANGES [PROJECT ident {"," ident}]
            (FROM NOW | AFTER param) [";"] EOF

Retain predicate, projection presence and exact NOW or AFTER param start. Neither cursor type nor acknowledged status is inferred from text; no start default or subscription launch. No unrelated endpoints, windows, writes, multi-statement or temporal syntax.

Exact default-off selector sdl-stream1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/subscription.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/subscription.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-language-api/Cargo.toml.contract.md) · [subscription.contract.md](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md) · [subscription.contract.md](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md).

**REQ-EDD2AE37F457846114EC-R195-01.** Selected syntax-only cell MUST parse and lower the exact admitted grammar with preserved tags/spans, no execution authority and exact closed library roles.

**TEST-EDD2AE37F457846114EC-R195-01 (NotRun; verifies REQ-EDD2AE37F457846114EC-R195-01).** Governing profile-level acceptance: Positive parse SUBSCRIBE items EMIT CHANGES AFTER $cursor; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example SUBSCRIBE items WHERE enabled EMIT CHANGES PROJECT id FROM NOW; negative SUBSCRIBE items EMIT CHANGES AFTER; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
