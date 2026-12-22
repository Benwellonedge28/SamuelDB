---
document_id: "SDB-DOC-1BD4DD6B5BE53AEB1B89"
title: "SDL-SP1: exact local point and rectangle queries"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/145-sdl-sp1-spatial-query-profile"
contract_level: 3
design_path: "docs/implementation/145-sdl-sp1-spatial-query-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1BD4DD6B5BE53AEB1B89-R195-01"]
test_ids: ["TEST-1BD4DD6B5BE53AEB1B89-R195-01"]
referenced_requirement_ids: ["F41","F78","F83"]
prior_document_sha256: "930f0563ab8b42173c5bb40408cd942f2714e61456c6b7c73a9a4a58de53e347"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6bab9a17d641501835cb0544c6c3c8fefd4ce0be9f542519935810182ddde0cb"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-1BD4DD6B5BE53AEB1B89-R195-01","test":"TEST-1BD4DD6B5BE53AEB1B89-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
---

# SDL-SP1: exact local point and rectangle queries

**Revision 032 candidate · F41/F78/F83 · design only.** First SDL spatial profile: exact predicates over one authorized spatial collection in one immutable local snapshot. Requires a separately qualified spatial provider; D1C relational/KV, SDL-V1 vector search and SDL-G1 graph traversal do not imply it. This is planar geometry with explicit reference frames, not global geography, routing, generalized topology, device location acquisition or geocoding.

```text
read = FROM SPATIAL ident WHERE ident (INTERSECTS | CONTAINED_CLOSED) param
       [AND "(" bool_expr ")"] SELECT ident {"," ident} [LIMIT unsigned] [";"] EOF
```

Use SDL-0 lexical types and accounting. Field before predicate must be one declared typed geometry field; exactly one typed Rectangle parameter is required. Predicate-dependent rights are checked even if geometry is not projected. The optional residual uses only authorized scalar fields and SDL-0 predicates; no second spatial clause, downcasting, dynamic CRS name, external service lookups, transforms, spatial joins, wildcard or geometry-producing functions. The first profile projects scalar fields only; exposing typed geometry is a separately admitted value/transport path. Unique output field IDs, stable ascending typed primary key, exact EOF and explicit unsupported grammar. LIMIT 0 still binds all capability and rights before yielding no rows.

## Geometry and reference binding

| Accepted shape | Rule |
|---|---|
| Stored Point | Exact `(x,y)`, two present coordinates, declared planar space and axis order. |
| Stored Rectangle | Exact `(xmin,ymin,xmax,ymax)` in one space, strict min < max on each coordinate. Rectangle bounds are closed. |
| Query Rectangle | Same type/domain/order/unit/space version as descriptor, required nonempty intervals; bind before scan. |

Field may admit Point, Rectangle or a descriptor-version-pinned union of exactly those; qualified validation checks each live geometry. Initial shape field is required/non-null. Coordinates have one homogeneous exact Integer, Decimal or Rational domain; no floats, implicit promotion, coordinate swap, normalization/projection or longitude wrap. Descriptor identifies a declared Cartesian reference space, version, axis order and versioned units, not just a printable CRS name. Compatibility is exact match. Code-like coordinate space labels in examples are synthetic, not a claim of an authority-defined CRS.

Example: `FROM SPATIAL parcels WHERE footprint INTERSECTS $box SELECT id, label LIMIT 20`. Host supplies an exact planar rectangle with matching typed descriptor; no external map or location service is called. [OGC Simple Feature Access](https://www.ogc.org/standards/sfa/) is precedent for attaching reference systems to geometries; SDL-SP1 is a narrower native profile, not OGC conformance.

[Exact predicate rules](146-sdl-sp1-predicates-order-and-absence.md) govern touching edges and exact result semantics. [Index and CRS limits](147-sdl-sp1-index-and-coordinate-evidence.md) prohibit weakening exactness.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L20: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L10: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L10: literal candidate | Review context |
| Interfaces | L10: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L10: literal candidate | Review context |
| Errors | L10: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L10: literal candidate | Review context |
| Observability | L24: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L24: literal candidate | Review context |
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

SDL-SP1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun.

Controlling grammar production (existing edition, no new syntax):

read = FROM SPATIAL ident WHERE ident (INTERSECTS | CONTAINED_CLOSED) param
       [AND "(" bool_expr ")"] SELECT ident {"," ident} [LIMIT unsigned] [";"] EOF

Retain explicit INTERSECTS/CONTAINED_CLOSED tag, geometry field, typed rectangle reference, optional parenthesized scalar residual, ordered projection and cap. No second spatial clause, transform, implicit CRS, wildcard, join or geometry computation.

Exact default-off selector sdl-sp1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/spatial.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/spatial.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-language-api/Cargo.toml.contract.md) · [spatial.contract.md](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md) · [spatial.contract.md](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md).

**REQ-1BD4DD6B5BE53AEB1B89-R195-01.** Selected syntax-only cell MUST parse and lower the exact admitted grammar with preserved tags/spans, no execution authority and exact closed library roles.

**TEST-1BD4DD6B5BE53AEB1B89-R195-01 (NotRun; verifies REQ-1BD4DD6B5BE53AEB1B89-R195-01).** Governing profile-level acceptance: Positive parse FROM SPATIAL parcels WHERE footprint CONTAINED_CLOSED $box SELECT id LIMIT 0; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM SPATIAL parcels WHERE footprint INTERSECTS $box SELECT id,label LIMIT 20; negative FROM SPATIAL parcels WHERE footprint INTERSECTS $box AND footprint INTERSECTS $other SELECT id; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
