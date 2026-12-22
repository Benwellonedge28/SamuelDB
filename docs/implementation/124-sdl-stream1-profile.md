---
document_id: "SDB-DOC-EDD2AE37F457846114EC"
title: "SDL-STREAM1: local committed-change subscriptions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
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
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F34","F83"]
prior_document_sha256: "6d629ea8bbf4de24e0e5035d6952b5337cd3e9d75d0196fb3bcc95bc228ea4a7"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "63ff7b8920f918d3931fe4341630de2960b670a6dc9a67818c816f88cc82b853"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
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
