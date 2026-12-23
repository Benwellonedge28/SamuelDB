---
document_id: "SDB-DOC-472F74838D22BD4D19E1"
title: "Rust contract: crates/samueldb-query/src/language/sql/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 221
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/language/sql/mod.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/language/sql/mod.contract.md"
implementation_path: "crates/samueldb-query/src/language/sql/mod.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-472F74838D22BD4D19E1-9E73E878F3","REQ-472F74838D22BD4D19E1-53D0C7ED15","REQ-472F74838D22BD4D19E1-R153-01","REQ-472F74838D22BD4D19E1-R153-02","REQ-472F74838D22BD4D19E1-R168-01","REQ-472F74838D22BD4D19E1-R170-01","REQ-472F74838D22BD4D19E1-R218-01","REQ-472F74838D22BD4D19E1-R221-01"]
test_ids: ["TEST-472F74838D22BD4D19E1-2B1D6194EB","TEST-472F74838D22BD4D19E1-1D8A8BD5B9","TEST-472F74838D22BD4D19E1-5B1699CA48","TEST-472F74838D22BD4D19E1-R153-01","TEST-472F74838D22BD4D19E1-R153-02","TEST-472F74838D22BD4D19E1-R168-01","TEST-472F74838D22BD4D19E1-R170-01","TEST-472F74838D22BD4D19E1-R218-01","TEST-472F74838D22BD4D19E1-R221-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "6239e472eb0d45fa65df41b34cc33c36ecd1b87578821b20f7c2e305d903db60"
source_revision: "Rev145"
coverage_status: "R170 SQL-J1 local scoped design handoff; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d670af36d7a25ebf88cbbf39f14b773d89721832f3666dc50b72985a3103ffd0"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-472F74838D22BD4D19E1-9E73E878F3","REQ-472F74838D22BD4D19E1-53D0C7ED15"],"dependency":["TEST-472F74838D22BD4D19E1-5B1699CA48"],"verification":["TEST-472F74838D22BD4D19E1-5B1699CA48"]}}
paired_requirement_tests: [{"requirement":"REQ-472F74838D22BD4D19E1-R153-01","test":"TEST-472F74838D22BD4D19E1-R153-01","status":"NotRun"},{"requirement":"REQ-472F74838D22BD4D19E1-R153-02","test":"TEST-472F74838D22BD4D19E1-R153-02","status":"NotRun"},{"requirement":"REQ-472F74838D22BD4D19E1-R168-01","test":"TEST-472F74838D22BD4D19E1-R168-01","status":"NotRun"},{"requirement":"REQ-472F74838D22BD4D19E1-R170-01","test":"TEST-472F74838D22BD4D19E1-R170-01","status":"NotRun"},{"requirement":"REQ-472F74838D22BD4D19E1-R218-01","test":"TEST-472F74838D22BD4D19E1-R218-01","status":"Pass"},{"requirement":"REQ-472F74838D22BD4D19E1-R221-01","test":"TEST-472F74838D22BD4D19E1-R221-01","status":"Pass"}]
---

# Rust contract: crates/samueldb-query/src/language/sql/mod.rs

**Revision 023 SDL seam:** SQL keeps its existing grammar and semantics and does not parse SDL text or acquire an SDL implementation dependency. [Shared authority](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/language/sql/mod.rs` · **Owner:** [query authority](../../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../../docs/implementation/features/F17.md), [F59](../../../../../docs/implementation/features/F59.md), [F62](../../../../../docs/implementation/features/F62.md), [F66](../../../../../docs/implementation/features/F66.md). [Inventory](../../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for query; bind declared sibling modules (ast, lexer, parser, validation), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Profile-specific parsing and typed binding (R082)

Route SQL0, SQL-J1 and SQL-SET1 only through their own enablement and authorized read boundaries. Do not create a transaction or writable port and do not advertise underlying storage durability as an adapter behavior. Fixture: configured SQL0 rejects an SQL-J1 join and an SQL-SET1 binary set request before invoking either plan owner.

## Implementation handoff R088

[Build order and qualification evidence](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AuthorizedSql0Call and selected local source; output complete typed read through passed lexer/parser/binder and shared executor. Establish opt-in and bound snapshot first; failures close only adapter-owned resources and return safe diagnosis. Fixture: valid local single-read request never creates its own transaction, but a mismatched profile refuses before parsing protected identifiers.

## Paired interface R093 · Q26

[Integration rule Q26](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q26) · [Counterpart](../../../../../crates/samueldb-query/src/language/sql/ast.contract.md).

Q26 consumer of SQL AST provenance before shared binding. Require configured SQL0, complete parse and authorized pinned caller transaction first, then lower recognized read shape; never automatically enable a different SQL profile. Fixture: qualified single read yields typed request; a stale or edition-mismatched AST cannot be reparsed as a weaker dialect.

## Implementation acceptance R097-QUERY-19

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D19 read transaction ownership stays with caller. Approved SQL0 query over admitted G1-V captures same read transaction and returns scoped ordered result, not an upgraded handle. Control pass expired/incompatible read transaction with identical SQL and typed args; refuse before opening a new transaction or raw provider scope. On exit retire adapter-owned cursor/scratch only.

## End-to-end schedule R101-Q01-3

[Implementation schedule Q01](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q01) · [Step 1](../../../../../crates/samueldb-query/src/profile.contract.md#end-to-end-schedule-r101-q01-1) · [Step 2](../../../../../crates/samueldb-query/src/statement.contract.md#end-to-end-schedule-r101-q01-2). Documentary acceptance only; not executed.

Q01 role 3. Route only matching complete read request to shared binder/executor at R, retain transaction ownership and admit cap-zero typed empty only after scope/roles qualify. Control denied ordering role yields safe refusal before seek instead of successful empty; close temporary adapter resources but leave caller R intact. Keep profile, bound role and zero sought-row count as distinct observations.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Record chosen opt-in profile, caller-owned read pin identity and actual seek/release counters for matching typed zero-cap read versus same syntax with denied order role. Independent route matrix expects permitted empty under honest full bind, refusal in denied case, zero seeks for both. Opening a replacement transaction, closing caller pin or hiding denial behind a zero result blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Expose SQL0 enablement solely through approved query façade/coherent typed read source. Assemble internal lexer/parser, exact shared binder and ordinary executor while maintaining caller transaction ownership; parse success is not binding readiness. Unavailable opt-in, scoped roles or original cut refuses rather than creating listener, transaction, SDL fallback or external SQL engine dependency.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Authorized SQL0 zero-cap request with fully bound visible roles returns typed empty without seek. Same request with denied primary ordering role or expired read handle refuses prior to cap shortcut; free adapter allocations while caller owns its transaction. Retry through a correctly pinned authorized reader or corrected permitted projection/profile, never open new session on caller's behalf or try SDL for disabled SQL0.

## Master clause reconciliation R118 M15-003

[Pinned master clause M15-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L793-L793) · [Reconciliation register](../../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m15-003). Reviewed-partial; design only, runtime NotRun.

Keep SamuelDB SQL on its explicitly selected and independently qualified SQL0 or SQL-J1 route. Admission for one SQL grammar does not imply the other, and SDL text is not a parse fallback. Shared binding may accept compatible typed roles without making SQL depend on the native SDL implementation or changing SQL semantics.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later named SQL0 release only, opt-in over separately qualified G1-V or synthetic D1C read. Require full SQL0 grammar/EOF, SQL Null/typed comparison, authorized order/projection, scoped complete-result and LIMIT 0 rights witnesses; typed LV6 never qualifies syntax. While gated reject SQL explicitly before digest/provider work; typed baseline remains usable without implicit SQL/SDL adapter fallback.

## Dependency and authority boundary R130

[Complete boundary register](../../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Assemble the internal SQL0 lexer/parser and shared query binder only after explicit host enablement and qualified typed transaction read scope. Keep upper transport/session wrappers and concrete SQL/native frontend implementations out of the module's dependency closure. Owning caller preserves its transaction; denied role, malformed source or unavailable opt-in stops before provider, never opens replacement session, writer or external SQL runtime.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

On the same qualified typed G1-V relation, test explicit SQL0 read dispatch, SQL0 not enabled, and selected native SDL receiving SELECT id FROM items. Only the selected compatible grammar may emit its typed syntax intent; neither disabled attempt may try another frontend. Keep host profile/edition snapshots, dispatcher route counts and scope-tagged binder evidence; not general SQL interoperability.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R130 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R088 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L55: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L81: Release qualification relevance R122 | Review section |
| Observability | L57: Implementation sign-off evidence R107 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-472F74838D22BD4D19E1-9E73E878F3 | 14 | requirement_group |
| REQ-472F74838D22BD4D19E1-53D0C7ED15 | 19 | requirement_group |
| TEST-472F74838D22BD4D19E1-2B1D6194EB | 24 | evidence_group |
| TEST-472F74838D22BD4D19E1-1D8A8BD5B9 | 57 | evidence_group |
| TEST-472F74838D22BD4D19E1-5B1699CA48 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R088; L38: Input AuthorizedSql0Call and selected local source; output complete typed read through passed lexer/parser/binder and shared executor. Establish opt-in and bound snapshot first; failures close only adapter-owned resources and return safe diagnosis. Fixture: valid local single-read request never creates its own transaction, but a mismatched profile refuses before parsing protected identifiers. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Expose only owned stable surface for query; bind declared sibling modules (ast, lexer, parser, validation), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-472F74838D22BD4D19E1-9E73E878F3, REQ-472F74838D22BD4D19E1-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R130; L92: Assemble the internal SQL0 lexer/parser and shared query binder only after explicit host enablement and qualified typed transaction read scope. Keep upper transport/session wrappers and concrete SQL/native frontend implementations out of the module's dependency closure. Owning caller preserves its transaction; denied role, malformed source or unavailable opt-in stops before provider, never opens replacement session, writer or external SQL runtime.; existing IDs TEST-472F74838D22BD4D19E1-5B1699CA48 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R116; L74: Authorized SQL0 zero-cap request with fully bound visible roles returns typed empty without seek. Same request with denied primary ordering role or expired read handle refuses prior to cap shortcut; free adapter allocations while caller owns its transaction. Retry through a correctly pinned authorized reader or corrected permitted projection/profile, never open new session on caller's behalf or try SDL for disabled SQL0. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R131; L98: On the same qualified typed G1-V relation, test explicit SQL0 read dispatch, SQL0 not enabled, and selected native SDL receiving SELECT id FROM items. Only the selected compatible grammar may emit its typed syntax intent; neither disabled attempt may try another frontend. Keep host profile/edition snapshots, dispatcher route counts and scope-tagged binder evidence; not general SQL interoperability.; existing IDs TEST-472F74838D22BD4D19E1-5B1699CA48 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-472F74838D22BD4D19E1-9E73E878F3, REQ-472F74838D22BD4D19E1-53D0C7ED15 and existing verification identifiers TEST-472F74838D22BD4D19E1-5B1699CA48 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Explicit qualified SQL0 host call and caller read scope → one typed read via shared query path.

Controlling and related design paths: [query.md](../../../../../docs/implementation/crates/query.md) · [lexer.contract.md](lexer.contract.md) · [validation.contract.md](validation.contract.md) · [mod.contract.md](../mod.contract.md).

### Normative behaviour and paired acceptance

**REQ-472F74838D22BD4D19E1-R153-01.** MUST check selected profile and binding before opening provider or zero-limit shortcut

**TEST-472F74838D22BD4D19E1-R153-01 (NotRun; verifies REQ-472F74838D22BD4D19E1-R153-01).** NotRun: Submit LIMIT 0 with denied implied order field; assert refusal before seek or provider contact.

**REQ-472F74838D22BD4D19E1-R153-02.** MUST preserve caller transaction and avoid opening substitute session on adapter refusal

**TEST-472F74838D22BD4D19E1-R153-02 (NotRun; verifies REQ-472F74838D22BD4D19E1-R153-02).** NotRun: Submit malformed SQL0 under pinned caller read; verify adapter cleanup with caller transaction untouched, no fallback to SDL.

### Applicability and remaining decisions

Internal SQL0 composition, optional separately qualified profile; no foreign engine or session ownership.

**Open before D4:** Actual caller transaction scope and feature qualification evidence remains unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Candidate SQL0-Q0 only. Preserve broader SQL0 grammar/profile and all Q0 runtime and owner contracts unchanged; no activation, format change or new crate edge.

Controlling design references: [97-sql0-dialect-and-entry.md](../../../../../docs/implementation/97-sql0-dialect-and-entry.md) · [99-sql0-reference-plan-and-results.md](../../../../../docs/implementation/99-sql0-reference-plan-and-results.md) · [361-r053-query-implementation-handoff.md](../../../../../docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-472F74838D22BD4D19E1-R168-01.** The query SQL entry MUST require explicit SQL0-Q0 selector and separately qualified in-process Q0 read; semantic request handoff is inert and accepts no caller-created engine token or secondary session. Unsupported configured combinations fail before obtaining a scan, without fallback to broader SQL0, SDL, native default or another snapshot.

**TEST-472F74838D22BD4D19E1-R168-01 (NotRun; verifies REQ-472F74838D22BD4D19E1-R168-01).** NotRun: Pass supported SQL text with unqualified Q0 scope, then pass SQL0 wildcard with qualified Q0 scope. Both refuse for their exact boundary before any scan, preserving caller-owned ReadTxn.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate proposed sqlj1-local candidate only. Preserve Q0, SQL0-Q0, broader SQL-J1 and SDL authority, legacy syntax and fixture meanings. No runtime activation, graph or format change.

Controlling design references: [97-sql0-dialect-and-entry.md](../../../../../docs/implementation/97-sql0-dialect-and-entry.md) · [101-sqlj1-dialect-and-binding.md](../../../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [103-sqlj1-plan-parity-and-failures.md](../../../../../docs/implementation/103-sqlj1-plan-parity-and-failures.md) · [361-r053-query-implementation-handoff.md](../../../../../docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-472F74838D22BD4D19E1-R170-01.** The SQL entry MUST route explicit sqlj1-local to the same Query-owned SQL parser and separately qualified local two-role owner only; no SQL0-Q0, SDL, generic SQL, durable, alternate runtime, or latest-snapshot fallback on malformed text or failed admission.

**TEST-472F74838D22BD4D19E1-R170-01 (NotRun; verifies REQ-472F74838D22BD4D19E1-R170-01).** NotRun: Use valid local syntax on an unqualified host, then malformed join text on a qualified host. Both fail at their own phase; no second parser, read session, source lookup for invalid syntax, or substitute route.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 218 — selected SQL0-Q0 syntax implementation

**REQ-472F74838D22BD4D19E1-R218-01.** The SQL facade MUST expose only inert syntax types, parse_sql0 and bounded SqlError; its lexer/parser/AST modules are private and validation is crate-private. Syntax and unsupported errors map to native InvalidValue/Unsupported respectively with no input echo, and underlying resource refusal is preserved directly. Eligibility is separate from syntax; this module does not own registered host admission, query execution, or result release.

**TEST-472F74838D22BD4D19E1-R218-01 (Pass; verifies REQ-472F74838D22BD4D19E1-R218-01, selected local syntax only).** language::sql::parser::tests::sql0_parser_distinct_broader_shapes_and_incomplete_clauses and sql0_parser_budget_refusals_are_not_eof_or_syntax pass in isolated selected syntax build; malformed suffix remains Syntax; retained wildcard/order/limit remain Unsupported after successful parse when eligibility checked; exhausted input/work/memory/retained storage returns Resource instead of a syntactic prefix. Host admission and final transfer remain separately assessed.

Historical broad design maturity and runtime statuses remain unchanged. No publication, durable/server execution, remote or SQL-J1 capability follows from this scoped implementation.


## Revision 221 — local SQL-J1 syntax candidate

**REQ-472F74838D22BD4D19E1-R221-01.** One public SQL module MUST own selected lexer/parser/AST and keep the common errors and role tables without creating a second parser; SQL0 exports are separately cfg-gated.

**TEST-472F74838D22BD4D19E1-R221-01 (Pass; verifies REQ-472F74838D22BD4D19E1-R221-01; scoped isolated parser/helper source fixture).** Selected SQL-J1 parser/lexer cases and all original selected SQL0 tests passed; a joint syntax-only compile/test fixture verifies the distinct paths. This is parser/helper-only evidence; actual role admission, execution and protected CI are not certified by this test. Historical broader design status is unchanged.
