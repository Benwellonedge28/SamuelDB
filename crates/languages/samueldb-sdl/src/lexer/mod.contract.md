---
document_id: "SDB-DOC-3899D1C3287056653502"
title: "Contract: crates/languages/samueldb-sdl/src/lexer/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 219
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/lexer/mod.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/lexer/mod.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/lexer/mod.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3899D1C3287056653502-7F3E86DD5E","REQ-3899D1C3287056653502-R153-01","REQ-3899D1C3287056653502-R153-02","REQ-3899D1C3287056653502-R169-01","REQ-3899D1C3287056653502-R194-01","REQ-3899D1C3287056653502-R197-01","REQ-3899D1C3287056653502-R219-01"]
test_ids: ["TEST-3899D1C3287056653502-822A5B4516","TEST-3899D1C3287056653502-88F5CC3D8B","TEST-3899D1C3287056653502-9F9797D6C9","TEST-3899D1C3287056653502-R153-01","TEST-3899D1C3287056653502-R153-02","TEST-3899D1C3287056653502-R169-01","TEST-3899D1C3287056653502-R194-01","TEST-3899D1C3287056653502-R197-01","TEST-3899D1C3287056653502-R219-01"]
referenced_requirement_ids: []
prior_document_sha256: "9f5f6c3dc0b58f5fea2ba37bb4bcd37b3b6d407e069a452d019c0ff0a7f99395"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "157b94bc48eb0c067c9e2dfe54cd7f40a24d0cc72f9ef0c74dbb3be68a38de0a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-3899D1C3287056653502-7F3E86DD5E","TEST-3899D1C3287056653502-822A5B4516"],"dependency":["TEST-3899D1C3287056653502-9F9797D6C9"],"verification":["TEST-3899D1C3287056653502-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-3899D1C3287056653502-R153-01","test":"TEST-3899D1C3287056653502-R153-01","status":"NotRun"},{"requirement":"REQ-3899D1C3287056653502-R153-02","test":"TEST-3899D1C3287056653502-R153-02","status":"NotRun"},{"requirement":"REQ-3899D1C3287056653502-R169-01","test":"TEST-3899D1C3287056653502-R169-01","status":"NotRun"},{"requirement":"REQ-3899D1C3287056653502-R194-01","test":"TEST-3899D1C3287056653502-R194-01","status":"NotRun"},{"requirement":"REQ-3899D1C3287056653502-R197-01","test":"TEST-3899D1C3287056653502-R197-01","status":"NotRun"},{"requirement":"REQ-3899D1C3287056653502-R219-01","test":"TEST-3899D1C3287056653502-R219-01","status":"Pass"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only."}
---

# Contract: crates/languages/samueldb-sdl/src/lexer/mod.rs

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: sdl. [Parent contract](../../../../../docs/implementation/crates/sdl.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
Lexer profile selection.

## Behavior and authority
Pin lexical conventions, token classes, version and safe spans; no semantic name resolution.

## Acceptance
Lexical constants don't accidentally switch with online state or locale.

## Explicit SDL registry and inert syntax (R079)

Resolve keywords and reserved spellings solely from explicit edition and exact quoted escape rules. A token becoming reserved in another edition does not silently reparse under current edition.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input approved profile marker plus source generation; output frozen token stream and original source reference. Reject an unsupported edition before reserving scanner state. A profile-specific reserved word remains an ordinary identifier, where the older grammar permits it, under a different pinned keyword table; never reinterpret old persisted tokens after parser upgrade. Grant exhaustion drops temporary tokens rather than returning a prefix that a caller can prepare.

## Paired interface R092 · Q01

[Integration rule Q01](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q01) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md).

Q01 consumer of scanner. Freeze lexer edition and resource grant before selecting scanner, check its source/offset identity and complete EOF before releasing token stream to parser. Drop private tokens on invalid terminal. Fixture: valid complete tokens are passed once; concatenating prefix tokens from another source attempt or edition refuses.

## Implementation acceptance R097-LANGUAGE-18

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Under SDL-0 scan FROM items WHERE id <= INT "2" SELECT id; assert one longest-match <= token spanning [20,22) and exactly one terminal marker owned by this source. Inject a scanner token carrying another source identity between the valid tokens: assert no released token stream and no parser call.

## End-to-end schedule R101-L01-2

[Implementation schedule L01](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#l01) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#end-to-end-schedule-r101-l01-1) · [Step 3](../../../../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#end-to-end-schedule-r101-l01-3). Documentary acceptance only; not executed.

L01 · Step 2 of 3. Admit the L01 immutable scanner batch exactly once when edition, source generation and full extent 42 match. In a separate attempt inject the same <= token bytes and offsets bearing a different source generation. It must not yield a stream even if extent and scanner terminal otherwise match. Record one accepted stream for the baseline, one source-mismatch refusal and no parser dispatch for the control; retire temporary tokens.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For L01 compute the admitted source's UTF-8 size independently as 42 bytes and use a fixture table binding token <= at [22,24) to the original source generation and selected SDL 0.1 edition. The façade owner must capture exactly one fully consumed baseline stream, one mixed-generation refusal with unchanged token bytes and span, and retirement of temporary tokens. A stream or parser dispatch in the mixed-generation control blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require the scanner owner's terminal witness for the exact selected edition, immutable source generation, full byte extent and scoped grant. Confirm each token is from that source before transferring a complete owned stream to parser dispatch. Mismatched identities, missing terminal or partial consumption stop output; release temporary tokens rather than stitching another attempt onto the input.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A terminal scanner batch with matching edition, source generation, complete extent and token provenance can transfer once to parser dispatch. An injected token from a different source generation refuses even when bytes and offsets match, with no parser invocation or out-of-scope raw token disclosure. Retire temporary tokens; retry by scanning the entire current immutable source, not by splicing batches.

## Master clause reconciliation R118 M51-004

[Pinned master clause M51-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3008-L3008) · [Reconciliation register](../../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m51-004). Reviewed-partial; design only, runtime NotRun.

Preserve query compatibility by keeping each SDL token stream bound to its original edition and exact source generation before parser dispatch. Matching token spellings or offsets from a newer revision do not prove the same lexical meaning or origin; refuse mixed provenance and repeat from the selected immutable source.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Optional SDL edition qualification requires exact token classes, safe byte spans and current edition pinned independently of environment or locale. Stop the exact language target if reserved spelling changes behavior under the same profile or falls back to another grammar. Leave parsing unavailable or inert; typed G1-V remains independent.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use only the SDL scanner's exact source/edition and terminal output with charged resources before handing a sealed token stream into parser dispatch. No SQL lexer, query provider or resolver may qualify fragments by analogy. A mixed generation, missing terminal or unavailable grant stops the transfer and retires private tokens; parser selection belongs to the explicit host route.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For the café SDL-0 source, compare consumed extent 42 and <= at [22,24) with the separate byte table. Inject an identical comparison token from a different source generation. The admitted batch transfers once; the control does not dispatch any parser. Retain terminal and cross-source comparison evidence and token-retirement observation.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-002

**Sdl complete token handoff.**

- **Input and exact expected result:** Pass a complete batch for INT "18446744073709551616" with the selected edition and original source generation; digit count cannot independently prevent lexing provided budget is sufficient.
- **Scope, failure and reviewer evidence:** Inject an identical numeric token from another generation: refuse the batch before parser dispatch. Review source/terminal witness and temporary buffer retirement rather than parsed magnitude.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope | Review section |
| Ownership | L8: Behavior and authority | Review section |
| Does not own | L8: Behavior and authority | Review section |
| Requirements | L8: Behavior and authority | Review section |
| Invariants | L22: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R109 | Review section |
| Data model | L40: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R086 | Review section |
| Behaviour | L8: Behavior and authority | Review section |
| Integration | L18: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L92: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L58: literal candidate | Review context |
| Errors | L54: Failure decisions R113 | Review section |
| Recovery | L54: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R123 | Review section |
| Observability | L42: Implementation sign-off evidence R106 | Review section |
| Testing | L11: Acceptance | Review section |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L20: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3899D1C3287056653502-7F3E86DD5E | 8 | requirement_group |
| TEST-3899D1C3287056653502-822A5B4516 | 11 | evidence_group |
| TEST-3899D1C3287056653502-88F5CC3D8B | 42 | evidence_group |
| TEST-3899D1C3287056653502-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R086; L23: Input approved profile marker plus source generation; output frozen token stream and original source reference. Reject an unsupported edition before reserving scanner state. A profile-specific reserved word remains an ordinary identifier, where the older grammar permits it, under a different pinned keyword table; never reinterpret old persisted tokens after parser upgrade. Grant exhaustion drops temporary tokens rather than returning a prefix that a caller can prepare. | Review applicability and completeness |
| Required behaviour | L9–11, Behavior and authority; L10: Pin lexical conventions, token classes, version and safe spans; no semantic name resolution.; existing IDs REQ-3899D1C3287056653502-7F3E86DD5E, TEST-3899D1C3287056653502-822A5B4516 | Review applicability and completeness |
| Ownership/dependency | L73–78, Dependency and authority boundary R127; L77: Use only the SDL scanner's exact source/edition and terminal output with charged resources before handing a sealed token stream into parser dispatch. No SQL lexer, query provider or resolver may qualify fragments by analogy. A mixed generation, missing terminal or unavailable grant stops the transfer and retires private tokens; parser selection belongs to the explicit host route.; existing IDs TEST-3899D1C3287056653502-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R113; L59: A terminal scanner batch with matching edition, source generation, complete extent and token provenance can transfer once to parser dispatch. An injected token from a different source generation refuses even when bytes and offsets match, with no parser invocation or out-of-scope raw token disclosure. Retire temporary tokens; retry by scanning the entire current immutable source, not by splicing batches. | Review applicability and completeness |
| Acceptance evidence | L79–84, Implementation evidence packet R132; L83: For the café SDL-0 source, compare consumed extent 42 and <= at [22,24) with the separate byte table. Inject an identical comparison token from a different source generation. The admitted batch transfers once; the control does not dispatch any parser. Retain terminal and cross-source comparison evidence and token-retirement observation.; existing IDs TEST-3899D1C3287056653502-9F9797D6C9 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-3899D1C3287056653502-7F3E86DD5E, TEST-3899D1C3287056653502-822A5B4516 and existing verification identifiers TEST-3899D1C3287056653502-9F9797D6C9 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Pinned lexical edition selection and token boundary conventions.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [scanner.contract.md](scanner.contract.md) · [432-r101-end-to-end-schedules-round-four.md](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md).

### Normative behaviour and paired acceptance

**REQ-3899D1C3287056653502-R153-01.** MUST select reserved keywords and quote rules from declared edition rather than process locale or another profile

**TEST-3899D1C3287056653502-R153-01 (NotRun; verifies REQ-3899D1C3287056653502-R153-01).** NotRun: scan equal quoted keyword input under two host locales with identical edition and assert identical token stream

**REQ-3899D1C3287056653502-R153-02.** MUST reject unregistered lexical edition prior to scanner dispatch rather than selecting a nearby default

**TEST-3899D1C3287056653502-R153-02 (NotRun; verifies REQ-3899D1C3287056653502-R153-02).** NotRun: request an unknown edition for otherwise valid token stream and assert no fallback scanner invoked

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

SDL0 lexical namespace ASCII-folds only bare identifiers and keywords. Preserve exact quoted identifier/string bytes (through respective doubling convention) and case-sensitive ASCII parameter names after dollar. Do not use locale or Unicode folding to widen grammar. Frozen edition determines token stream before parse.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [scanner.contract.md](scanner.contract.md) · [expression.contract.md](../parser/expression.contract.md).

**REQ-3899D1C3287056653502-R169-01.** Lexer MUST preserve per-token spelling/category/byte extent, rejecting blank or NUL-containing quoted identifiers while not conflating quoted and bare identities.

**TEST-3899D1C3287056653502-R169-01 (NotRun; verifies REQ-3899D1C3287056653502-R169-01).** NotRun: Bare Team and TEAM fold alike; backtick Team preserves case. Parameter names A and a remain distinct. Compare original multibyte spans in quoted identifier and reject doubled-backtick followed by unterminated token.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Use existing SDL lexer with exact chosen grammar; no second scanner or recovery execution.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [key_lookup.contract.md](../parser/key_lookup.contract.md) · [lookup.contract.md](../../../samueldb-language-api/src/surface/lookup.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-3899D1C3287056653502-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-3899D1C3287056653502-R194-01 (NotRun; verifies REQ-3899D1C3287056653502-R194-01).** Mixed case keyword recognized; foreign profile refuses rather than retrying lexer.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 197 — Candidate design closure

Dispatch private procedure lexer only from exact approved selector; no fallback to ordinary SDL or write mode. Scope only sdl-proc0-syntax; see existing P052 grammar and exact manifest candidate. No actual source or graph activation.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [Cargo.toml.contract.md](../../../../../Cargo.toml.contract.md) · [BUILD.md](../../../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [sdl_bounded_procedure.contract.md](../../../../../tests/integration/sdl_bounded_procedure.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [207-p052-bounded-sdl-pure-procedures.md](../../../../../docs/implementation/207-p052-bounded-sdl-pure-procedures.md).

**REQ-3899D1C3287056653502-R197-01.** Lexer selector MUST route once according to stated scope.

**TEST-3899D1C3287056653502-R197-01 (NotRun; verifies REQ-3899D1C3287056653502-R197-01).** NotRun: same source with different opcode or disabled selector cannot implicitly enable private grammar.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-3899D1C3287056653502-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Private scanner; ASCII-folded keyword recognition, original quoted bytes and case-sensitive parameter ranges. sdl0_first_occurrence_names_preserved_for_query passed.

**TEST-3899D1C3287056653502-R219-01 (Pass; verifies REQ-3899D1C3287056653502-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.
