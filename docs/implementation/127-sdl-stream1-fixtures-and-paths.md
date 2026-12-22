---
document_id: "SDB-DOC-36069938C8995DF8278B"
title: "SDL-STREAM1 fixture, acceptance and planned files"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/127-sdl-stream1-fixtures-and-paths"
contract_level: 3
design_path: "docs/implementation/127-sdl-stream1-fixtures-and-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "504c0c2183dd106ec74ca2caeacb73a7547d6a99687b0488f2ea92f76cf52a3e"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bb0ae3273655058f76f213df43fa05c1b9b95c44fd906f7dea6aae972aa1fdca"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-STREAM1 fixture, acceptance and planned files

**Design reference only.** Seed a synthetic D1C graph-free relation items (Integer PK, nullable Decimal price, Text note) and a qualified CDC test view. Start from verified position 2 under one granted policy/descriptor epoch. Test with `SUBSCRIBE items WHERE price >= DEC "12" EMIT CHANGES PROJECT id, price FROM NOW`. Make journal frames only from known committed mutations; state below is logical, not hardware output.

| Fixture | Logical change | Expected subscriber observation |
|---|---|---|
| Commit 3 | None → (1, Fraction(123, 10), 'x') | Enter — → (1, 12.3) |
| Commit 4 | (1, Fraction(123, 10), 'x') → (1, Fraction(123, 10), 'edited') | Update (1, 12.3) → (1, 12.3) |
| Commit 5 | (1, Fraction(123, 10), 'edited') → (1, None, 'x') | Exit (1, 12.3) → — |
| Commit 6 | None → (2, Fraction(1199, 100), 'x') | no public batch |
| Abort after 6 | rejected mutation; frontier remains at 6 | no public batch |
| Commit 7 | (1, None, 'x') → (1, Fraction(13, 1), 'x'); (2, Fraction(1199, 100), 'x') → (2, Fraction(14, 1), 'x') | Enter — → (1, 13); Enter — → (2, 14) |
| Commit 8 | (1, Fraction(13, 1), 'x') → None; (2, Fraction(14, 1), 'x') → (2, Fraction(14, 1), 'x') | Exit (1, 13) → —; Update (2, 14) → (2, 14) |

For visible batches, retain their original logical identity across redelivery; do not equate it to the session’s receipt token. Each delivery attempt has its own scoped issuance/fence and credit use. Prices shown are normalized exact values, no stored display scale.

## Fault and scope exercises

| Case | Setup | Required result |
|---|---|---|
| SN01 | Transaction aborts after tentative row changes; write has uncertain outcome | Neither tentative change nor abort receipt is a data batch; a later verified commit may produce exactly the logical batch under normal redelivery rules. |
| SN02 | Lose acknowledgement after delivering a two-event batch | Reconnect after last authoritative acknowledged cursor; if old ACK had advanced within the live lease, use issued checkpoint via authorized state lookup, else entire batch may repeat. No partial replay. |
| SN03 | Consumer ACKs a guessed higher frontier or foreign receipt | Refuse without moving cursor, pin or scope. |
| SN04 | Enough bytes but zero batch credit, or enough batches but too few bytes | Pause with no consumed credit and no partial data. |
| SN05 | A single transaction’s authorized output exceeds profile ceiling | Explicit resource/batch-size terminal failure; no splitting atomic unit, no silently skipped batch. |
| SN06 | Requested filter differs from cursor, object name is reused, or authorization/descriptor changes | Refuse/stale+new explicit start, never implicitly use previous filter or permission. |
| SN07 | Preimage retired or its scope cannot be proved | Explicit continuity/resource gap; do not fabricate Enter, Exit or “nothing changed.” |
| SN08 | Lease expires, floor passes acknowledged cut, or engine restarts | Explicit ResnapshotRequired or restart-resume unsupported, not auto NOW or synthesized backlog. |
| SN09 | An unprojected predicate field or predecessor image is denied | Binding or completeness failure; no empty successful result conditioned on private fields. |
| SN10 | Revoke authorized access after buffering but before delivering | No batch publication. Terminal reason redacted as appropriate; old receipts do not grant permission. |
| SN11 | Consumer records an external effect and ack response is lost | A duplicate batch may repeat. An ACK verifies receipt progression inside this lease, not external exactly-once behavior. |

## Proposed source paths

| Source path | Owner | Work |
|---|---|---|
| `crates/languages/samueldb-language-api/src/surface/subscription.rs` | language-api | [Sibling contract](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md). Carry an unbound subscription shape with projected fields, exact predicate and explicit start variant. No cursor trust or runtime dispatch in this crate. |
| `crates/languages/samueldb-sdl/src/parser/subscription.rs` | sdl | [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md). Parse opted-in SUBSCRIBE grammar to EOF under bounded spans and depth. No evaluating filters, issuing cursor or reading WAL in parser. |
| `crates/samueldb-query/src/execution/subscription_filter.rs` | query | [Sibling contract](../../crates/samueldb-query/src/execution/subscription_filter.contract.md). Bind and evaluate authorized predicate for before and after images, then project membership transitions. Use scope-safe exact values; CDC and stream own evidence and delivery. |

Use existing [SDL conformance](../../tests/integration/sdl_conformance.contract.md), [scope tests](../../tests/security/authorization.contract.md) and [transaction atomicity](../../tests/integration/transaction_atomicity.contract.md). Compare independent expected membership, credits, ACK frontier and retained evidence. Repeat failure cases against synthetic source, then separately qualify D1C + CDC with real provider evidence and exact typed predecessor reconstruction. No new crate; no implementation or wire fields.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: Fault and scope exercises | Review section |
| Ownership | L15: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | L3: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L41: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L41: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L15: literal candidate | Review context |
| Testing | L1: SDL-STREAM1 fixture, acceptance and planned files | Review section |
| Acceptance criteria | L1: SDL-STREAM1 fixture, acceptance and planned files | Review section |
| Traceability | L33: Proposed source paths | Review section |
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
| Acceptance evidence | L2–17, SDL-STREAM1 fixture, acceptance and planned files; L4: **Design reference only.** Seed a synthetic D1C graph-free relation items (Integer PK, nullable Decimal price, Text note) and a qualified CDC test view. Start from verified position 2 under one granted policy/descriptor epoch. Test with `SUBSCRIBE items WHERE price >= DEC "12" EMIT CHANGES PROJECT id, price FROM NOW`. Make journal frames only from known committed mutations; state below is logical, not hardware output. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
