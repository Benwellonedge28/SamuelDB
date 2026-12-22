---
document_id: "SDB-DOC-442E0CA997E0A18A352F"
title: "P058: SDL-FMT1 canonical layout"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/258-p058-canonical-sdl-formatter"
contract_level: 3
design_path: "docs/implementation/258-p058-canonical-sdl-formatter.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-442E0CA997E0A18A352F-R195-01"]
test_ids: ["TEST-442E0CA997E0A18A352F-R195-01"]
referenced_requirement_ids: ["F83","P058"]
prior_document_sha256: "8d9137432645965393a3079c77c5a451c896655a97d73a256c85d12db58c5c6e"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "90f69b9c6d6cfa8932607bde36245c3c9b282a98c397bf57ceb9e49908879ad5"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-442E0CA997E0A18A352F-R195-01","test":"TEST-442E0CA997E0A18A352F-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
---

# P058: SDL-FMT1 canonical layout

**F83 candidate.** Input UTF-8 text, explicit grammar/formatter edition and budget; output formatted source plus stable token-span mapping, or diagnostics without edit. Parse with qualified SDL frontend. Format via versioned layout rules: spaces (two per nesting level), LF between logical lines, trailing newline, no structural reorder. Preserve exact literal lexemes/scales, identifier quoting, Unicode code points, comment text/anchors, parentheses and statement order. Comments attach to preceding/following concrete token by registered grammar whitespace rules; ambiguous attachment refuses rather than moving or dropping content. Formatter never consults catalog, rewrites semantics or activates anything.

Independently reparse output; compare structurally equivalent AST, token meaning, exact retained lexemes and comment order/anchors. A changed parse, stale grammar or unsupported syntax refuses. Bound input/nesting/output/work and check cancellation before result. Produce edits only for exact original source version, never apply edits implicitly.

Fixtures: byte-idempotence, arithmetic precedence and nested call AST parity, 1.2300 scale and escaped identifier preservation, ambiguous comment refusal and malformed input with no altered source.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L3: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L3: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | L5: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L3: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L3: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L5: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L5: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L3: literal candidate | Review context |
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

SDL-FMT1-Q0-syntax: A positive, scoped formatter over the already specified SDL-Q0 single-read grammar only. Select existing SDL lib + original nine source roles and formatter.rs; neutral lib original six roles; no extra dependency or target. Parse complete source once before formatting. For this no-comments/no-script grammar, place exactly one U+0020 between consecutive lexical tokens except a comma or terminal semicolon attaches to preceding token; opening parenthesis followed without space and closing parenthesis attached to preceding token; preserve every token exact original bytes including quoted literals/backticks and punctuation, and add one terminal LF. Preserve whether terminal semicolon was present. No comments, other profile, grammar recovery or source mutation. For deterministic span mapping record each token original and formatted UTF-8 byte half-open spans, in lexical order; synthetic whitespace has no original span. Check output capacity before writing each token/space; stage complete output, reparse under same Q0 grammar, compare ordered token kinds/exact token bytes and AST semantic structure excluding source positions, then return complete output and map only after budget/cancel check. If lexical token boundaries change, fail rather than add posthoc semantics. Byte-idempotence by deterministic rule; formatter never opens a database or executes AST.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [formatter.contract.md](../../crates/languages/samueldb-sdl/src/formatter.contract.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md).

**REQ-442E0CA997E0A18A352F-R195-01.** Formatter MUST preserve every lexical token, exact grammar and complete mapped output, with deterministic idempotent layout and no effects.

**TEST-442E0CA997E0A18A352F-R195-01 (NotRun; verifies REQ-442E0CA997E0A18A352F-R195-01).** Governing profile-level acceptance: Independent fixture FROM   items SELECT id , label ; followed by CRLF formats FROM items SELECT id, label; followed by one LF; second format byte-identical; exact literal DEC "12.30" and quoted identifier preserve bytes and map. Malformed/comment input no output. Reparse original and formatted complete AST under same edition; no provider. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
