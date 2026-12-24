---
document_id: "SDB-DOC-E62DDD5E7C7C9807F0BB"
title: "Contract: crates/languages/samueldb-sdl/src/lexer/scanner.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/lexer/scanner.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/lexer/scanner.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/lexer/scanner.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E62DDD5E7C7C9807F0BB-7F3E86DD5E","REQ-E62DDD5E7C7C9807F0BB-R153-01","REQ-E62DDD5E7C7C9807F0BB-R153-02","REQ-E62DDD5E7C7C9807F0BB-R165-01","REQ-E62DDD5E7C7C9807F0BB-R168-01","REQ-E62DDD5E7C7C9807F0BB-R169-01","REQ-E62DDD5E7C7C9807F0BB-R194-01","REQ-E62DDD5E7C7C9807F0BB-R197-01","REQ-E62DDD5E7C7C9807F0BB-R219-01","REQ-E62DDD5E7C7C9807F0BB-R236-01","REQ-E62DDD5E7C7C9807F0BB-R237-01"]
test_ids: ["TEST-E62DDD5E7C7C9807F0BB-822A5B4516","TEST-E62DDD5E7C7C9807F0BB-E2D51FA9E8","TEST-E62DDD5E7C7C9807F0BB-9F9797D6C9","TEST-E62DDD5E7C7C9807F0BB-R153-01","TEST-E62DDD5E7C7C9807F0BB-R153-02","TEST-E62DDD5E7C7C9807F0BB-R165-01","TEST-E62DDD5E7C7C9807F0BB-R168-01","TEST-E62DDD5E7C7C9807F0BB-R169-01","TEST-E62DDD5E7C7C9807F0BB-R194-01","TEST-E62DDD5E7C7C9807F0BB-R197-01","TEST-E62DDD5E7C7C9807F0BB-R219-01","TEST-E62DDD5E7C7C9807F0BB-R236-01","TEST-E62DDD5E7C7C9807F0BB-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "5cf5ad0aabb9c4c47b7af75d0b34bde4c8755003ce5515f798a2db0a9d41a876"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3aee34a824e945cbe502893aac5c1e366db9c6aae19affe65bea512e1c4ee672"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E62DDD5E7C7C9807F0BB-7F3E86DD5E","TEST-E62DDD5E7C7C9807F0BB-822A5B4516"],"dependency":["TEST-E62DDD5E7C7C9807F0BB-9F9797D6C9"],"verification":["TEST-E62DDD5E7C7C9807F0BB-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-E62DDD5E7C7C9807F0BB-R153-01","test":"TEST-E62DDD5E7C7C9807F0BB-R153-01","status":"NotRun"},{"requirement":"REQ-E62DDD5E7C7C9807F0BB-R153-02","test":"TEST-E62DDD5E7C7C9807F0BB-R153-02","status":"NotRun"},{"requirement":"REQ-E62DDD5E7C7C9807F0BB-R165-01","test":"TEST-E62DDD5E7C7C9807F0BB-R165-01","status":"NotRun"},{"requirement":"REQ-E62DDD5E7C7C9807F0BB-R168-01","test":"TEST-E62DDD5E7C7C9807F0BB-R168-01","status":"NotRun"},{"requirement":"REQ-E62DDD5E7C7C9807F0BB-R169-01","test":"TEST-E62DDD5E7C7C9807F0BB-R169-01","status":"NotRun"},{"requirement":"REQ-E62DDD5E7C7C9807F0BB-R194-01","test":"TEST-E62DDD5E7C7C9807F0BB-R194-01","status":"NotRun"},{"requirement":"REQ-E62DDD5E7C7C9807F0BB-R197-01","test":"TEST-E62DDD5E7C7C9807F0BB-R197-01","status":"NotRun"},{"requirement":"REQ-E62DDD5E7C7C9807F0BB-R219-01","test":"TEST-E62DDD5E7C7C9807F0BB-R219-01","status":"Pass"},{"requirement":"REQ-E62DDD5E7C7C9807F0BB-R236-01","test":"TEST-E62DDD5E7C7C9807F0BB-R236-01","status":"NotRun"},{"requirement":"REQ-E62DDD5E7C7C9807F0BB-R237-01","test":"TEST-E62DDD5E7C7C9807F0BB-R237-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only."}
---

# Contract: crates/languages/samueldb-sdl/src/lexer/scanner.rs

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: sdl. [Parent contract](../../../../../docs/implementation/crates/sdl.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
Bounded token scanner.

## Behavior and authority
Validate UTF-8, doubled quotes, longest comparison tokens and exact byte spans under resource accounting.

## Acceptance
Invalid spans, oversized text, incomplete strings and comment/script tokens fail closed.

## Exact source and dialect boundary (R078)

Bind half-open UTF-8 byte spans to exact input revision; charge byte grants before buffering, preserve code point boundaries and never normalize in place. A multibyte token before a malformed token does not shift the original diagnostic range.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs exact source bytes, registered keyword/punctuation edition and charged scanner state; output tokens with half-open UTF-8 byte spans or bounded refusal. On authorized input advance by valid scalar boundaries; choose the longest registered punctuation before generic single-character treatment. A graph arrow token cannot be assembled across whitespace when the selected grammar requires contiguous punctuation. Fixture scanner spans reconstruct the original escaped token even though decoded value differs; unsupported symbol emits no token suffix for fallback.

## Paired interface R092 · Q01

[Integration rule Q01](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q01) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md).

Q01 producer for SDL lexer façade. Return bounded token views tied to the exact immutable source span, lexer edition and consumed frontier; do not replace invalid byte sequences or normalize quoted spelling. Fixture: doubled admitted escape retains source mapping, while truncated UTF-8 yields a diagnosis and no ordinary token past the invalid prefix.

## Implementation acceptance R096-QUERY-19

[Evidence protocol and card register](../../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C19 split UTF-8 boundary. Under scoped qualified SDL tokenizer, feed the exact same approved quoted identifier containing a multibyte scalar via different transport segmentation; complete source span and token spellings are equivalent. Control truncate the multibyte scalar in final source; bounded lexical refusal emits no token past invalid extent and no normalized substitute. Retain edition/source scope witness, drop private tokens, zero provider calls.

## End-to-end schedule R101-L01-1

[Implementation schedule L01](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#l01) · [Step 2](../../../../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#end-to-end-schedule-r101-l01-2) · [Step 3](../../../../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#end-to-end-schedule-r101-l01-3). Documentary acceptance only; not executed.

L01 · Step 1 of 3. With SDL 0.1 read, scan the exact UTF-8 fixture FROM `café` WHERE id <= INT "2" SELECT id. Record the quoted identifier raw bytes [5,12), decoded café, and single comparison token <= at [22,24); record consumed extent 42. Preserve the source identity on each token. Carry the good batch to the façade; use a test double only at the next boundary for the mixed-source negative control.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Use an independent UTF-8 byte count for the café fixture: [5,12) quoted identifier, [22,24) intact <= token, and extent 42. The scanner owner must provide raw and decoded token expectations, edition, span output and one source identity throughout; the façade witness must separately refuse mixed-generation injection. A split operator, normalized replacement or accepted mixed-source batch blocks sign-off.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Establish the scanner's immutable UTF-8 source and the selected edition's token/keyword rules under a charged scan grant before buffering. The lexer façade receives original source identity, half-open token spans and consumed frontier only from the complete scan. Invalid UTF-8, missing grant or unsupported punctuation stops scanner output; never substitute normalized bytes or a token suffix for fallback.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Valid UTF-8 under the admitted grammar and byte grant can yield complete source-scoped tokens, including whole <= and exact quoted spellings. Invalid UTF-8, unsupported punctuation or exhaustion releases no partial stream and uses only bounded diagnostics. Drop private token buffers; re-scan complete valid input with an authorized grant rather than replacing malformed bytes or keeping an incomplete terminal.

## Local profile reconciliation R121

[Controlling local design](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [Per-file source and profile register](../../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Scan names and quotes using the selected lexical rules rather than pre-normalizing bytes. For example an ASCII bare name may fold, but a backtick identifier retains its exact UTF-8 spelling after decoding only the admitted doubled backtick. Preserve both decoded role and original half-open span; bad UTF-8 or an invalid escape cannot produce a replacement token.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

The SDL scanner owner must prove bounded exact UTF-8 scanning under a qualified edition, including full extent, actual original spans and longest legal punctuation. Accepting invalid bytes, mixed generation, or partial tokens as a complete stream blocks native frontend release. G1-V typed access is not evidence of lexical qualification; disable the affected SDL frontend, not the typed API.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

The scanner uses its owning source bytes, edition rules and existing resource/error dependencies to return bounded tokens or an approved diagnostic. It must not import platform facilities to fetch more input, normalize with ambient locale, or resolve table/type names. If edition or scoped grant is unavailable, stop scanning and discard temporary tokens rather than opening another source or grammar.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Split transport bytes before and inside the UTF-8 é in the café identifier, reconstruct independent complete sources, and compare exact canonical token spans. Truncating inside the scalar rather than delivering remaining bytes yields no complete scanner stream or replacement token. Retain original byte/extent and token comparison, including [5,12) for the quoted identifier.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-001

**Sdl literal span.**

- **Input and exact expected result:** Under SDL 0.1 scan FROM `café` WHERE id = INT "18446744073709551616" SELECT id; the quoted 20-digit payload stays intact and source spans use UTF-8 bytes rather than character counts. Scanner tags do not evaluate the integer.
- **Scope, failure and reviewer evidence:** Truncate source inside é or exhaust the scan grant: no complete token stream or replacement bytes. Retain exact source extent, raw token span and distinct syntax/resource dispositions.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope | Review section |
| Ownership | L8: Behavior and authority | Review section |
| Does not own | L8: Behavior and authority | Review section |
| Requirements | L8: Behavior and authority | Review section |
| Invariants | L16: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R108 | Review section |
| Data model | L22: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R086 | Review section |
| Behaviour | L8: Behavior and authority | Review section |
| Integration | L18: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L6: literal candidate | Review context |
| Determinism | L82: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L22: literal candidate | Review context |
| Errors | L54: Failure decisions R113 | Review section |
| Recovery | L54: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R123 | Review section |
| Observability | L42: Implementation sign-off evidence R104 | Review section |
| Testing | L11: Acceptance | Review section |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L14: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E62DDD5E7C7C9807F0BB-7F3E86DD5E | 8 | requirement_group |
| TEST-E62DDD5E7C7C9807F0BB-822A5B4516 | 11 | evidence_group |
| TEST-E62DDD5E7C7C9807F0BB-E2D51FA9E8 | 42 | evidence_group |
| TEST-E62DDD5E7C7C9807F0BB-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R086; L23: Inputs exact source bytes, registered keyword/punctuation edition and charged scanner state; output tokens with half-open UTF-8 byte spans or bounded refusal. On authorized input advance by valid scalar boundaries; choose the longest registered punctuation before generic single-character treatment. A graph arrow token cannot be assembled across whitespace when the selected grammar requires contiguous punctuation. Fixture scanner spans reconstruct the original escaped token even though decoded va […] | Review applicability and completeness |
| Required behaviour | L9–11, Behavior and authority; L10: Validate UTF-8, doubled quotes, longest comparison tokens and exact byte spans under resource accounting.; existing IDs REQ-E62DDD5E7C7C9807F0BB-7F3E86DD5E, TEST-E62DDD5E7C7C9807F0BB-822A5B4516 | Review applicability and completeness |
| Ownership/dependency | L73–78, Dependency and authority boundary R126; L77: The scanner uses its owning source bytes, edition rules and existing resource/error dependencies to return bounded tokens or an approved diagnostic. It must not import platform facilities to fetch more input, normalize with ambient locale, or resolve table/type names. If edition or scoped grant is unavailable, stop scanning and discard temporary tokens rather than opening another source or grammar.; existing IDs TEST-E62DDD5E7C7C9807F0BB-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R113; L59: Valid UTF-8 under the admitted grammar and byte grant can yield complete source-scoped tokens, including whole <= and exact quoted spellings. Invalid UTF-8, unsupported punctuation or exhaustion releases no partial stream and uses only bounded diagnostics. Drop private token buffers; re-scan complete valid input with an authorized grant rather than replacing malformed bytes or keeping an incomplete terminal. | Review applicability and completeness |
| Acceptance evidence | L79–84, Implementation evidence packet R132; L83: Split transport bytes before and inside the UTF-8 é in the café identifier, reconstruct independent complete sources, and compare exact canonical token spans. Truncating inside the scalar rather than delivering remaining bytes yields no complete scanner stream or replacement token. Retain original byte/extent and token comparison, including [5,12) for the quoted identifier.; existing IDs TEST-E62DDD5E7C7C9807F0BB-9F9797D6C9 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E62DDD5E7C7C9807F0BB-7F3E86DD5E, TEST-E62DDD5E7C7C9807F0BB-822A5B4516 and existing verification identifiers TEST-E62DDD5E7C7C9807F0BB-9F9797D6C9 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bounded UTF-8 token scanner with exact spans, no semantic resolution.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [mod.contract.md](mod.contract.md) · [432-r101-end-to-end-schedules-round-four.md](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md).

### Normative behaviour and paired acceptance

**REQ-E62DDD5E7C7C9807F0BB-R153-01.** MUST validate longest admitted comparison token and preserve complete half-open byte span across multibyte text

**TEST-E62DDD5E7C7C9807F0BB-R153-01 (NotRun; verifies REQ-E62DDD5E7C7C9807F0BB-R153-01).** NotRun: scan a valid two-byte UTF-8 identifier preceding a two-character registered comparison; confirm spans index original bytes

**REQ-E62DDD5E7C7C9807F0BB-R153-02.** MUST charge input grant before buffering and refuse incomplete quoted token without emitting a completed literal

**TEST-E62DDD5E7C7C9807F0BB-R153-02 (NotRun; verifies REQ-E62DDD5E7C7C9807F0BB-R153-02).** NotRun: supply a short bounded grant and an unterminated doubled-quote literal crossing that grant; assert bounded refusal without literal token

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Scope is documentary only. Preserve the existing dependency graph, active typed Rust cell, exact scalar owner semantics, all prior modes and companion IDs. This does not enable SQL0, SDL0 or any optional numerical profile.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [110-sdl-reference-cases.md](../../../../../docs/implementation/110-sdl-reference-cases.md).

**REQ-E62DDD5E7C7C9807F0BB-R165-01.** The SDL0 scanner MUST preserve original UTF-8 byte offsets, longest registered token and edition-specific doubled delimiter behaviour across granted input chunks; a cut without checked completion cannot emit definitive EOF or a complete quoted token.

**TEST-E62DDD5E7C7C9807F0BB-R165-01 (NotRun; verifies REQ-E62DDD5E7C7C9807F0BB-R165-01).** NotRun: Split <= and a doubled quote over separate buffers, then omit the final quote in a second attempt; preserve exact spans for the first and refuse incomplete input for the second.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Use actual document 106 UTF-8 byte spans, ASCII bare-name forms/whitespace, backtick+doubling for quoted identifiers, doubled double quote for strings, longest matching comparators. Distinguish lexical invalidity from incomplete authorized span/resource input. Do not decode or normalize values into approximate carriers.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [mod.contract.md](mod.contract.md).

**REQ-E62DDD5E7C7C9807F0BB-R168-01.** Scanner MUST retain exact pre-normalized source spans and consume under grant before inspection; no comments, script batches, nonselected tokens or interpreting SQL single-quoted string syntax.

**TEST-E62DDD5E7C7C9807F0BB-R168-01 (NotRun; verifies REQ-E62DDD5E7C7C9807F0BB-R168-01).** NotRun: Read ASCII source plus multibyte quoted name and doubled quote string; returned boundaries are exact byte offsets. With grant cut between UTF-8 bytes, refuse resource access without publishing a valid prefix.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Use checked borrowed UTF-8 byte slice and bounded token/span storage. Tokenize <=, >= and != using longest valid SDL token; SQL <> is not SDL not-equal. No aggregate check or numeric canonicalization in scanner. Budget refusal before inspection stays distinct from malformed observed bytes.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [mod.contract.md](mod.contract.md).

**REQ-E62DDD5E7C7C9807F0BB-R169-01.** Scanner MUST preserve original byte spans across doubled quote/delimiter escapes and refuse unsupported comparator spellings and incomplete available tokens without returning a valid prefix.

**TEST-E62DDD5E7C7C9807F0BB-R169-01 (NotRun; verifies REQ-E62DDD5E7C7C9807F0BB-R169-01).** NotRun: Lex multibyte quoted text then != and verify exact offset in bytes, not codepoints. Replace with <> or terminate mid-string; no accepted query, no alternate lexer. Repeat with too-short grant, report resource refusal.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Preserve UTF-8 and exact SDL delimiter handling, original byte spans and no interpolation.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [key_lookup.contract.md](../parser/key_lookup.contract.md) · [lookup.contract.md](../../../samueldb-language-api/src/surface/lookup.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-E62DDD5E7C7C9807F0BB-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-E62DDD5E7C7C9807F0BB-R194-01 (NotRun; verifies REQ-E62DDD5E7C7C9807F0BB-R194-01).** Precomposed/decomposed e remain distinct; malformed UTF-8 and unterminated quote refuse.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 197 — Candidate design closure

Use only new narrow selector lexical tokens and Doc106 bare rules as specified; preserve byte spans, complete input and checked punctuation. No comments or quoted words in this subset. Scope only sdl-proc0-syntax; see existing P052 grammar and exact manifest candidate. No actual source or graph activation.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [Cargo.toml.contract.md](../../../../../Cargo.toml.contract.md) · [BUILD.md](../../../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [sdl_bounded_procedure.contract.md](../../../../../tests/integration/sdl_bounded_procedure.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [207-p052-bounded-sdl-pure-procedures.md](../../../../../docs/implementation/207-p052-bounded-sdl-pure-procedures.md).

**REQ-E62DDD5E7C7C9807F0BB-R197-01.** Only selected procedure lexer MUST accept dot, colon and keywords with exact spans under admitted source and refuse unknown punctuation.

**TEST-E62DDD5E7C7C9807F0BB-R197-01 (NotRun; verifies REQ-E62DDD5E7C7C9807F0BB-R197-01).** NotRun: token sequence PROCEDURE main . echo ( x : BOOLEAN ) RETURNS BOOLEAN PURE { RETURN x ; } and EOF, no normalized quoted names or prefix. Invalid source/undergrant no complete stream.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-E62DDD5E7C7C9807F0BB-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Borrowed UTF-8 traversal preserves exact delimiter doubling, byte spans and longest accepted != comparison, refuses <>. sdl0_tags_quotes_and_named_spans_remain_inert and sdl0_refuses_malformed_and_broader_without_lowering passed.

**TEST-E62DDD5E7C7C9807F0BB-R219-01 (Pass; verifies REQ-E62DDD5E7C7C9807F0BB-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.


## Revision 236 independently selected syntax-only candidate

REQ-E62DDD5E7C7C9807F0BB-R236-01: This role MUST preserve profile-specific reserved words and punctuation while preserving exact token spans, scanner budget precharge and errors. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-E62DDD5E7C7C9807F0BB-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.


## Revision 237 — scoped native candidate

REQ-E62DDD5E7C7C9807F0BB-R237-01: This role MUST preserve selected contextual reserved words and longest punctuation, all original byte spans, no cross-profile grammar activation. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-E62DDD5E7C7C9807F0BB-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
