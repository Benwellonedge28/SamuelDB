---
document_id: "SDB-DOC-389816989B0810C35F7B"
title: "SDL-TS1: exact time-series buckets"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/141-sdl-ts1-time-series-profile"
contract_level: 3
design_path: "docs/implementation/141-sdl-ts1-time-series-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-389816989B0810C35F7B-R195-01"]
test_ids: ["TEST-389816989B0810C35F7B-R195-01"]
referenced_requirement_ids: ["F40","F83"]
prior_document_sha256: "53b1e93da21b2768daf9db0d90a2196cb8d8f4cf5fd3939aee905d31fc351a76"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0ab0a7995c45c6cd9a7bfbbb207b39bb0a6cad409deb90e76c1f5df4b910125a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-389816989B0810C35F7B-R195-01","test":"TEST-389816989B0810C35F7B-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
---

# SDL-TS1: exact time-series buckets

**Revision 031 candidate · F40/F83 · design only.** SDL-TS1 summarizes an admitted local snapshot on one named event-time axis. It is not a subscription, bitemporal history view, civil calendar engine, current-clock query or forecasting system. The default typed relational profiles and other SDL profiles are unchanged. Require a separately qualified provider exposing authoritative typed time-series values and coverage.

```text
time_read = FROM SERIES ident TIME ident RANGE "[" param "," param ")"
            BUCKET EVERY param ORIGIN param [WHERE bool_expr]
            SELECT aggregate {"," aggregate} [INCLUDE EMPTY] [";"] EOF
aggregate = COUNT_ROWS | COUNT_VALUES "(" ident ")" | SUM "(" ident ")"
          | MIN "(" ident ")" | MAX "(" ident ")"
```

Terms reuse SDL-0 quoting/typed parameters and three-valued filtering. Extra keywords are edition specific. One declared event-time field, one qualified series, a finite half-open range, one strictly positive typed duration width, and an explicit origin are required. Range start/end and origin are named parameters of the same approved time-axis version; width is a compatible exact duration in integral axis ticks. No implicit unit conversion, timestamps parsed from text, timezone assumption, origin default, DST rounding, infinity or arbitrary host clock. An axis is a named logical tick coordinate, not automatically UTC, a commit position, or arrival time. UTC/civil/calendar conversions require the later qualified [temporal context](31-temporal-and-measurement-contexts.md) work. No GROUP BY multiple series, JOIN, ORDER BY alternatives, AVG, time-weighted interpolation, forecast, carry-forward or subscription action in this profile.

Example: `FROM SERIES sensor TIME observed RANGE [$start,$end) BUCKET EVERY $width ORIGIN $origin SELECT COUNT_ROWS, SUM(reading) INCLUDE EMPTY`. A host supplies exact typed parameters and one authorized snapshot. The grammar cannot open a time source, alter units or cross tenants. Explicitly reject duplicate aggregate+field projections. Effective output retains defined count/value types, selected context and deterministic ascending bucket bounds.

## Access and result scope

Bind series identity, axis version, sample ordering comparator, issued snapshot/epoch and aggregate/filter field rights before reading. COUNT_ROWS requires authorized population visibility; other aggregates also require access to contributing fields. If policy cannot provide a complete authorized scope, fail without partial counts or leakage of excluded rows. Check denial/expiry before exposing identifiers, cap resources and revalidate current authority at result publication. Preserve exact typed numerical semantics; no host double default.

[PostgreSQL date_bin](https://www.postgresql.org/docs/18/functions-datetime.html) provides precedent for explicit stride and origin; SDL-TS1 defines its own typed axis, clipping, coverage and acceptance. See [exact bucket arithmetic](142-sdl-ts1-buckets-and-exact-aggregates.md) and [coverage/fault handling](143-sdl-ts1-coverage-and-release.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: Access and result scope | Review section |
| Ownership | L19: literal candidate | Review context |
| Does not own | L15: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L13: literal candidate | Review context |
| Interfaces | L15: literal candidate | Review context |
| Behaviour | L15: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L15: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L15: literal candidate | Review context |
| Errors | L15: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L21: literal candidate | Review context |
| Traceability | L15: literal candidate | Review context |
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

SDL-TS1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun.

Controlling grammar production (existing edition, no new syntax):

time_read = FROM SERIES ident TIME ident RANGE "[" param "," param ")"
            BUCKET EVERY param ORIGIN param [WHERE bool_expr]
            SELECT aggregate {"," aggregate} [INCLUDE EMPTY] [";"] EOF
aggregate = COUNT_ROWS | COUNT_VALUES "(" ident ")" | SUM "(" ident ")"
          | MIN "(" ident ")" | MAX "(" ident ")"

Retain distinct axis, range start/end, width/origin parameter roles; half-open delimiters; each reducer kind/operand and empty flag; no duplicate reducer+field syntax, calendar/implicit origin or stream/window/join. Same raw name in two parameter roles does not itself prove compatible type.

Exact default-off selector sdl-ts1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/time_series.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/time_series.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-language-api/Cargo.toml.contract.md) · [time_series.contract.md](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md) · [time_series.contract.md](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md).

**REQ-389816989B0810C35F7B-R195-01.** Selected syntax-only cell MUST parse and lower the exact admitted grammar with preserved tags/spans, no execution authority and exact closed library roles.

**TEST-389816989B0810C35F7B-R195-01 (NotRun; verifies REQ-389816989B0810C35F7B-R195-01).** Governing profile-level acceptance: Positive parse FROM SERIES sensor TIME observed RANGE [$A,$B) BUCKET EVERY $w ORIGIN $o SELECT COUNT_ROWS; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM SERIES sensor TIME observed RANGE [$start,$end) BUCKET EVERY $width ORIGIN $origin SELECT COUNT_ROWS,SUM(reading) INCLUDE EMPTY; negative FROM SERIES sensor TIME observed RANGE [$A,$B) BUCKET EVERY $w SELECT COUNT_ROWS; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
