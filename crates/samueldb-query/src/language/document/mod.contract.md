---
document_id: "SDB-DOC-D79B82C4CBE4327372C5"
title: "Rust contract: crates/samueldb-query/src/language/document/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/language/document/mod.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/language/document/mod.contract.md"
implementation_path: "crates/samueldb-query/src/language/document/mod.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D79B82C4CBE4327372C5-813FFB0E44","REQ-D79B82C4CBE4327372C5-6D2BA34116","REQ-D79B82C4CBE4327372C5-R153-01","REQ-D79B82C4CBE4327372C5-R153-02","REQ-D79B82C4CBE4327372C5-R193-01","REQ-D79B82C4CBE4327372C5-R196-01","REQ-D79B82C4CBE4327372C5-R197-01"]
test_ids: ["TEST-D79B82C4CBE4327372C5-A2E94225D0","TEST-D79B82C4CBE4327372C5-55116AEEF9","TEST-D79B82C4CBE4327372C5-765BC025D7","TEST-D79B82C4CBE4327372C5-R153-01","TEST-D79B82C4CBE4327372C5-R153-02","TEST-D79B82C4CBE4327372C5-R193-01","TEST-D79B82C4CBE4327372C5-R196-01","TEST-D79B82C4CBE4327372C5-R197-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "8d7b848cc7e8ea017feffea2f62a3af2d192b7c6e9800904ba0d726eef0753a7"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8a98faf88f59d395c78c21451a828d84f92f20fd9650978e1cd98580680d25a3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D79B82C4CBE4327372C5-813FFB0E44","REQ-D79B82C4CBE4327372C5-6D2BA34116"],"dependency":["TEST-D79B82C4CBE4327372C5-765BC025D7"],"verification":["TEST-D79B82C4CBE4327372C5-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-D79B82C4CBE4327372C5-R153-01","test":"TEST-D79B82C4CBE4327372C5-R153-01","status":"NotRun"},{"requirement":"REQ-D79B82C4CBE4327372C5-R153-02","test":"TEST-D79B82C4CBE4327372C5-R153-02","status":"NotRun"},{"requirement":"REQ-D79B82C4CBE4327372C5-R193-01","test":"TEST-D79B82C4CBE4327372C5-R193-01","status":"NotRun"},{"requirement":"REQ-D79B82C4CBE4327372C5-R196-01","test":"TEST-D79B82C4CBE4327372C5-R196-01","status":"NotRun"},{"requirement":"REQ-D79B82C4CBE4327372C5-R197-01","test":"TEST-D79B82C4CBE4327372C5-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"D1 neutral request binding and exact language facade graph"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-DOC1-path-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-DOC1-path-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/language/document/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/language/document/mod.rs` · **Owner:** [query authority](../../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../../docs/implementation/features/F17.md), [F59](../../../../../docs/implementation/features/F59.md), [F62](../../../../../docs/implementation/features/F62.md), [F66](../../../../../docs/implementation/features/F66.md). [Inventory](../../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for query; bind declared sibling modules (none planned here), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Profile-specific parsing and typed binding (R082)

Expose the qualified SDL-D1 typed path entry, not generic document mutation or a raw cross-model path evaluator. Keep lawful structural Missing separate from explicit nullable value and from inaccessible data; document-path plans remain descriptor- and snapshot-bound. Fixture: the typed path state for an explicit null ancestor is Null, its admitted scalar descendant resolves Missing, and denied inference yields a non-disclosing refusal. Initial projection still accepts only scalar leaves.

## Implementation handoff R088

[Build order and qualification evidence](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ProfileTaggedDocumentSurface and scoped read binding; output supported typed document read intent using shared binder. Verify document family and preserve Missing/Null role; route separately admitted patches only through owning command boundary. Fixture: ordinary lookup cannot become write/JSON adapter by changing projection token; map member and array index remain distinct.

## Paired interface R093 · Q05

[Integration rule Q05](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q05) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md).

Q05 consumer of neutral document request. Verify path profile and exact typed role conversion, then bind against one policy-admitted document/source version without issuer authority from the parser. Fixture: a qualified Member("0") can bind to its member; a different typed Index(0) cannot substitute based on its spelling.

## Implementation acceptance R097-QUERY-15

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D15 typed path contrast. In independently enabled document profile authorize a map containing member "0": Null and preserve typed Member("0") as present. Keep display spelling and change role to Index(0); no implicit member or root fallback. Compare qualified bound role, exact descriptor and outcome; fail/retire read scratch without mutating any document state.

## End-to-end schedule R100-Q07-2

[Implementation schedule Q07](../../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q07) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#end-to-end-schedule-r100-q07-1) · [Step 3](../../../../../crates/samueldb-query/src/execution/document_path.contract.md#end-to-end-schedule-r100-q07-3). Documentary acceptance only; not executed.

Q07 role 2. Bind authorized document mount/descriptor and typed Member("0") under same requested read cut. Distinguish dynamic schema/validated read only where profile qualifies. Control Index(0) against map descriptor or unapproved dependency cannot route into an implicit array/member conversion. On failed bind dispose owned cursor preparation only.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For optional qualified native document read record pinned descriptor authority, typed Member("0") versus Index(0) roles and permitted bound path semantics. Independent map/array oracle distinguishes authorized present Null, absent and invalid/ineligible role under profile. Inferring role from shared spelling, accepting denied dependency as Missing or dispatching write/JSON-compatibility via plain read route blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Receive inert document operation via selected permitted frontend and bind with model/type/policy evidence under shared query core. Preserve typed path and result presence semantics, handing only qualified read UIR or separately authorized command intent to owner. Mismatch in request/role/profile stops before provider; no duplicated document execution runtime, implicit JSON adapters or remapping denied access to Missing.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Bound authorized Member("0") may retrieve an existing document field; Index(0) against map or unauthorized field role must refuse or take the declared typed wrong-container outcome, not a successful Missing inferred by coercion. Drop binder-owned selector/cursor preparation, leave source unchanged. Retry only explicitly corrected typed path and same qualified view or a new admitted read, never automatic JSON-path reinterpretation.

## Local profile reconciliation R121

[Controlling local design](../../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [Per-file source and profile register](../../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Bind the selected document/path grammar to immutable shape/role and exact scoped read context, preserving dedicated Missing and unapproved-type refusals. A default relational NULL predicate does not satisfy a document existence test, and a successful document lookup cannot supply effect authority for JSON Patch or other newer adapters. Lower only the selected documented read role into shared query UIR.

## Release qualification relevance R125

[Named release boundaries](../../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later optional SDL-D1 document reads or separately approved counterpart adapter, not implied by initial typed relation/KV. Require source descriptor/cut, typed path-role and precise Missing/Null handling with predicate-use authority. While gated no automatic JSON-path mode or patch routing; unsupported shape/adapter cannot use equal projection to join a permissive path.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use internal permitted frontend route or optional language-api's inert document shape plus authorized catalog/model/type/security evidence. Query binder owns typed path semantics; separate mutation owner handles qualified patches. No direct document database, JSON vendor adapter or parser implementation dependency. Invalid path role, unsupported mode or cross-scope reference refuses instead of guessing Missing or changing provider.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Under qualified SDL-D1 bind ordered paths o["0"] and o["items"][0] against an approved descriptor containing both typed shapes; an authorized missing array element yields Missing, not explicit Null. Deny traversal of items while holding the same projected alias and source stable: refuse instead of treating it as Missing or scanning for shape. Keep descriptor path-step bindings and independent policy and provider observations.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| REQ-D79B82C4CBE4327372C5-813FFB0E44 | 12 | requirement_group |
| REQ-D79B82C4CBE4327372C5-6D2BA34116 | 17 | requirement_group |
| TEST-D79B82C4CBE4327372C5-A2E94225D0 | 22 | evidence_group |
| TEST-D79B82C4CBE4327372C5-55116AEEF9 | 55 | evidence_group |
| TEST-D79B82C4CBE4327372C5-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: Input ProfileTaggedDocumentSurface and scoped read binding; output supported typed document read intent using shared binder. Verify document family and preserve Missing/Null role; route separately admitted patches only through owning command boundary. Fixture: ordinary lookup cannot become write/JSON adapter by changing projection token; map member and array index remain distinct. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for query; bind declared sibling modules (none planned here), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-D79B82C4CBE4327372C5-813FFB0E44, REQ-D79B82C4CBE4327372C5-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Use internal permitted frontend route or optional language-api's inert document shape plus authorized catalog/model/type/security evidence. Query binder owns typed path semantics; separate mutation owner handles qualified patches. No direct document database, JSON vendor adapter or parser implementation dependency. Invalid path role, unsupported mode or cross-scope reference refuses instead of guessing Missing or changing provider.; existing IDs TEST-D79B82C4CBE4327372C5-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Bound authorized Member("0") may retrieve an existing document field; Index(0) against map or unauthorized field role must refuse or take the declared typed wrong-container outcome, not a successful Missing inferred by coercion. Drop binder-owned selector/cursor preparation, leave source unchanged. Retry only explicitly corrected typed path and same qualified view or a new admitted read, never automatic JSON-path reinterpretation. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: Under qualified SDL-D1 bind ordered paths o["0"] and o["items"][0] against an approved descriptor containing both typed shapes; an authorized missing array element yields Missing, not explicit Null. Deny traversal of items while holding the same projected alias and source stable: refuse instead of treating it as Missing or scanning for shape. Keep descriptor path-step bindings and independent policy and provider observations.; existing IDs TEST-D79B82C4CBE4327372C5-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D79B82C4CBE4327372C5-813FFB0E44, REQ-D79B82C4CBE4327372C5-6D2BA34116 and existing verification identifiers TEST-D79B82C4CBE4327372C5-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Selected document profile and inert surface → authorized typed path binding.

Controlling and related design paths: [query.md](../../../../../docs/implementation/crates/query.md) · [mod.contract.md](../mod.contract.md) · [document_path.contract.md](../../execution/document_path.contract.md).

### Normative behaviour and paired acceptance

**REQ-D79B82C4CBE4327372C5-R153-01.** MUST distinguish Member("0") from Index(0) without coercion

**TEST-D79B82C4CBE4327372C5-R153-01 (NotRun; verifies REQ-D79B82C4CBE4327372C5-R153-01).** NotRun: Bind Member("0") on map {"0":null}, then Index(0); verify typed Null versus wrong-container outcome, not automatic numeric conversion.

**REQ-D79B82C4CBE4327372C5-R153-02.** MUST refuse changing read role into a patch via projection or vendor adapter fallback

**TEST-D79B82C4CBE4327372C5-R153-02 (NotRun; verifies REQ-D79B82C4CBE4327372C5-R153-02).** NotRun: Supply lookup with forged patch opcode in projection role; assert no mutation routing or external vendor fallback.

### Applicability and remaining decisions

Query binding of document path semantics; qualified patches go to their command owner.

**Open before D4:** Bound descriptor/policy and separate command routing remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep document request adapter as query-side typed binding/dispatch seam; syntax remains language-api/SDL. No alternate document path parser or provider ownership may be exposed. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../../docs/implementation/crates/query.md) · [F17.md](../../../../../docs/implementation/features/F17.md) · [F59.md](../../../../../docs/implementation/features/F59.md) · [F62.md](../../../../../docs/implementation/features/F62.md) · [F66.md](../../../../../docs/implementation/features/F66.md).

**REQ-D79B82C4CBE4327372C5-R193-01.** Keep document request adapter as query-side typed binding/dispatch seam; syntax remains language-api/SDL; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-D79B82C4CBE4327372C5-R193-01 (NotRun; verifies REQ-D79B82C4CBE4327372C5-R193-01).** A malformed document request refused by profile cannot reach query path executor by importing this namespace.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** D1 neutral request binding and exact language facade graph.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-DOC1-path-fixture: Bind one approved inert DocumentPath shape to exact supplied doc descriptor, root alias and typed Member/Index routes; preserve literal string "0" vs numeric index, exact aliases and cap. No competing parser/storage.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

For DOC1 only select existing Types edge with separate doc1-typed feature (Types 12 selected source roles including array/map/composite, plus exact 46 inherited roles in coordinated DOC1-TYPED scope). Consume original immutable flat arena views; no baseline Value expansion or CV1, duplicate tree representation or new dependency. Model path uses same approved carrier and resource-owner custody; query fixture selects matching Model and Types branch.

Controlling design references: [query.md](../../../../../docs/implementation/crates/query.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [document_path.contract.md](../../execution/document_path.contract.md) · [document.contract.md](../../../../samueldb-model/src/document/document.contract.md) · [mod.contract.md](../../../../samueldb-model/src/document/mod.contract.md) · [path.contract.md](../../../../samueldb-model/src/document/path.contract.md) · [types.md](../../../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../../../../samueldb-types/Cargo.toml.contract.md) · [lib.contract.md](../../../../samueldb-types/src/lib.contract.md) · [value.contract.md](../../../../samueldb-types/src/value.contract.md) · [type_descriptor.contract.md](../../../../samueldb-types/src/type_descriptor.contract.md) · [map.contract.md](../../../../samueldb-types/src/map.contract.md) · [array.contract.md](../../../../samueldb-types/src/array.contract.md) · [composite.contract.md](../../../../samueldb-types/src/composite.contract.md) · [137-sdl-d1-path-state-and-bounds.md](../../../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md).

**REQ-D79B82C4CBE4327372C5-R196-01.** This language/document/mod role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-D79B82C4CBE4327372C5-R196-01 (NotRun; verifies REQ-D79B82C4CBE4327372C5-R196-01).** Neutral paths ["0"] and [0] stay distinct; incompatible descriptor prefix and duplicate output alias refuse before fixture executor; equivalent typed direct plan matches neutral bind. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-DOC1-path-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/language/document/mod.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-DOC1-path-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D79B82C4CBE4327372C5-R197-01.** Preserve exact approved role crates/samueldb-query/src/language/document/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D79B82C4CBE4327372C5-R197-01 (NotRun; verifies REQ-D79B82C4CBE4327372C5-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/language/document/mod.contract.md membership and scope QUERY-DOC1-path-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected native reference candidate

Verify neutral source and exact typed Member/Index literal mapping via Numeric and Model route validation; no parser or provider. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-D79B82C4CBE4327372C5-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-D79B82C4CBE4327372C5-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.
