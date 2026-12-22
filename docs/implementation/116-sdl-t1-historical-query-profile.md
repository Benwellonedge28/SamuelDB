---
document_id: "SDB-DOC-3295D690B0A3B259A98E"
title: "SDL-T1: exact historical reads"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/116-sdl-t1-historical-query-profile"
contract_level: 3
design_path: "docs/implementation/116-sdl-t1-historical-query-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "06309427ba9856f4c97ab35c57af77edd727d25ffda0e8ed4f9057a60b14b70f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5e320a294735ce65adb1c8e995cc2d07b41eab0cc96c970a9eaf45eb3db64fd4"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-T1: exact historical reads

**Revision 025 design candidate.** SDL-T1 is an opt-in read-only extension of [SDL-0](106-sdl0-grammar-and-type-rules.md) over verified [B1](76-d1c-backup-cut-and-publication.md) and optionally [H1](93-d1c-h1-archive-coverage.md) synthetic local archives. It is native SDL, not SQL temporal syntax, not a claim that a volatile or durable instance automatically provides history. The typed catalog and values remain authoritative; no new on-disk data format or store authority.

## Initial grammar

```text
historical_read = FROM ident AS OF target [WHERE bool_expr]
                  SELECT field {"," field} [ORDER BY ident [ASC]]
                  [LIMIT unsigned] [";"] EOF
target = BASE | COMMIT positive_canonical_unsigned | TERMINAL param
```

All non-target tokens and semantics are from SDL-0. Pin the declared historical profile; AS, OF, BASE, COMMIT and TERMINAL are reserved for that profile, not silently in prior editions. Commit number is ASCII digits with no leading zero, strictly positive, bounded by the existing u64 D1C position and current resource grant. It is a position in the **host-selected history**, not globally unique, not a wall clock. TERMINAL requires a trusted typed opaque cursor bound to the exact validated H1 extent, not a raw string, direct byte offset or filename. This parameter has a special target-slot type, not an ordinary value parameter; the same parameter name cannot serve both purposes.

| Selected target | Exact mapping to existing restore authority |
|---|---|
| `AS OF BASE` | [BaseCheckpoint](95-d1c-h1-exact-target-restore.md) with the named verified B1. Include its actual receipt coverage, no optional fast forward. |
| `AS OF COMMIT 2` | `CommitThrough(2)`: include the unique verified commit at that position strictly after base, do not include later aborts at the same data frontier. Equal to base position requires BASE; before base or beyond verified coverage is a refusal. |
| `AS OF TERMINAL $cut` | `TerminalThrough(cursor)` on a qualified Commit or TxAbort, footer/scope/ordinal checked by history authority. An abort advances verified temporal coverage but not row state position. |

Example: `FROM items AS OF COMMIT 2 WHERE price = DEC "12.3" SELECT id, price`. The host supplies the authorized repository/archive context separately. No grammar may specify a path, URL, raw manifest digest as trust, or request a hidden audit record. B1/H1 are physical historical inputs; AP1 is logical interoperability and not accepted as a history cursor. SDL-W1 cannot attach a historical read handle to writes. No AS OF TIMESTAMP, valid-time range, arbitrary historic joins, updates, promotion, network retrieval, or automatic fallback to latest or nearest available cut. The [temporal evolution design](118-sdl-bitemporal-and-clock-boundary.md) describes these outside the initial capability.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L14: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L22: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L14: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L14: literal candidate | Review context |
| Security | L22: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L14: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
