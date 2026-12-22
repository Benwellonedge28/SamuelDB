---
document_id: "SDB-DOC-AD34A082B55BB728E2B7"
title: "SDL-MEDIAQ1: scoped cross-modal search"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/164-sdl-mediaq1-exact-cross-modal-search"
contract_level: 3
design_path: "docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AD34A082B55BB728E2B7-R195-01"]
test_ids: ["TEST-AD34A082B55BB728E2B7-R195-01"]
referenced_requirement_ids: ["F83","F84"]
prior_document_sha256: "fd2eb8655d1994a04dcbf38881b621e797fef4957bbaa059f3d3bf1c05902538"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f93bac8342f785cfab10712b641a5ab98cb0b071f300c713c004bfffd320f7d1"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-AD34A082B55BB728E2B7-R195-01","test":"TEST-AD34A082B55BB728E2B7-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
---

# SDL-MEDIAQ1: scoped cross-modal search

**Proposed exact, local, read-only F84/F83 profile.** Search across document, image, audio or video revisions in a registered media collection. A text lane searches already published OCR, transcript or curator text; a vector lane compares separately supplied typed embeddings in a registered shared space. Either can be used separately. No model calls, automatic captions or decoders, cross-tenant candidate sets, historical implicit latest, joins, generated summaries, approximate ranking or remote queries. A collection may contain heterogeneous media even when only the text lane is enabled.

## Syntax and bind

```text
search = SEARCH MEDIA ident [TEXT MATCH param] [VECTOR NEAREST TO param]
         TOP unsigned RETURN REVISIONS [";"] EOF
```

At least one lane is mandatory. Use SDL-0 tokens, typed named parameters and versioned capability negotiation. The text parameter is a typed finite list of nonempty valid Unicode scalar sequences, admitted under byte, scalar and term budget. Repeated identical terms reject rather than gaining weight. Comparison is literal scalar sequence matching, case-sensitive, without tokenization, normalization or language inference. The vector parameter is a fully typed SDL-V1 vector bound to exactly one named embedding-space descriptor; same dimensions alone are insufficient. The vector descriptor declares valid query and asset modalities and exact component/metric/axis semantics. An undeclared modality or space, even of equal dimension, cannot influence results. No implicit conversion or command in a parameter. Unknown typed profile or lane rejects; no silent fallback. TOP 0 performs ordinary capability, parameter, policy and snapshot binding before returning an empty envelope.

A transactionally registered collection descriptor pins member relation, logical result keys, supported modality set, text slot/version and explicit review eligibility, vector slot and exact comparison space, allowed lane combinations, and current policy refs. MEMBER is an explicit immutable (asset, revision) pair; this query never chases a mutable latest pointer. Collection membership is unique per pair at a snapshot. Each member has at most one result representation per requested lane slot at a snapshot. A missing slot does not fall back to another version, a sibling revision or raw bytes. A corrupt duplicate slot is an error only when the relevant member and lane metadata are authorized. Membership and typed slot references publish through existing catalog and transaction ownership; uncommitted jobs and unreviewed results outside the selected review policy are not eligible.

Result is a bounded typed ordered list of authorized (AssetID, RevisionID) pairs. No raw match text, match count, modality label, rank explanation, score, annotation, embedding, asset properties or coverage data is returned. The result order itself is a disclosure: the caller needs explicit rank-use grants for the selected lanes even if no score is projected. Original media read remains a separate SDL-MEDIA1 operation. A matching text segment is not proof that an original image depicted, or an audio clip contained, the phrase.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: SDL-MEDIAQ1: scoped cross-modal search | Review section |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L12: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L14: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L9: literal candidate | Review context |
| Integration | L16: literal candidate | Review context |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L12: literal candidate | Review context |
| Security | L14: literal candidate | Review context |
| Errors | L12: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | L12: literal candidate | Review context |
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

SDL-MEDIAQ1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun.

Controlling grammar production (existing edition, no new syntax):

search = SEARCH MEDIA ident [TEXT MATCH param] [VECTOR NEAREST TO param]
         TOP unsigned RETURN REVISIONS [";"] EOF

Retain exact collection, canonical text-before-vector lane occurrence sequence and each distinct parameter slot, exact TOP and RETURN REVISIONS. At least one lane, no repeated lanes, auto-inference, unsupported selector, cross-scope source or approximate mode. Lane semantics and fusion remain downstream.

Exact default-off selector sdl-mediaq1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/media_search.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/media_search.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-language-api/Cargo.toml.contract.md) · [media_search.contract.md](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md) · [media_search.contract.md](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md).

**REQ-AD34A082B55BB728E2B7-R195-01.** Selected syntax-only cell MUST parse and lower the exact admitted grammar with preserved tags/spans, no execution authority and exact closed library roles.

**TEST-AD34A082B55BB728E2B7-R195-01 (NotRun; verifies REQ-AD34A082B55BB728E2B7-R195-01).** Governing profile-level acceptance: Positive parse SEARCH MEDIA corpus VECTOR NEAREST TO $q TOP 0 RETURN REVISIONS; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example SEARCH MEDIA corpus TEXT MATCH $text VECTOR NEAREST TO $vector TOP 2 RETURN REVISIONS; negative SEARCH MEDIA corpus TOP 2 RETURN REVISIONS; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
