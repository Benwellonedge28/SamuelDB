---
document_id: "SDB-DOC-CD5F1362B2E845306468"
title: "Contract: crates/languages/samueldb-sdl/src/parser/media_search.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/media_search.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/media_search.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/media_search.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CD5F1362B2E845306468-R153-01","REQ-CD5F1362B2E845306468-R153-02"]
test_ids: ["TEST-CD5F1362B2E845306468-BED7DE933A","TEST-CD5F1362B2E845306468-F64E85B391","TEST-CD5F1362B2E845306468-R153-01","TEST-CD5F1362B2E845306468-R153-02"]
referenced_requirement_ids: []
prior_document_sha256: "8ac00919090e7675739bf657b3168eebe618a24d653261311c1bcc35b36a7225"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "aa158721c1495581ae87b3ac35e6ac73f72c107d34094486d48599211e0530dc"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-CD5F1362B2E845306468-F64E85B391"],"verification":["TEST-CD5F1362B2E845306468-F64E85B391"]}}
paired_requirement_tests: [{"requirement":"REQ-CD5F1362B2E845306468-R153-01","test":"TEST-CD5F1362B2E845306468-R153-01","status":"NotRun"},{"requirement":"REQ-CD5F1362B2E845306468-R153-02","test":"TEST-CD5F1362B2E845306468-R153-02","status":"NotRun"}]
---

# Contract: crates/languages/samueldb-sdl/src/parser/media_search.rs

**Proposed Safe Rust source, not implemented.** Owner: sdl. [Profile](../../../../../docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md) · [Response fence](../../../../../docs/implementation/166-mediaq1-policy-publication-and-compatibility.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Parse SDL-MEDIAQ1 to EOF under negotiated profile. Refuse no lanes, repeated lanes, automatic inference or unsupported selectors.

## Required acceptance
Require at least one lane, bind exact parameters, preserve profile independent of SQL.

## Explicit SDL registry and inert syntax (R079)

Capture search mode/metric selector and typed operands separately; reject duplicate selector clauses, no latest-wins. Do not guess text vs vector from values or silently approximate when requested profile is unavailable.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input SDL-MEDIAQ1 token stream; output ordered declared lane slots and TOP intent. Require at least one lane, preserve explicit TEXT and VECTOR roles without implicit conversion, and delegate numerical size and term checks to the binder. TOP 0 still has the same required lane syntax; no lanes with TOP 0 is not a valid empty result. A disabled lane cannot be treated as omitted at execution.

## Paired interface R092 · Q04

[Integration rule Q04](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q04) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md).

Q04 producer for language-api/surface/media_search. Preserve exact-current search source, query slots, explicit ranking role and projection ordering after full registered SDL-MEDIAQ1 grammar/EOF. Asset lineage/provider remains unknown at parse. Fixture: valid exact mode parses; unsupported approximate tail does not become a default exact query after discarding suffix.

## Implementation acceptance R097-LANGUAGE-25

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Parse SEARCH MEDIA archive TEXT MATCH $terms VECTOR NEAREST TO $query TOP 0 RETURN REVISIONS; assert both ordered lane roles and cap 0 in one inert request. Reverse the two clauses without changing anything else: assert exact grammar refusal, no fallback single lane and no inference.

## End-to-end schedule R100-Q06-1

[Implementation schedule Q06](../../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q06) · [Step 2](../../../../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#end-to-end-schedule-r100-q06-2) · [Step 3](../../../../../crates/samueldb-query/src/execution/media_search.contract.md#end-to-end-schedule-r100-q06-3). Documentary acceptance only; not executed.

Q06 role 1. Under independently enabled exact SDL-MEDIAQ1 parse only registered media query roles and exact result requirements to EOF, retaining modality order and target references. Control append unsupported approximation or second statement: whole syntax request refuses, no read cursor or candidate provider call.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use a fixture-owned exact SDL-MEDIAQ1 lane and result table matching the admitted source, checking lane order, parameter identity and REVISIONS as the output role. The media-search parser owner must retain separate refusal traces for an approximation suffix and a second statement. A recovered exact prefix, read cursor or candidate provider access blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Take the lexer façade's completed SDL-MEDIAQ1 tokens and selected exact-profile grant before recognizing lanes. Require at least one registered lane and retain parameter roles, order, TOP and REVISIONS at EOF; then forward inert syntax to the media-search surface. Unsupported approximation, repeated lane or incomplete suffix stops rather than omitting a lane or opening candidates.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A complete exact SDL-MEDIAQ1 request with admitted ordered lanes, TOP and REVISIONS can return inert syntax even at cap zero. Duplicated lanes, unsupported APPROXIMATE or a second statement refuse, not a partial lane query or an empty search result. Retire incomplete parse state without inspecting candidates; retry only with corrected source and separately selected matching scope/profile.

## Local profile reconciliation R121

[Controlling local design](../../../../../docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md) · [Per-file source and profile register](../../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Preserve at most one declared TEXT clause and one VECTOR clause in the grammar's order, with each operand's parameter identity intact. TOP 0 still requires at least one valid clause and exact EOF. The parser may not deduplicate terms, convert a Text argument to an embedding or recognize a disabled lane by dropping it from the produced request.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-MEDIAQ1 requires full registered exact text/vector lane and REVISIONS syntax evidence from the SDL owner, then separately qualified lineage, ranking and provider proof. An approximation suffix or duplicate lane silently omitted is a release blocker. Neither G1-V nor SDL-MEDIA1 enables media search; keep MEDIAQ1 disabled instead of allowing implicit inference or trying another search route.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use explicit SDL-MEDIAQ1 tokens, parse grant and exact EOF to produce inert TEXT/VECTOR lanes for language-api. Direct inference/runtime, decoder, index or provider dependencies may not obtain missing slots or calculate rank. If selected profile or full syntax is unavailable, refuse instead of dropping a lane; exact search evidence and current rights belong to shared binding.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Under SDL-MEDIAQ1 accept SEARCH MEDIA archive TEXT MATCH $terms VECTOR NEAREST TO $q TOP 0 RETURN REVISIONS as one inert two-lane request. Reverse lane order or append an approximation clause and demand whole-source refusal. Retain manifest of dispatched grammar, checked EOF, emitted inert lane order and zero model/candidate calls, distinct from any later authorized empty search.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L55: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R127 | Review section |
| Requirements | L19: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L13: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L13: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L25: literal candidate | Review context |
| Resource safety | L53: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R114 | Review section |
| Recovery | L51: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R123 | Review section |
| Observability | L39: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-CD5F1362B2E845306468-BED7DE933A | 39 | evidence_group |
| TEST-CD5F1362B2E845306468-F64E85B391 | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input SDL-MEDIAQ1 token stream; output ordered declared lane slots and TOP intent. Require at least one lane, preserve explicit TEXT and VECTOR roles without implicit conversion, and delegate numerical size and term checks to the binder. TOP 0 still has the same required lane syntax; no lanes with TOP 0 is not a valid empty result. A disabled lane cannot be treated as omitted at execution. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R127; L74: Use explicit SDL-MEDIAQ1 tokens, parse grant and exact EOF to produce inert TEXT/VECTOR lanes for language-api. Direct inference/runtime, decoder, index or provider dependencies may not obtain missing slots or calculate rank. If selected profile or full syntax is unavailable, refuse instead of dropping a lane; exact search evidence and current rights belong to shared binding.; existing IDs TEST-CD5F1362B2E845306468-F64E85B391 | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R114; L56: A complete exact SDL-MEDIAQ1 request with admitted ordered lanes, TOP and REVISIONS can return inert syntax even at cap zero. Duplicated lanes, unsupported APPROXIMATE or a second statement refuse, not a partial lane query or an empty search result. Retire incomplete parse state without inspecting candidates; retry only with corrected source and separately selected matching scope/profile. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R131; L80: Under SDL-MEDIAQ1 accept SEARCH MEDIA archive TEXT MATCH $terms VECTOR NEAREST TO $q TOP 0 RETURN REVISIONS as one inert two-lane request. Reverse lane order or append an approximation clause and demand whole-source refusal. Retain manifest of dispatched grammar, checked EOF, emitted inert lane order and zero model/candidate calls, distinct from any later authorized empty search.; existing IDs TEST-CD5F1362B2E845306468-F64E85B391 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Selected exact cross-modal search grammar and declared rank lane roles.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [164-sdl-mediaq1-exact-cross-modal-search.md](../../../../../docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md) · [166-mediaq1-policy-publication-and-compatibility.md](../../../../../docs/implementation/166-mediaq1-policy-publication-and-compatibility.md).

### Normative behaviour and paired acceptance

**REQ-CD5F1362B2E845306468-R153-01.** MUST require at least one explicitly declared rank lane with distinct selector clauses, rejecting duplicate declarations

**TEST-CD5F1362B2E845306468-R153-01 (NotRun; verifies REQ-CD5F1362B2E845306468-R153-01).** NotRun: parse a candidate containing repeated TEXT lane declaration and assert complete refusal without deduplicating it

**REQ-CD5F1362B2E845306468-R153-02.** MUST preserve explicit TEXT versus VECTOR operand syntax; never infer or downgrade search mode from lexical operand contents

**TEST-CD5F1362B2E845306468-R153-02 (NotRun; verifies REQ-CD5F1362B2E845306468-R153-02).** NotRun: use a text literal resembling vector notation where TEXT role is explicitly declared and assert parser retains role, no vector conversion

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
