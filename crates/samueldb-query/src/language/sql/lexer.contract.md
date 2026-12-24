---
document_id: "SDB-DOC-CB5BF04B0C0D93C287EF"
title: "Rust contract: crates/samueldb-query/src/language/sql/lexer.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 221
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/language/sql/lexer.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/language/sql/lexer.contract.md"
implementation_path: "crates/samueldb-query/src/language/sql/lexer.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CB5BF04B0C0D93C287EF-813FFB0E44","REQ-CB5BF04B0C0D93C287EF-6D2BA34116","REQ-CB5BF04B0C0D93C287EF-R153-01","REQ-CB5BF04B0C0D93C287EF-R153-02","REQ-CB5BF04B0C0D93C287EF-R168-01","REQ-CB5BF04B0C0D93C287EF-R170-01","REQ-CB5BF04B0C0D93C287EF-R218-01","REQ-CB5BF04B0C0D93C287EF-R221-01"]
test_ids: ["TEST-CB5BF04B0C0D93C287EF-A2E94225D0","TEST-CB5BF04B0C0D93C287EF-55116AEEF9","TEST-CB5BF04B0C0D93C287EF-3C46EDE415","TEST-CB5BF04B0C0D93C287EF-R153-01","TEST-CB5BF04B0C0D93C287EF-R153-02","TEST-CB5BF04B0C0D93C287EF-R168-01","TEST-CB5BF04B0C0D93C287EF-R170-01","TEST-CB5BF04B0C0D93C287EF-R218-01","TEST-CB5BF04B0C0D93C287EF-R221-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "634ac3aafeadf0e554f147d2cdddc1e9dcc00dbe74444b80701ea4da227f2486"
source_revision: "Rev145"
coverage_status: "R170 SQL-J1 local scoped design handoff; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1464ebb8641d69d9d8a8de052c3d69889b16db3de0788324eec16764ca4b4f9a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-CB5BF04B0C0D93C287EF-813FFB0E44","REQ-CB5BF04B0C0D93C287EF-6D2BA34116"],"dependency":["TEST-CB5BF04B0C0D93C287EF-3C46EDE415"],"verification":["TEST-CB5BF04B0C0D93C287EF-3C46EDE415"]}}
paired_requirement_tests: [{"requirement":"REQ-CB5BF04B0C0D93C287EF-R153-01","test":"TEST-CB5BF04B0C0D93C287EF-R153-01","status":"NotRun"},{"requirement":"REQ-CB5BF04B0C0D93C287EF-R153-02","test":"TEST-CB5BF04B0C0D93C287EF-R153-02","status":"NotRun"},{"requirement":"REQ-CB5BF04B0C0D93C287EF-R168-01","test":"TEST-CB5BF04B0C0D93C287EF-R168-01","status":"NotRun"},{"requirement":"REQ-CB5BF04B0C0D93C287EF-R170-01","test":"TEST-CB5BF04B0C0D93C287EF-R170-01","status":"NotRun"},{"requirement":"REQ-CB5BF04B0C0D93C287EF-R218-01","test":"TEST-CB5BF04B0C0D93C287EF-R218-01","status":"Pass"},{"requirement":"REQ-CB5BF04B0C0D93C287EF-R221-01","test":"TEST-CB5BF04B0C0D93C287EF-R221-01","status":"Pass"}]
---

# Rust contract: crates/samueldb-query/src/language/sql/lexer.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/language/sql/lexer.rs` · **Owner:** [query authority](../../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../../docs/implementation/features/F17.md), [F59](../../../../../docs/implementation/features/F59.md), [F62](../../../../../docs/implementation/features/F62.md), [F66](../../../../../docs/implementation/features/F66.md). [Inventory](../../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded UTF-8 input and profile grammar → typed tokens or parse tree with spans

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Apply deterministic grammar and work/depth budget; no evaluation, loading code or effects

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidSyntax or ResourceExhausted with safe bounds

**Safe Rust only:** enforce [P-SAFE](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Truncated token, invalid encoding and nesting overflow return scoped parser failures
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Profile-specific parsing and typed binding (R082)

In SQL0 consume longest admitted comparison lexeme and form numeric negatives only with adjacent minus and digits; emit separate exact integer and decimal lexical kinds without host numeric conversion. Recognize doubled quote escapes for their own delimiters only, preserve raw UTF-8 and report bounded safe spans. Fixture: x<>-01 lexes, x< >-01 is not the same predicate, and a typed Text parameter containing NUL does not qualify NUL in a SQL literal.

## Implementation handoff R085

[Build order and qualification evidence](../../../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AuthorizedSql0Profile, TextInput and LexicalGrant; output private tokens with bounded spans or typed diagnosis. Enforce profile/admission, scan longest comparison token with exact quote rules, reserve before token growth and ensure remaining input can reach EOF. Failure drops token buffers and returns sanitized span. Fixture: doubled quote in a quoted identifier passes; unsupported exponent tail cannot be ignored after an accepted numeric prefix.

## Paired interface R091 · J01

[Integration rule J01](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j01) · [Counterpart](../../../../../crates/samueldb-query/src/language/sql/parser.contract.md).

J01 producer for SQL parser. Return bounded SQL0 token sequence with span/quotedness and registered longest-token decisions; charge before growth and preserve exact EOF. On lexical error, no partial token stream becomes parser input. Fixture: <= is one comparison token; malformed exponent suffix is not dropped to leave a valid integer prefix.

## Implementation acceptance R094-QUERY-10

[Evidence protocol and card register](../../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A10 exact token boundaries. For opted-in SQL0 lexical route feeding parser, valid SELECT id FROM t WHERE id <= 2 tokenizes <= as one comparison with exact source spans; edit <= tail into unsupported token pair and require either bounded lexical or full-parser refusal as appropriate. Scheduler/provider counters remain zero for malformed form; lexer only reports source-scoped token or diagnosis, never admitted execution.

## End-to-end schedule R099-Q01-1

[Implementation schedule Q01](../../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q01) · [Step 2](../../../../../crates/samueldb-query/src/language/sql/parser.contract.md#end-to-end-schedule-r099-q01-2) · [Step 3](../../../../../crates/samueldb-query/src/language/sql/ast.contract.md#end-to-end-schedule-r099-q01-3). Documentary acceptance only; not executed.

Q01/1 token evidence. In explicitly selected SQL0, source SELECT id FROM r WHERE id <= 2; produces bounded exact tokens including a single <=, retaining keyword/identifier and source spans. Control source throws truncation in a quoted token: report bounded lexical error and discard token prefix; callers cannot request authoritative formation from partial stream. Keep input edition and source-scope label only; no provider call.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Record typed tokens and bounded byte spans from qualified SELECT id FROM r WHERE id <= 2; compare against independent longest-token and exact spelling oracle. Control unterminated quoted identifier or unsupported numeric tail must not yield ordinary complete tokens that consume only a valid prefix. Incorrect segmentation, silent byte normalization or any provider/catalog call blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Use owner-approved edition and scoped source/analysis budget to form bounded exact token views before parser handoff. Preserve quotedness, original spans and longest admissible token; reject truncation, unsupported lexical sequence or denied budget without provider/callback. Lexer produces syntax only and cannot guess another adapter, normalize into permissive dialect or publish accepted prefix after lexical failure.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Under qualified SQL0 source, longest-match <= may produce one bounded comparison token and exact spans. Unterminated quote, unsupported adjacent token sequence or exhausted lexical budget refuses before publishing tokens as complete; dispose scanner allocations and don't echo hidden text. Retry with explicitly corrected source/authorized budget under same edition, not quietly dropping suffix, normalizing unsupported syntax or changing dialect.

## Master clause reconciliation R120 M39-148

[Pinned master clause M39-148](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2653-L2653) · [Reconciliation register](../../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-148). Reviewed-partial; design only, runtime NotRun.

At explicitly qualified SQL0 lexer entry, freeze dialect edition, exact source and lexical grant before consuming the first byte. Preserve typed distinction between quoted identifiers and literals and require full token coverage through valid boundary; unqualified lexical forms cannot be dropped as inert trailing content. On refusal the downstream parser receives no complete token sequence and no authority to execute a recognized prefix.

## Release qualification relevance R125

[Named release boundaries](../../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SQL0 selected extension; G1-V typed ingress does not require lexical runtime or imply vendor SQL. Need measured exact UTF-8/spans, longest token, literal/quotedness and bounded negative evidence, separate binder pass. While gated no parser dispatch from typed calls or silent acceptance of unsupported suffix; qualifying this lexer alone grants no query capability.

## Dependency and authority boundary R130

[Complete boundary register](../../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use query-local SQL0 lexical roles, approved immutable source input and bounded resource/error interfaces; lexer owns exact spans only. No catalog, runtime provider or external SQL engine can repair lexical refusal. Unsupported token, malformed source or denied parse budget returns bounded diagnosis without completed tokens, inferred implicit casts or selection of another frontend; binder alone later acquires authorized semantic roles.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For opt-in SQL0, use SELECT "id" FROM items WHERE amount <= -01.50 AND label <> 'a''b' with valid exact typed domains downstream. Compare longest <= and <> tokens, normalized numeric value independent of raw lexeme, and string escape content. Controls exponent syntax and positional parameter $01 do not yield qualified tokens for a valid request. Retain raw spans and bounded sanitized diagnostics rather than logs echoing literals.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-019

**Sql adjacent int lexing.**

- **Input and exact expected result:** With opt-in SQL0, scan WHERE id >= 18446744073709551616 as a longest comparison token and one exact unsigned-magnitude Integer literal. This is SQL syntax, unlike SDL's INT string form, and does not imply native word sizing.
- **Scope, failure and reviewer evidence:** Appended exponent form cannot be consumed as a valid SQL0 numeric prefix, and exhausted scan grant cannot expose partial trusted tokens. Retain original spans and bounded diagnostic category.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L23: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-CB5BF04B0C0D93C287EF-813FFB0E44 | 12 | requirement_group |
| REQ-CB5BF04B0C0D93C287EF-6D2BA34116 | 17 | requirement_group |
| TEST-CB5BF04B0C0D93C287EF-A2E94225D0 | 22 | evidence_group |
| TEST-CB5BF04B0C0D93C287EF-55116AEEF9 | 55 | evidence_group |
| TEST-CB5BF04B0C0D93C287EF-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R085; L36: Input AuthorizedSql0Profile, TextInput and LexicalGrant; output private tokens with bounded spans or typed diagnosis. Enforce profile/admission, scan longest comparison token with exact quote rules, reserve before token growth and ensure remaining input can reach EOF. Failure drops token buffers and returns sanitized span. Fixture: doubled quote in a quoted identifier passes; unsupported exponent tail cannot be ignored after an accepted numeric prefix. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Apply deterministic grammar and work/depth budget; no evaluation, loading code or effects; existing IDs REQ-CB5BF04B0C0D93C287EF-813FFB0E44, REQ-CB5BF04B0C0D93C287EF-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Use query-local SQL0 lexical roles, approved immutable source input and bounded resource/error interfaces; lexer owns exact spans only. No catalog, runtime provider or external SQL engine can repair lexical refusal. Unsupported token, malformed source or denied parse budget returns bounded diagnosis without completed tokens, inferred implicit casts or selection of another frontend; binder alone later acquires authorized semantic roles.; existing IDs TEST-CB5BF04B0C0D93C287EF-3C46EDE415 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Under qualified SQL0 source, longest-match <= may produce one bounded comparison token and exact spans. Unterminated quote, unsupported adjacent token sequence or exhausted lexical budget refuses before publishing tokens as complete; dispose scanner allocations and don't echo hidden text. Retry with explicitly corrected source/authorized budget under same edition, not quietly dropping suffix, normalizing unsupported syntax or changing dialect. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R131; L96: For opt-in SQL0, use SELECT "id" FROM items WHERE amount <= -01.50 AND label <> 'a''b' with valid exact typed domains downstream. Compare longest <= and <> tokens, normalized numeric value independent of raw lexeme, and string escape content. Controls exponent syntax and positional parameter $01 do not yield qualified tokens for a valid request. Retain raw spans and bounded sanitized diagnostics rather than logs echoing literals.; existing IDs TEST-CB5BF04B0C0D93C287EF-3C46EDE415 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-CB5BF04B0C0D93C287EF-813FFB0E44, REQ-CB5BF04B0C0D93C287EF-6D2BA34116 and existing verification identifiers TEST-CB5BF04B0C0D93C287EF-3C46EDE415 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Admitted SQL0 source and lexical grant → bounded tokens and exact spans.

Controlling and related design paths: [query.md](../../../../../docs/implementation/crates/query.md) · [parser.contract.md](parser.contract.md) · [ast.contract.md](ast.contract.md).

### Normative behaviour and paired acceptance

**REQ-CB5BF04B0C0D93C287EF-R153-01.** MUST apply edition exact longest-match comparison and quote rules

**TEST-CB5BF04B0C0D93C287EF-R153-01 (NotRun; verifies REQ-CB5BF04B0C0D93C287EF-R153-01).** NotRun: Lex admitted expression x <= 2 and quoted identifier with doubled quote; verify single <= token and exact source span.

**REQ-CB5BF04B0C0D93C287EF-R153-02.** MUST refuse unsupported suffix or lexical exhaustion instead of emitting completed prefix

**TEST-CB5BF04B0C0D93C287EF-R153-02 (NotRun; verifies REQ-CB5BF04B0C0D93C287EF-R153-02).** NotRun: Lex exponent-tail token not admitted by SQL0 and a token exceeding grant; assert bounded safe error and no complete token stream.

### Applicability and remaining decisions

Lexical processing only; no catalog, evaluation or external SQL engine.

**Open before D4:** Real token/span and reservation tests remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Candidate SQL0-Q0 only. Preserve broader SQL0 grammar/profile and all Q0 runtime and owner contracts unchanged; no activation, format change or new crate edge.

Controlling design references: [97-sql0-dialect-and-entry.md](../../../../../docs/implementation/97-sql0-dialect-and-entry.md) · [100-sql0-goldens-and-conformance.md](../../../../../docs/implementation/100-sql0-goldens-and-conformance.md).

**REQ-CB5BF04B0C0D93C287EF-R168-01.** The lexer MUST preserve original zero-based half-open UTF-8 byte spans and monotonic cursor advancement under the input grant. Use only ASCII space/tab/CR/LF separators, established ASCII-folded unquoted names and exact doubled quoted delimiters. Longest registered comparison wins; malformed suffix must not create a successful literal prefix. EOF has empty span at exact input byte length only after complete validated tokenization.

**TEST-CB5BF04B0C0D93C287EF-R168-01 (NotRun; verifies REQ-CB5BF04B0C0D93C287EF-R168-01).** NotRun: Split the quoted UTF-8 identifier “é” (using ASCII delimiters) and the <= token across buffer slices; assert whole input offsets and EOF. Unterminated quote, unsupported exponent and truncated <= produce no complete AST.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate proposed sqlj1-local candidate only. Preserve Q0, SQL0-Q0, broader SQL-J1 and SDL authority, legacy syntax and fixture meanings. No runtime activation, graph or format change.

Controlling design references: [97-sql0-dialect-and-entry.md](../../../../../docs/implementation/97-sql0-dialect-and-entry.md) · [101-sqlj1-dialect-and-binding.md](../../../../../docs/implementation/101-sqlj1-dialect-and-binding.md).

**REQ-CB5BF04B0C0D93C287EF-R170-01.** The existing Query SQL lexer MUST use the explicitly selected SQL-J1 token role table, preserve exact UTF-8 byte spans and distinguish a field separator dot outside quotes from a decimal point consumed only inside the existing adjacent digit-dot-digit numeric lexeme. Unknown suffix and unterminated quote do not complete input.

**TEST-CB5BF04B0C0D93C287EF-R170-01 (NotRun; verifies REQ-CB5BF04B0C0D93C287EF-R170-01).** NotRun: Lex l."é.β", r.k and 0.300 together; the quoted internal dot stays part of its identifier, the qualifier dots have separate spans and the decimal is exact. An incomplete quote never supplies EOF.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 218 — selected SQL0-Q0 syntax implementation

**REQ-CB5BF04B0C0D93C287EF-R218-01.** Lexer MUST tokenize the original UTF-8 input in a pre-admitted traversal without token allocations; zero-based half-open spans cover exact byte spelling, only ASCII space/tab/CR/LF separate tokens, unquoted ASCII identifiers retain original spelling for downstream ASCII-folded matching, double/single quoted forms preserve doubled delimiters and reject prohibited NUL; longest supported comparison token wins. Exact adjacent signed digit and digit-dot-digit lexemes retain their source spelling, positional slots begin with a nonzero digit, no exponent or plus sign is accepted as a complete numeric operand. EOF has an empty span at exact input length. An invalid token cannot supply EOF or enable executable prefix.

**TEST-CB5BF04B0C0D93C287EF-R218-01 (Pass; verifies REQ-CB5BF04B0C0D93C287EF-R218-01, selected local syntax only).** language::sql::lexer::tests::sql0_lexer_exact_utf8_and_longest_comparisons and sql0_lexer_refuses_bad_tokens passed; tested original quoted UTF-8, all comparison forms, escaped quote spelling and exact integer/decimal/slot lexical tokens, invalid empty/unclosed/NUL quoted forms, malformed decimal/slot, plus and non-ASCII separator. The same borrowed string is used for the entire input; segmented input protocol is unavailable.

Historical broad design maturity and runtime statuses remain unchanged. No publication, durable/server execution, remote or SQL-J1 capability follows from this scoped implementation.


## Revision 221 — local SQL-J1 syntax candidate

**REQ-CB5BF04B0C0D93C287EF-R221-01.** One existing lexer MUST select the exact SQL-J1 AS/INNER/LEFT/JOIN/ON reserved token table only when explicitly selected. A qualification dot is separate from exact adjacent numeric decimal digits; quoted internal dots remain raw identifier content. All input is borrowed and pre-admitted; no second token array or source owner.

**TEST-CB5BF04B0C0D93C287EF-R221-01 (Pass; verifies REQ-CB5BF04B0C0D93C287EF-R221-01; scoped isolated parser/helper source fixture).** sqlj1_lexes_role_table_qualifier_dots_and_decimal_exactly passed with Unicode quoted dot, distinct field dots, exact 0.300, EOF and unclosed quote rejection, and original SQL0 token roles. This is parser/helper-only evidence; actual role admission, execution and protected CI are not certified by this test. Historical broader design status is unchanged.
