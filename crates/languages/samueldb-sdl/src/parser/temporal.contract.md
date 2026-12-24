---
document_id: "SDB-DOC-DC1930577E7CFADB8DC5"
title: "Contract: crates/languages/samueldb-sdl/src/parser/temporal.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/temporal.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/temporal.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/temporal.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DC1930577E7CFADB8DC5-R153-01","REQ-DC1930577E7CFADB8DC5-R153-02","REQ-DC1930577E7CFADB8DC5-R193-01","REQ-DC1930577E7CFADB8DC5-R195-01","REQ-DC1930577E7CFADB8DC5-R196-01","REQ-DC1930577E7CFADB8DC5-R236-01"]
test_ids: ["TEST-DC1930577E7CFADB8DC5-F7A86C685F","TEST-DC1930577E7CFADB8DC5-1F73B83A05","TEST-DC1930577E7CFADB8DC5-9CE2CBE0A0","TEST-DC1930577E7CFADB8DC5-R153-01","TEST-DC1930577E7CFADB8DC5-R153-02","TEST-DC1930577E7CFADB8DC5-R193-01","TEST-DC1930577E7CFADB8DC5-R195-01","TEST-DC1930577E7CFADB8DC5-R196-01","TEST-DC1930577E7CFADB8DC5-R236-01"]
referenced_requirement_ids: []
prior_document_sha256: "e846649f290ca0e2e38d24f2fd828cb1222beb7b19fa2ba1d711d260b3f85bc6"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "aad0246cc1791b45209a5a822949c1260d6c22e74209669357bfeaf673df2fe4"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-DC1930577E7CFADB8DC5-9CE2CBE0A0"],"verification":["TEST-DC1930577E7CFADB8DC5-9CE2CBE0A0"]}}
paired_requirement_tests: [{"requirement":"REQ-DC1930577E7CFADB8DC5-R153-01","test":"TEST-DC1930577E7CFADB8DC5-R153-01","status":"NotRun"},{"requirement":"REQ-DC1930577E7CFADB8DC5-R153-02","test":"TEST-DC1930577E7CFADB8DC5-R153-02","status":"NotRun"},{"requirement":"REQ-DC1930577E7CFADB8DC5-R193-01","test":"TEST-DC1930577E7CFADB8DC5-R193-01","status":"NotRun"},{"requirement":"REQ-DC1930577E7CFADB8DC5-R195-01","test":"TEST-DC1930577E7CFADB8DC5-R195-01","status":"NotRun"},{"requirement":"REQ-DC1930577E7CFADB8DC5-R196-01","test":"TEST-DC1930577E7CFADB8DC5-R196-01","status":"NotRun"},{"requirement":"REQ-DC1930577E7CFADB8DC5-R236-01","test":"TEST-DC1930577E7CFADB8DC5-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"T1 sealed history binding and selected parser"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-T1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-sdl/src/parser/temporal.rs

**Proposed Safe Rust source; design only.** Owner: sdl. [SDL-T1 profile](../../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Parse gated SDL-T1 AS OF BASE, COMMIT or TERMINAL forms, maintaining bounded spans and exact target numbers.

## Acceptance
Unsupported timestamp or temporal clauses refuse without running a live SELECT prefix.

## Endpoint-version temporal range joins (R073)

Preserve valid-time half-open endpoints and recorded-cut selectors as distinct syntax/AST roles. Admit exact version and handle through binder/authority rather than parser-derived wall-time defaults. This contract assigns no new keyword to unsupported dialect editions.

## Explicit SDL registry and inert syntax (R079)

Separate recorded-time selector and valid-time selector; reject duplicate AS OF before snapshot admission. Untyped offset or unstable clock text cannot confer temporal authority.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input SDL-T1 tokens and recognized target-role map; output BASE, explicit positive canonical COMMIT position or dedicated TERMINAL slot. Record target position without byte-offset interpretation and check syntax before requesting verified history. COMMIT 1 and COMMIT 01 have different admission verdicts; TERMINAL literal string is not an opaque target parameter. Do not fall back to current read when history is unavailable.

## Paired interface R090 · C02

[Integration rule C02](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c02) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md).

C02 producer for language-api/surface/temporal. Emit one disjoint BASE, COMMIT ordinal or TERMINAL parameter role under the accepted SDL-T1 grammar and exact EOF; parse-time ordinal validation cannot establish archive coverage. Fixture: AS OF COMMIT 2 passes inert selector with exact target; integer spelling 02 or raw direct byte offset is rejected, not silently normalized into another role.

## Implementation acceptance R095-QUERY-21

[Evidence protocol and card register](../../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B21 distinct temporal target syntax. Under independently enabled SDL-T1 parse one statement using AS OF COMMIT 2 and one using AS OF TERMINAL $cur; AST target roles distinct with valid EOF, no history lookups. Control replace 2 with padded 02 or append unsupported wall-clock qualifier, require refusal without partial target. Record exact edition and approved bounded source spans, not archive data.

## End-to-end schedule R100-Q01-1

[Implementation schedule Q01](../../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q01) · [Step 2](../../../../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#end-to-end-schedule-r100-q01-2) · [Step 3](../../../../../crates/samueldb-query/src/execution/historical.contract.md#end-to-end-schedule-r100-q01-3). Documentary acceptance only; not executed.

Q01 role 1. Under explicitly enabled SDL-T1 parse one historical read with AS OF COMMIT 2 at EOF; record exact target and selected edition without history access. Control reuse text with TERMINAL slot replaced by raw position or unsupported timestamp suffix, refuse syntax and discard partial AST without source or provider reservation.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Compare the SDL-T1 baseline with a fixed AS OF COMMIT 2 target and an independently tracked edition. The temporal parser owner must retain separate syntax-refusal evidence for a raw TERMINAL position and unsupported timestamp syntax. Any reconstructed opaque cursor, source reservation or earlier completed AST released after failure blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

The SDL-T1 host route and source-matched lexer stream precede temporal parsing. Preserve exactly BASE, canonical positive COMMIT position or parameterized TERMINAL alongside the read roles through EOF; then send only the inert target union to the temporal surface. Raw cursor positions, wall-clock syntax or unsupported target stop parsing rather than selecting latest.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A selected SDL-T1 AS OF COMMIT 2 or properly parameterized TERMINAL can preserve its exact inert target. Raw terminal cursor, timestamp suffix or noncanonical position refuses without probing history or converting to latest. Release temporary parse state and retry only a complete admitted target shape; a syntactically valid opaque slot still requires independent host-history and coverage proof.

## Master clause reconciliation R118 M15-035

[Pinned master clause M15-035](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L864-L864) · [Reconciliation register](../../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m15-035). Reviewed-partial; design only, runtime NotRun.

Do not treat SDL-T1 history positions as date/time literals. BASE, positive exact COMMIT and typed TERMINAL are the registered roles; a timestamp-shaped suffix refuses without conversion to a nearest available checkpoint. A future civil/valid-time profile would need separate binding and authority, not a parser reinterpretation.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-T1 requires the parser owner's exact BASE/COMMIT/TERMINAL role/EOF proof and separate historical read authority for verified B1 and H1 where required. A timestamp suffix or raw terminal offset accepted as another target blocks release. G1-V cannot imply archive coverage; keep SDL-T1 unavailable rather than substituting latest or nearest history.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use only edition-scoped SDL tokens to retain exact BASE, COMMIT or dedicated TERMINAL parameter roles through EOF. No direct history, backup or recovery edge may translate parser input into authoritative cuts. Shared historical binding qualifies the selected extent and rights. Raw offsets or unsupported clock rules refuse before reading any history.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Under selected SDL-T1 parse FROM items AS OF BASE SELECT id, FROM items AS OF COMMIT 2 SELECT id and FROM items AS OF TERMINAL $cut SELECT id as separate tagged alternatives; no history read occurs at syntax. Compare COMMIT 02 and TERMINAL 2 controls; neither is the admitted canonical commit or dedicated parameter. Keep accepted target tags/spans and exact-source refusal evidence, independently of later B1/H1 proof.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-012

**Sdl temporal fixed position.**

- **Input and exact expected result:** SDL-T1 COMMIT 2 is admitted when independently verified coverage and scope permit the exact position. COMMIT 18446744073709551616 exceeds the existing u64 history-position representation; the large Integer database domain does not change this format-defined field.
- **Scope, failure and reviewer evidence:** Expect unsupported position under controlling admission rather than overflow-to-zero, implicit BASE/latest, or a history read. Retain exact text, position-role and profile/coverage decision evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L87: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L73: Dependency and authority boundary R128 | Review section |
| Requirements | L47: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L49: Build prerequisites and handoff R109 | Review section |
| Data model | L23: literal candidate | Review context |
| Interfaces | L19: Implementation handoff R086 | Review section |
| Behaviour | L17: literal candidate | Review context |
| Integration | L19: Implementation handoff R086 | Review section |
| Concurrency | L17: literal candidate | Review context |
| Scalability | L6: literal candidate | Review context |
| Determinism | L23: literal candidate | Review context |
| Resource safety | L41: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L55: Failure decisions R114 | Review section |
| Recovery | L55: Failure decisions R114 | Review section |
| Serialization | L93: literal candidate | Review context |
| Compatibility | L11: Endpoint-version temporal range joins (R073) | Review section |
| Observability | L43: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Acceptance | Review section |
| Acceptance criteria | L8: Acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-DC1930577E7CFADB8DC5-F7A86C685F | 8 | evidence_group |
| TEST-DC1930577E7CFADB8DC5-1F73B83A05 | 43 | evidence_group |
| TEST-DC1930577E7CFADB8DC5-9CE2CBE0A0 | 79 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R086; L24: Input SDL-T1 tokens and recognized target-role map; output BASE, explicit positive canonical COMMIT position or dedicated TERMINAL slot. Record target position without byte-offset interpretation and check syntax before requesting verified history. COMMIT 1 and COMMIT 01 have different admission verdicts; TERMINAL literal string is not an opaque target parameter. Do not fall back to current read when history is unavailable. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L74–79, Dependency and authority boundary R128; L78: Use only edition-scoped SDL tokens to retain exact BASE, COMMIT or dedicated TERMINAL parameter roles through EOF. No direct history, backup or recovery edge may translate parser input into authoritative cuts. Shared historical binding qualifies the selected extent and rights. Raw offsets or unsupported clock rules refuse before reading any history.; existing IDs TEST-DC1930577E7CFADB8DC5-9CE2CBE0A0 | Review applicability and completeness |
| Failure/recovery | L56–61, Failure decisions R114; L60: A selected SDL-T1 AS OF COMMIT 2 or properly parameterized TERMINAL can preserve its exact inert target. Raw terminal cursor, timestamp suffix or noncanonical position refuses without probing history or converting to latest. Release temporary parse state and retry only a complete admitted target shape; a syntactically valid opaque slot still requires independent host-history and coverage proof. | Review applicability and completeness |
| Acceptance evidence | L80–85, Implementation evidence packet R133; L84: Under selected SDL-T1 parse FROM items AS OF BASE SELECT id, FROM items AS OF COMMIT 2 SELECT id and FROM items AS OF TERMINAL $cut SELECT id as separate tagged alternatives; no history read occurs at syntax. Compare COMMIT 02 and TERMINAL 2 controls; neither is the admitted canonical commit or dedicated parameter. Keep accepted target tags/spans and exact-source refusal evidence, independently of later B1/H1 proof.; existing IDs TEST-DC1930577E7CFADB8DC5-9CE2CBE0A0 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Selected T1 historical selectors and exact source spans.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [116-sdl-t1-historical-query-profile.md](../../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [temporal.contract.md](../../../samueldb-language-api/src/surface/temporal.contract.md).

### Normative behaviour and paired acceptance

**REQ-DC1930577E7CFADB8DC5-R153-01.** MUST parse BASE, COMMIT and TERMINAL selector shapes distinctly and never substitute wall clock for malformed ordinal

**TEST-DC1930577E7CFADB8DC5-R153-01 (NotRun; verifies REQ-DC1930577E7CFADB8DC5-R153-01).** NotRun: parse COMMIT with malformed ordinal and inspect refusal without timestamp or BASE fallback

**REQ-DC1930577E7CFADB8DC5-R153-02.** MUST reject repeated AS OF selectors before binder admission even if two selectors spell a compatible numeric value

**TEST-DC1930577E7CFADB8DC5-R153-02 (NotRun; verifies REQ-DC1930577E7CFADB8DC5-R153-02).** NotRun: provide two AS OF clauses referring to same ordinal under different arms and assert one diagnostic, zero accepted historical syntax

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Parse BASE, COMMIT and TERMINAL alternatives without sharing integer and cursor-slot syntax. No live SELECT fallback after malformed AS OF suffix. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [116-sdl-t1-historical-query-profile.md](../../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md).

**REQ-DC1930577E7CFADB8DC5-R193-01.** Parse BASE, COMMIT and TERMINAL alternatives without sharing integer and cursor-slot syntax; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-DC1930577E7CFADB8DC5-R193-01 (NotRun; verifies REQ-DC1930577E7CFADB8DC5-R193-01).** A valid SELECT prefix with incomplete AS OF TERMINAL is rejected before current or historical read.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** T1 sealed history binding and selected parser.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-T1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun. Retain BASE, positive canonical COMMIT position and TERMINAL named cursor reference as disjoint tags. Preserve projection, scalar predicate, optional explicit order and cap as syntax only. COMMIT 0, timestamp clause, raw offset, unqualified latest or write forbidden. No cursor verification or history lookup. Role-specific: Own selected grammar parse and EOF sealing; lower through existing shared role.

Specific parser observation: return only this profile’s sealed syntax candidate after the terminal token/EOF. Verify each grammar-specific atom and original UTF-8 byte span before lowering; no typed binding performed here.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [116-sdl-t1-historical-query-profile.md](../../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-language-api/Cargo.toml.contract.md) · [temporal.contract.md](../../../samueldb-language-api/src/surface/temporal.contract.md).

**REQ-DC1930577E7CFADB8DC5-R195-01.** This role MUST produce only the complete profile-specific syntax/neutral artifact, preserving all explicit fields and independent refusal cases.

**TEST-DC1930577E7CFADB8DC5-R195-01 (NotRun; verifies REQ-DC1930577E7CFADB8DC5-R195-01).** Parser temporal: Positive parse FROM items AS OF TERMINAL $cut SELECT id; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM items AS OF COMMIT 2 SELECT id; negative FROM items AS OF COMMIT 0 SELECT id; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Capture exactly one selected parser dispatch, original token extent/spans and complete syntax node discriminant on the positive case; illegal suffix produces zero sealed nodes.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-sdl/src/parser/temporal.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-T1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-DC1930577E7CFADB8DC5-R196-01.** Preserve exact approved role crates/languages/samueldb-sdl/src/parser/temporal.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-DC1930577E7CFADB8DC5-R196-01 (NotRun; verifies REQ-DC1930577E7CFADB8DC5-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-sdl/src/parser/temporal.contract.md membership and scope SDL-T1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 independently selected syntax-only candidate

REQ-DC1930577E7CFADB8DC5-R236-01: This role MUST preserve explicit system-time selector and projection/residual source spans; no clock interpretation or snapshot acquisition. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-DC1930577E7CFADB8DC5-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.
