---
document_id: "SDB-DOC-3295D690B0A3B259A98E"
title: "SDL-T1: exact historical reads"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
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
requirement_ids: ["REQ-3295D690B0A3B259A98E-R195-01"]
test_ids: ["TEST-3295D690B0A3B259A98E-R195-01"]
referenced_requirement_ids: []
prior_document_sha256: "06309427ba9856f4c97ab35c57af77edd727d25ffda0e8ed4f9057a60b14b70f"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cab47dcc43ce6b684186f21bf284b1799e83dab06e905b01c083cf7b9a95f816"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-3295D690B0A3B259A98E-R195-01","test":"TEST-3295D690B0A3B259A98E-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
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


## Revision 195 — Candidate design closure

SDL-T1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun.

Controlling grammar production (existing edition, no new syntax):

historical_read = FROM ident AS OF target [WHERE bool_expr]
                  SELECT field {"," field} [ORDER BY ident [ASC]]
                  [LIMIT unsigned] [";"] EOF
target = BASE | COMMIT positive_canonical_unsigned | TERMINAL param

Retain BASE, positive canonical COMMIT position and TERMINAL named cursor reference as disjoint tags. Preserve projection, scalar predicate, optional explicit order and cap as syntax only. COMMIT 0, timestamp clause, raw offset, unqualified latest or write forbidden. No cursor verification or history lookup.

Exact default-off selector sdl-t1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/temporal.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/temporal.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-language-api/Cargo.toml.contract.md) · [temporal.contract.md](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md) · [temporal.contract.md](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md).

**REQ-3295D690B0A3B259A98E-R195-01.** Selected syntax-only cell MUST parse and lower the exact admitted grammar with preserved tags/spans, no execution authority and exact closed library roles.

**TEST-3295D690B0A3B259A98E-R195-01 (NotRun; verifies REQ-3295D690B0A3B259A98E-R195-01).** Governing profile-level acceptance: Positive parse FROM items AS OF TERMINAL $cut SELECT id; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM items AS OF COMMIT 2 SELECT id; negative FROM items AS OF COMMIT 0 SELECT id; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
