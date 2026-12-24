---
document_id: "SDB-DOC-9075955AC44371670951"
title: "Rust contract: crates/samueldb-query/src/language/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 221
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/language/mod.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/language/mod.contract.md"
implementation_path: "crates/samueldb-query/src/language/mod.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9075955AC44371670951-813FFB0E44","REQ-9075955AC44371670951-6D2BA34116","REQ-9075955AC44371670951-R153-01","REQ-9075955AC44371670951-R153-02","REQ-9075955AC44371670951-R168-01","REQ-9075955AC44371670951-R218-01","REQ-9075955AC44371670951-R221-01"]
test_ids: ["TEST-9075955AC44371670951-A2E94225D0","TEST-9075955AC44371670951-55116AEEF9","TEST-9075955AC44371670951-765BC025D7","TEST-9075955AC44371670951-R153-01","TEST-9075955AC44371670951-R153-02","TEST-9075955AC44371670951-R168-01","TEST-9075955AC44371670951-R218-01","TEST-9075955AC44371670951-R221-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "286d096fd8f2e10ba65a44b8da5596a730b9d1ded882bcd89800eab44aff730c"
source_revision: "Rev145"
coverage_status: "R168 SQL0-Q0 scoped design and separate SDL owner boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "14fdeb4fff39885bb30ce8933de18ed5ddb0037e20dfc97ba684b13fe7490f35"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-9075955AC44371670951-813FFB0E44","REQ-9075955AC44371670951-6D2BA34116"],"dependency":["TEST-9075955AC44371670951-765BC025D7"],"verification":["TEST-9075955AC44371670951-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-9075955AC44371670951-R153-01","test":"TEST-9075955AC44371670951-R153-01","status":"NotRun"},{"requirement":"REQ-9075955AC44371670951-R153-02","test":"TEST-9075955AC44371670951-R153-02","status":"NotRun"},{"requirement":"REQ-9075955AC44371670951-R168-01","test":"TEST-9075955AC44371670951-R168-01","status":"NotRun"},{"requirement":"REQ-9075955AC44371670951-R218-01","test":"TEST-9075955AC44371670951-R218-01","status":"Pass"},{"requirement":"REQ-9075955AC44371670951-R221-01","test":"TEST-9075955AC44371670951-R221-01","status":"Pass"}]
---

# Rust contract: crates/samueldb-query/src/language/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/language/mod.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../docs/implementation/features/F17.md), [F59](../../../../docs/implementation/features/F59.md), [F62](../../../../docs/implementation/features/F62.md), [F66](../../../../docs/implementation/features/F66.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for query; bind declared sibling modules (document, graph, sql, timeseries, vector), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Profile-specific parsing and typed binding (R082)

Dispatch using explicit admitted language/profile edition and statement class, not grammar auto-detection. Shared UIR normalization does not turn a frontend-specific spelling into permission or merge unsupported profile features. Verify disabling an optional frontend produces early typed refusal even when identical source bytes would parse under a different admitted dialect.

## Implementation handoff R088

[Build order and qualification evidence](../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ExplicitFrontendProfile and neutral request; output selected binding route or Unsupported. Confirm frontend and exact semantics first; choose authoritative query binder or qualified command port without frontend retry or embedded interpreter. Fixture: absent SQL0 configuration rejects SQL despite enabled SDL; accepted syntax never confers read/effect authority.

## Paired interface R093 · Q04

[Integration rule Q04](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q04) · [Counterpart](../../../../crates/languages/samueldb-sdl/src/lib.contract.md).

Q04 controlling consumer of inherited SDL request. Verify host-selected dialect and complete capability profile, then resolve authoritative binder/command ownership; don't import SDL parser implementation as query runtime dependency. Fixture: request from approved host port may bind; wrong edition or unsupported effect without explicit enabling refuses without trying SQL.

## Implementation acceptance R097-QUERY-17

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D17 explicit engine selection. Enable native SDL-0 and leave SQL0 disabled on same typed relation; native approved FROM read may reach binder. Submit equivalent-looking SQL through disabled profile, check zero binder/provider/staged effect and no fallback to SDL. Log selected grammar/read profile and bounded failure class only.

## End-to-end schedule R102-L01-3

[Implementation schedule L01](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l01) · [Step 1](../../../../crates/languages/samueldb-language-api/src/lib.contract.md#end-to-end-schedule-r102-l01-1) · [Step 2](../../../../crates/languages/samueldb-sdl/src/lib.contract.md#end-to-end-schedule-r102-l01-2). Documentary acceptance only; not executed.

L01 · Step 3 of 3. Hand the accepted B candidate to query with B's frozen host profile; assert one route to independent series binding rather than executing immediately. Replay that same candidate under A with the same tenant and source but lacking SDL-TS1. Assert typed profile refusal, zero series binder calls for replay, no SQL fallback, and no source snapshot or effects.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Record frozen host frontend/profile identity, authorized request shape and binder dispatch count across L01 B positive and same-source A without SDL-TS1 control. Independent capability matrix requires one approved series bind for B, zero for A; parser capability is not execution. Falling back to another language/provider or using catalog shape to infer hidden enablement blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Receive host-selected dialect/mode plus inert complete request through approved optional language-api or internal adapter route. Match frozen selector and role shape before shared binder or owner-command dispatch, leaving raw parser branches outside query's frontend dependencies. Missing profile or mis-tagged effect refuses, never trying a second language/provider or acquiring read/effect permissions merely from successful parsing.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Explicit selected frontend and matching complete inert profile can route once to shared binding or independently authorized command owner. A request from disabled edition or a forged effect tag under read-only host refuses before provider contact; discard unbound routing state. Retry with deliberate current frontend/profile admission and valid complete request, never fall back to another syntax or widen effect mode after error.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Keep host frontend admission and lowered request provenance as separate verified inputs to common dispatch. An inert shape originating in a permitted adapter cannot be replayed under a different disabled profile just because UIR can represent it. Route authorized effects to their owners and reads to the single typed binder; no frontend chooses snapshot, commits mutation or turns unsupported variant into approximate operation by library availability.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later independently scoped language routing. Required G1-V typed operations do not depend on SDL or SQL parser or this routing facade being enabled. Gate each native SDL or SQL dialect with explicit request/version and current admitted profile proof plus inert-to-binder preservation; wrong frontend/disabled features refuse, not language autodetection or use of AST as effect permission.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Query may optionally depend on language-api for inert request vocabulary but not SDL/other frontend implementations; application or composition loads selected adapters. Query owns verified UIR and typed dispatch via catalog/schema and existing authority ports allowed to query, not raw parser-supplied scope. Unavailable dialect/effect/proof stops dispatch without testing another frontend.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Pass a complete SDL-0 inert read selected by the host to the query language route, then replay the same body under an unmatched edition and under disabled SDL with otherwise valid typed G1-V. Observe one bind start only for matching host/context and no alternate SQL fallback. Keep frozen registry versions, attempted route and bound-context counters separately from parser acceptance or storage activity.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R122 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9075955AC44371670951-813FFB0E44 | 12 | requirement_group |
| REQ-9075955AC44371670951-6D2BA34116 | 17 | requirement_group |
| TEST-9075955AC44371670951-A2E94225D0 | 22 | evidence_group |
| TEST-9075955AC44371670951-55116AEEF9 | 55 | evidence_group |
| TEST-9075955AC44371670951-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: Input ExplicitFrontendProfile and neutral request; output selected binding route or Unsupported. Confirm frontend and exact semantics first; choose authoritative query binder or qualified command port without frontend retry or embedded interpreter. Fixture: absent SQL0 configuration rejects SQL despite enabled SDL; accepted syntax never confers read/effect authority. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for query; bind declared sibling modules (document, graph, sql, timeseries, vector), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-9075955AC44371670951-813FFB0E44, REQ-9075955AC44371670951-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R126; L90: Query may optionally depend on language-api for inert request vocabulary but not SDL/other frontend implementations; application or composition loads selected adapters. Query owns verified UIR and typed dispatch via catalog/schema and existing authority ports allowed to query, not raw parser-supplied scope. Unavailable dialect/effect/proof stops dispatch without testing another frontend.; existing IDs TEST-9075955AC44371670951-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Explicit selected frontend and matching complete inert profile can route once to shared binding or independently authorized command owner. A request from disabled edition or a forged effect tag under read-only host refuses before provider contact; discard unbound routing state. Retry with deliberate current frontend/profile admission and valid complete request, never fall back to another syntax or widen effect mode after error. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: Pass a complete SDL-0 inert read selected by the host to the query language route, then replay the same body under an unmatched edition and under disabled SDL with otherwise valid typed G1-V. Observe one bind start only for matching host/context and no alternate SQL fallback. Keep frozen registry versions, attempted route and bound-context counters separately from parser acceptance or storage activity.; existing IDs TEST-9075955AC44371670951-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-9075955AC44371670951-813FFB0E44, REQ-9075955AC44371670951-6D2BA34116 and existing verification identifiers TEST-9075955AC44371670951-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Explicit selected frontend profile and neutral request → shared typed binding route or refusal.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [105-sdl-foundation-and-workspace.md](../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [validation.contract.md](../validation.contract.md).

### Normative behaviour and paired acceptance

**REQ-9075955AC44371670951-R153-01.** MUST never change frontend after an unavailable or malformed selected dialect

**TEST-9075955AC44371670951-R153-01 (NotRun; verifies REQ-9075955AC44371670951-R153-01).** NotRun: Configure qualified SDL but not SQL0, submit SQL0; assert Unsupported and no SDL parse attempt.

**REQ-9075955AC44371670951-R153-02.** MUST reject forged effect tag against read-only host scope before provider contact

**TEST-9075955AC44371670951-R153-02 (NotRun; verifies REQ-9075955AC44371670951-R153-02).** NotRun: Submit inert write-kind tag in authenticated read request; verify no routing to command or provider.

### Applicability and remaining decisions

Query binding may optionally consume neutral language-api vocabulary under R023; no frontend implementation imports or implicit execution.

**Open before D4:** Actual adapter composition and dispatch evidence remains unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Under separate default-off sql0-q0 expose only the existing SQL module path. Do not declare or stub document/graph/timeseries/vector sibling namespaces in this cell; no SDL alias and no shared language-api dependency. Query default-off Q0-only invocation remains language-free.

Controlling design references: [mod.contract.md](sql/mod.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [97-sql0-dialect-and-entry.md](../../../../docs/implementation/97-sql0-dialect-and-entry.md).

**REQ-9075955AC44371670951-R168-01.** The optional Language façade MUST select one known SQL module and must not widen other frontend or model namespaces by presence of common infrastructure.

**TEST-9075955AC44371670951-R168-01 (NotRun; verifies REQ-9075955AC44371670951-R168-01).** NotRun: inspect selected module tree in q0-reference and sql0-q0 builds; only latter has SQL parent and private implementation modules; no language-api/SDL or index paths exist.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 218 — selected SQL0-Q0 syntax implementation

**REQ-9075955AC44371670951-R218-01.** The default-off sql0-q0 module MUST expose the selected SQL syntax and binding facade only through Query language::sql. No language-api dependency, SDL or unrelated frontend namespace, alternate parser, or result authority is supplied. The language facade remains absent from ordinary q0-reference.

**TEST-9075955AC44371670951-R218-01 (Pass; verifies REQ-9075955AC44371670951-R218-01, selected local syntax only).** The isolated selected parser build invoked language::sql::parser::tests::sql0_parser_exact_precedence_utf8_and_whole_statement through the implemented module. Default-off/ordinary feature exclusion and full host binding remain separately assessed.

Historical broad design maturity and runtime statuses remain unchanged. No publication, durable/server execution, remote or SQL-J1 capability follows from this scoped implementation.


## Revision 221 — local SQL-J1 syntax candidate

**REQ-9075955AC44371670951-R221-01.** Language facade MUST expose only its selected inert syntax profile; sqlj1-local does not expose SQL0 parser or one-relation binder, or activate SDL.

**TEST-9075955AC44371670951-R221-01 (Pass; verifies REQ-9075955AC44371670951-R221-01; scoped isolated parser/helper source fixture).** Selected syntax and mixed compile-only verification: separate SQL0 and SQL-J1 parser suite passed in isolated local source test; mixed compiler test includes both parsers but grants no execution. This is parser/helper-only evidence; actual role admission, execution and protected CI are not certified by this test. Historical broader design status is unchanged.
