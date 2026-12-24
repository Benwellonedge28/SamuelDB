---
document_id: "SDB-DOC-E8D16186626CB0D4AB54"
title: "Rust contract: crates/samueldb-query/src/language/vector/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/language/vector/mod.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/language/vector/mod.contract.md"
implementation_path: "crates/samueldb-query/src/language/vector/mod.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E8D16186626CB0D4AB54-813FFB0E44","REQ-E8D16186626CB0D4AB54-6D2BA34116","REQ-E8D16186626CB0D4AB54-R153-01","REQ-E8D16186626CB0D4AB54-R153-02","REQ-E8D16186626CB0D4AB54-R193-01","REQ-E8D16186626CB0D4AB54-R196-01","REQ-E8D16186626CB0D4AB54-R197-01"]
test_ids: ["TEST-E8D16186626CB0D4AB54-A2E94225D0","TEST-E8D16186626CB0D4AB54-55116AEEF9","TEST-E8D16186626CB0D4AB54-765BC025D7","TEST-E8D16186626CB0D4AB54-R153-01","TEST-E8D16186626CB0D4AB54-R153-02","TEST-E8D16186626CB0D4AB54-R193-01","TEST-E8D16186626CB0D4AB54-R196-01","TEST-E8D16186626CB0D4AB54-R197-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "54f1d8e03a05783b6614c2a2e39b6002a667909986c17f73f2e083bcc311b31f"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "767e1534fca95a3b4bba124d691a1fcde1b2a26a0a8f3fc96a24dafbf65c9d2c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E8D16186626CB0D4AB54-813FFB0E44","REQ-E8D16186626CB0D4AB54-6D2BA34116"],"dependency":["TEST-E8D16186626CB0D4AB54-765BC025D7"],"verification":["TEST-E8D16186626CB0D4AB54-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-E8D16186626CB0D4AB54-R153-01","test":"TEST-E8D16186626CB0D4AB54-R153-01","status":"NotRun"},{"requirement":"REQ-E8D16186626CB0D4AB54-R153-02","test":"TEST-E8D16186626CB0D4AB54-R153-02","status":"NotRun"},{"requirement":"REQ-E8D16186626CB0D4AB54-R193-01","test":"TEST-E8D16186626CB0D4AB54-R193-01","status":"NotRun"},{"requirement":"REQ-E8D16186626CB0D4AB54-R196-01","test":"TEST-E8D16186626CB0D4AB54-R196-01","status":"NotRun"},{"requirement":"REQ-E8D16186626CB0D4AB54-R197-01","test":"TEST-E8D16186626CB0D4AB54-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"V1 exact binding and selected language façade roles"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-V1-nearest-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-V1-nearest-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/language/vector/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/language/vector/mod.rs` · **Owner:** [query authority](../../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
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

Bind descriptor edition, dimension, exact metric, predicate, and rank bound at the authorized semantic cut. Do not expose approximate candidates as exact results; rank-only metrics must not fabricate comparable materialized scores. Fixture: earlier COS-RANK1 qualification does not permit returning rounded cosine scores, and querying a mismatched dimension refuses before opening index or scanning.

## Implementation handoff R088

[Build order and qualification evidence](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ScopedVectorSurface, requested metric/quality and bound descriptor; output exact or approximate plan only for independently specified profile. Match component, space and ranking contract before candidate dispatch; no hidden fallback. Fixture: rank-only cosine cannot expose distance slot from an L2 profile or advertise exactness over approximate candidates.

## Paired interface R093 · Q27

[Integration rule Q27](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q27) · [Counterpart](../../../../../crates/samueldb-query/src/execution/exact_nearest.contract.md).

Q27 producer of typed exact metric request for execution/exact_nearest where admitted. Supply bound same-space query/shape and explicit rank/distance role after profile and scope checks. Fixture: TOP zero still validates relevant roles; equal dimensions with wrong embedding-space descriptor fails before provider.

## Implementation acceptance R097-QUERY-22

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D22 rank-only versus requested score. In independently admitted COS-RANK1 compare authorized finite compatible vectors and return order-only result. Control request numeric similarity score under same rank-only selector; reject instead of auto-enabling rounded cosine or inventing a score. Preserve exactness/space evidence, dispose heap if no qualified query can proceed.

## End-to-end schedule R102-Q02-2

[Implementation schedule Q02](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#q02) · [Step 1](../../../../../examples/vector/src/main.contract.md#end-to-end-schedule-r102-q02-1) · [Step 3](../../../../../crates/samueldb-query/src/retrieval.contract.md#end-to-end-schedule-r102-q02-3). Documentary acceptance only; not executed.

Q02 role 2. Bind Q02 candidate typed request to exact squared-L2, one frozen same-space Integer descriptor, and allowed tie key. Control switch query's space identity without changing dimensions or values; reject before scoring and discard binder-owned work. Positive bound request contains exact metric/mode/k and authorization roles, not a work-around to approximate or rounded retrieval.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Collect requested exact mode/metric, ordered coordinate descriptor identity, typed query argument and stable tie evidence. Independent binding oracle matches compatible Integer SDL-V1 shape and refuses different model space with same dimension and values, including TOP 0. Implicit conversion to approximate, use of space by display name alone or any provider scoring after refused bind blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Bind explicitly selected metric/exactness against immutable typed descriptor, model space, scope and parameter rights before accessing retrieval port. Deliver qualified bound query roles only, no embedding generation or independent ranking runtime. Wrong space, score role or candidate-quality claim refuses; never choose alternate metric, hosted model or approximate fallback for exact request.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Matching space, quality and metric may bind exact rank or distance operation only in selected qualified profile. Same dimension from wrong embedding space, unsupported score role or exact-to-ANN downgrade refuses prior to candidate provider; retire query-vector scratch. Retry only separately admitted matching exact metric/space or explicit approximate request, never implicit model conversion or zero-cap skipping authorization.

## Master clause reconciliation R120 M09-044

[Pinned master clause M09-044](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L417-L417) · [Reconciliation register](../../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-044). Reviewed-partial; design only, runtime NotRun.

The SDL-V1 dense operand must have verified positive dimension, complete ordered coordinates and declared scalar domain; a sparse index/value carrier cannot stand in for an unverified dense vector. Keep metric semantics in the bound read request with its exact coordinate-space and component-domain authorities. A numeric distance output role is admitted only when the selected metric profile defines authorized representable scoring; ranking-only cosine cannot acquire that field by aliasing a displayed similarity label. Mismatches refuse before scoring even if all vector payloads are syntactically valid.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later separately qualified SDL-V1 exact vector operand/rank claims; optional COS-RANK1 and ANN have distinct gates. Require bound space/dimension/component/metric and authorized ranking/score roles including TOP 0, exact candidate cover and deterministic ties. While disabled refuse vector search rather than use dimension-only matching or choose approximate/inference backend; typed scalar G1-V stays independent.

## Dependency and authority boundary R130

[Complete boundary register](../../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Resolve model/vector descriptor and exact metric/type plus authorization through approved query interfaces, then emit bound roles to retrieval. No direct vector-provider, embedded AI runtime, model inference or ANN library dependency to handle unsupported space. Query owns qualification and publisher owns final release; wrong exactness/score role refuses rather than substitute metric or approximate mode.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Bind SDL-V1 squared-L2 from query vector (0,0) and rows keyed 7 at (1,0) and 3 at (0,1), in the same approved dimension and semantic space; qualified TOP 1 expects key 3 with exact distance 1 if disclosure allowed. Supply a dimension-equal unrelated space; refuse before candidate/scorer activity even without WITH DISTANCE. Keep descriptor and rank-disclosure checks plus separate final result witness.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-016

**Sdl vector exact distance.**

- **Input and exact expected result:** In qualified SDL-V1 use Integer component q=(0,0), candidate A=(N,0), B=(N+1,0), N=18446744073709551616; exact squared distances are N² and N²+2N+1, so A ranks first. Same-dimension unrelated space must still refuse.
- **Scope, failure and reviewer evidence:** An excessive limb/work charge or missing rank-use permission yields no approximate winner or leaked score. Review exact metric/space comparison, grant and publication traces.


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
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L83: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E8D16186626CB0D4AB54-813FFB0E44 | 12 | requirement_group |
| REQ-E8D16186626CB0D4AB54-6D2BA34116 | 17 | requirement_group |
| TEST-E8D16186626CB0D4AB54-A2E94225D0 | 22 | evidence_group |
| TEST-E8D16186626CB0D4AB54-55116AEEF9 | 55 | evidence_group |
| TEST-E8D16186626CB0D4AB54-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: Input ScopedVectorSurface, requested metric/quality and bound descriptor; output exact or approximate plan only for independently specified profile. Match component, space and ranking contract before candidate dispatch; no hidden fallback. Fixture: rank-only cosine cannot expose distance slot from an L2 profile or advertise exactness over approximate candidates. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for query; bind declared sibling modules (none planned here), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-E8D16186626CB0D4AB54-813FFB0E44, REQ-E8D16186626CB0D4AB54-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Resolve model/vector descriptor and exact metric/type plus authorization through approved query interfaces, then emit bound roles to retrieval. No direct vector-provider, embedded AI runtime, model inference or ANN library dependency to handle unsupported space. Query owns qualification and publisher owns final release; wrong exactness/score role refuses rather than substitute metric or approximate mode.; existing IDs TEST-E8D16186626CB0D4AB54-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Matching space, quality and metric may bind exact rank or distance operation only in selected qualified profile. Same dimension from wrong embedding space, unsupported score role or exact-to-ANN downgrade refuses prior to candidate provider; retire query-vector scratch. Retry only separately admitted matching exact metric/space or explicit approximate request, never implicit model conversion or zero-cap skipping authorization. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R133; L96: Bind SDL-V1 squared-L2 from query vector (0,0) and rows keyed 7 at (1,0) and 3 at (0,1), in the same approved dimension and semantic space; qualified TOP 1 expects key 3 with exact distance 1 if disclosure allowed. Supply a dimension-equal unrelated space; refuse before candidate/scorer activity even without WITH DISTANCE. Keep descriptor and rank-disclosure checks plus separate final result witness.; existing IDs TEST-E8D16186626CB0D4AB54-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E8D16186626CB0D4AB54-813FFB0E44, REQ-E8D16186626CB0D4AB54-6D2BA34116 and existing verification identifiers TEST-E8D16186626CB0D4AB54-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Selected vector profile, exact metric/quality and bound space descriptor → qualified retrieval plan.

Controlling and related design paths: [query.md](../../../../../docs/implementation/crates/query.md) · [mod.contract.md](../mod.contract.md) · [retrieval.contract.md](../../retrieval.contract.md) · [exact_nearest.contract.md](../../execution/exact_nearest.contract.md).

### Normative behaviour and paired acceptance

**REQ-E8D16186626CB0D4AB54-R153-01.** MUST refuse same-dimension vector from wrong semantic coordinate space without model conversion

**TEST-E8D16186626CB0D4AB54-R153-01 (NotRun; verifies REQ-E8D16186626CB0D4AB54-R153-01).** NotRun: Select 3-D descriptor A and supply 3-D typed parameter from B; assert refusal before candidate provider.

**REQ-E8D16186626CB0D4AB54-R153-02.** MUST keep exact distance output and rank-only cosine or approximate mode distinct

**TEST-E8D16186626CB0D4AB54-R153-02 (NotRun; verifies REQ-E8D16186626CB0D4AB54-R153-02).** NotRun: Request cosine rank-only plus L2 distance slot; reject unsupported score role, no implicit exact-to-ANN fallback.

### Applicability and remaining decisions

Typed query vector binding, not model inference, ANN library or vector provider ownership.

**Open before D4:** Profile-specific metric and descriptor/provider qualification remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Expose neutral typed vector search binding seam; parser/source aliases do not qualify metric or index. Exact requests cannot silently activate approximate fallback. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../../docs/implementation/crates/query.md) · [F17.md](../../../../../docs/implementation/features/F17.md) · [F59.md](../../../../../docs/implementation/features/F59.md) · [F62.md](../../../../../docs/implementation/features/F62.md) · [F66.md](../../../../../docs/implementation/features/F66.md).

**REQ-E8D16186626CB0D4AB54-R193-01.** Expose neutral typed vector search binding seam; parser/source aliases do not qualify metric or index; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-E8D16186626CB0D4AB54-R193-01 (NotRun; verifies REQ-E8D16186626CB0D4AB54-R193-01).** Exact request with unsupported metric cannot bind via vector facade by substituting cosine.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** V1 exact binding and selected language façade roles.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-V1-nearest-fixture: Bind inert SEARCH NEAREST shape to supplied exact collection/field/space descriptor, matching explicitly typed target and k/projection/distance roles before invoking fixture exact rank. No model inference or live namespace lookup.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../../docs/implementation/crates/query.md) · [133-sdl-v1-reference-scoring-and-ranking.md](../../../../../docs/implementation/133-sdl-v1-reference-scoring-and-ranking.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [exact_nearest.contract.md](../../execution/exact_nearest.contract.md) · [retrieval.contract.md](../../retrieval.contract.md) · [132-sdl-v1-exact-vector-profile.md](../../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md).

**REQ-E8D16186626CB0D4AB54-R196-01.** This language/vector/mod role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-E8D16186626CB0D4AB54-R196-01 (NotRun; verifies REQ-E8D16186626CB0D4AB54-R196-01).** Target with same dimension different space rejects even k=0; valid neutral shape binds one exact plan and matches direct typed fixture result. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-V1-nearest-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/language/vector/mod.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-V1-nearest-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E8D16186626CB0D4AB54-R197-01.** Preserve exact approved role crates/samueldb-query/src/language/vector/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-E8D16186626CB0D4AB54-R197-01 (NotRun; verifies REQ-E8D16186626CB0D4AB54-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/language/vector/mod.contract.md membership and scope QUERY-V1-nearest-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected native reference candidate

Bind exact neutral names and explicit target/top parameters to Model-compatible embedding space and independent distance disclosure. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-E8D16186626CB0D4AB54-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-E8D16186626CB0D4AB54-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.
