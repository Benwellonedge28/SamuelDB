---
document_id: "SDB-DOC-EB44DBFAB72D389776ED"
title: "SDL-T1 reference cases and planned files"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/119-sdl-t1-fixtures-and-paths"
contract_level: 3
design_path: "docs/implementation/119-sdl-t1-fixtures-and-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "4061b7a686bd39b1a72735f5cde334058caf587722416139dea3fb9b548e220e"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "354f2e08adab9115301ea1ac9a32f9c9956a0ae2eccb29868f8d4cf3bc3598f4"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-T1 reference cases and planned files

**Design only; no front end or database was run.** Reuse the trusted [H1 fixture](96-d1c-h1-fixtures-and-qualification.md), with B1 genesis, object 7 create items at commit 1, object 8 named abort at same data frontier, and object 9 Put at commit 2. Fixture role has current historical read permission for items and its projected fields. A SELECT does not include the scoped abort from the separate H1 history authority.

| Case | Selector/query over the approved archive | Expected result |
|---|---|---|
| T01 | FROM items AS OF BASE SELECT id | No items binding; position 0, epoch 0. |
| T02 | FROM items AS OF COMMIT 1 SELECT id, price | Empty typed relation; position 1, epoch 1, selector covers terminal 7:2. |
| T03 | FROM items AS OF TERMINAL $cut SELECT id, price; $cut points to abort 8:0 | Same empty rows and position 1, but exact coverage is 8:0. |
| T04 | FROM items AS OF COMMIT 2 SELECT id, price | [(9007199254740993, Decimal 12.3)] at position 2, epoch 1, exact coverage 9:2. |
| T05 | FROM items AS OF COMMIT 2 WHERE price = DEC "12.30" SELECT id | [9007199254740993]; exact normalization, no double rounding. |
| T06 | FROM items AS OF COMMIT 2 WHERE price IS NULL SELECT id | [] as a complete typed result. |
| T07 | FROM items AS OF COMMIT 2 SELECT id LIMIT 0 | [] after full current authorization and historical binding; no query-stage row scan. |
| T08 | Future bitemporal oracle only: valid [0,10) initially 12 at record 10; recorded 20 corrects valid [5,10) to 15 | At valid 4 / record 20 → 12; valid 5 / record 19 → 12; valid 5 / record 20 → 15; valid 10 / record 20 → no fact. |

## Negative and transition cases

| Case | Setup | Required behavior |
|---|---|---|
| TN01 | Use a raw source path, footer string or forged offset as TERMINAL | Refuse; typed cursor and a host-scoped trusted source are required. |
| TN02 | Reuse valid cursor under another extent, even when the earlier row bytes are identical | Source/cut mismatch rejects and does not move the read to the other history. |
| TN03 | AS OF COMMIT 3 against extents ending at 2; COMMIT equal to base on a later B1 | TargetNotCovered / require BASE for equal-to-base; no nearest history. |
| TN04 | AS OF TIMESTAMP, VALID AT, cross-store join or UPDATE against historical view | UnsupportedCapability; never current-time substitution or rebind to a writer. |
| TN05 | Archived permission allows read, current one denies or field no longer maps to same immutable ID | Non-disclosing refusal before data output; historical grant cannot revive access. |
| TN06 | Revoke permission after rows are buffered but before publication | No ordinary output, discard private buffer and release pins. |
| TN07 | Invalid extent member after selected cursor, expected authenticated content missing, or broken B1 anchor | Refuse verified view, even if earlier row data can be decoded in isolation. |
| TN08 | SELECT from items at a point before it was created | Missing historical binding, or nondisclosing refusal where needed. Never resolve against current catalogue. |
| TN09 | Exercise original typed read surface and SQL0 without historical opt-in | No behavior change; syntax is not silently recognized as a live-query alias. |
| TN10 | Budget/cancel during isolated restoration or comparison; repeat at original target with sufficient authorized budget | First returns no ordinary rows/effects; repeat deterministically sees the same typed cutoff. |

## Proposed source and companion paths

| Source path | Owner | Work |
|---|---|---|
| `crates/languages/samueldb-language-api/src/surface/temporal.rs` | language-api | [Sibling contract](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md). Carry an unbound historical selector union and typed cursor slot name; no archive paths, writer authority or guessed timestamps. |
| `crates/languages/samueldb-sdl/src/parser/temporal.rs` | sdl | [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md). Parse gated SDL-T1 AS OF BASE, COMMIT or TERMINAL forms, maintaining bounded spans and exact target numbers. |
| `crates/samueldb-query/src/execution/historical.rs` | query | [Sibling contract](../../crates/samueldb-query/src/execution/historical.contract.md). Bind SELECT against a sealed injected read-only history view. Preserve historical catalog/types, current authorization and exact authorized cutoff. |

Tests reuse [SDL conformance](../../tests/integration/sdl_conformance.contract.md), [backup restore](../../tests/integration/backup_restore.contract.md) and [authorization](../../tests/security/authorization.contract.md) suites. Validate immutable history input and exact data/cut evidence separately from frontend syntax. For the future bitemporal profile, require half-open endpoint checks, later corrections and coherent temporal scope before enabling any wall-clock syntax. No new crate, dependency on backup runtime or code implementation in this package.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L39: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L39: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L39: literal candidate | Review context |
| Behaviour | L39: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L39: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L39: literal candidate | Review context |
| Observability | L39: literal candidate | Review context |
| Testing | L3: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L31: Proposed source and companion paths | Review section |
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
