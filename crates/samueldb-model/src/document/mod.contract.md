---
document_id: "SDB-DOC-854EDFE887C0CC31F965"
title: "Rust contract: crates/samueldb-model/src/document/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/document/mod.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/document/mod.contract.md"
implementation_path: "crates/samueldb-model/src/document/mod.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-854EDFE887C0CC31F965-813FFB0E44","REQ-854EDFE887C0CC31F965-6D2BA34116","REQ-854EDFE887C0CC31F965-R153-01","REQ-854EDFE887C0CC31F965-R153-02","REQ-854EDFE887C0CC31F965-R193-01","REQ-854EDFE887C0CC31F965-R195-01","REQ-854EDFE887C0CC31F965-R196-01","REQ-854EDFE887C0CC31F965-R197-01"]
test_ids: ["TEST-854EDFE887C0CC31F965-A2E94225D0","TEST-854EDFE887C0CC31F965-9FC8F8A341","TEST-854EDFE887C0CC31F965-462CB555EF","TEST-854EDFE887C0CC31F965-R153-01","TEST-854EDFE887C0CC31F965-R153-02","TEST-854EDFE887C0CC31F965-R193-01","TEST-854EDFE887C0CC31F965-R195-01","TEST-854EDFE887C0CC31F965-R196-01","TEST-854EDFE887C0CC31F965-R197-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P032","P099"]
prior_document_sha256: "06639129f09a3c56cf911b476c9478d78dbf9e098bdc421dbba087deb5bc091f"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0e43125c0356978b6cc98eac74c5d147845416492eb8b785a224eba6cb5d88db"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-854EDFE887C0CC31F965-813FFB0E44","REQ-854EDFE887C0CC31F965-6D2BA34116"],"dependency":["TEST-854EDFE887C0CC31F965-462CB555EF"],"verification":["TEST-854EDFE887C0CC31F965-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-854EDFE887C0CC31F965-R153-01","test":"TEST-854EDFE887C0CC31F965-R153-01","status":"NotRun"},{"requirement":"REQ-854EDFE887C0CC31F965-R153-02","test":"TEST-854EDFE887C0CC31F965-R153-02","status":"NotRun"},{"requirement":"REQ-854EDFE887C0CC31F965-R193-01","test":"TEST-854EDFE887C0CC31F965-R193-01","status":"NotRun"},{"requirement":"REQ-854EDFE887C0CC31F965-R195-01","test":"TEST-854EDFE887C0CC31F965-R195-01","status":"NotRun"},{"requirement":"REQ-854EDFE887C0CC31F965-R196-01","test":"TEST-854EDFE887C0CC31F965-R196-01","status":"NotRun"},{"requirement":"REQ-854EDFE887C0CC31F965-R197-01","test":"TEST-854EDFE887C0CC31F965-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Exact document module exposure and qualified profile graph"}
r195_review: {"disposition":"Proposed design and positive fixture; held below scoped D4 because nested Types representation is not qualified.","remaining_gate":"Nested Document descriptor and actual recursive map/array/composite value carrier not qualified under G1-V Types. Explicit separate Types→Model owner interface, type graph and borrowed/owned nested shape coverage needed before DOC1-path can close."}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact MODEL-DOC1-path-pure typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["MODEL-DOC1-path-pure: D4 scoped; runtime NotRun","QUERY-DOC1-path-fixture: D4 scoped; runtime NotRun","MODEL-DOC1-set-proposal: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/document/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/document/mod.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for model; bind declared sibling modules (document, path, update), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed document and event API boundaries (R082)

Expose read/path and staged update as different operations. A read selector and a successful lookup are not write grants. Conformance checks require application of the same typed patch through the public façade to preserve final-member creation, root Remove refusal and failure atomicity, without letting callers manufacture validated staged documents.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M09-071](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m09-071).

Logical adoption injects authenticated type, source version and typed document image; parser defaults are not restore authority. Restore empty map, empty array and present Null independently; unknown required field representation fails adoption before writable publication rather than becoming Null.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenDocumentAccess takes declared profile, request class, collection identity and an authorized snapshot or writer context. Return explicit validated read or patch entry, never a patch permission from read admission. Fixture SDL-D1 read binding with a valid path cannot use Set; P032 patch requires its own profile plus exact expected revision before source copy or effect construction.

## Paired interface R091 · G11

[Integration rule G11](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g11) · [Counterpart](../../../../crates/samueldb-types/src/map.contract.md).

G11 ← crates/samueldb-types/src/map.contract.md. AdmitDocumentMemberAccess(scopedDocument,validatedMemberMap,boundStep,profile) routes object Member("0") to exact Text key and array Index(0) only to arrays with validated index access. Fixture no automatic coercion from Index(0) to existing text member "0"; permission-denied member cannot yield verified absence status.

## Implementation acceptance R097-MODEL-03

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

Route a qualified SDL-D1 selector for Member("0") over object {"0":7} to exact typed Integer 7; a P032 root Remove submitted to patch entry refuses (use qualified delete), and a read-only selector result is not patch admission. Count scoped read use but zero mutation stages on either refusal, retaining current document and clearing only request-owned scratch.

## End-to-end schedule R100-N04-1

[Implementation schedule N04](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n04) · [Step 2](../../../../crates/samueldb-model/src/document/document.contract.md#end-to-end-schedule-r100-n04-2) · [Step 3](../../../../crates/samueldb-types/src/optional.contract.md#end-to-end-schedule-r100-n04-3). Documentary acceptance only; not executed.

N04 role 1/3 · Admit authorized SDL-D1 document scope for descriptor d6, using a non-mutating read operation. Preserving literal UTF-8/member identities, bind d6's optional Text member p and nullable Text member n before result projection. A read token remains incapable of patch even when caller supplies typed Set; refuse before creating document staging ownership.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R100-N04 capture exact SDL-D1 read admission at pinned descriptor d6, distinct optional p and nullable n roles, and observed entry class. Run an independent typed-state oracle (p omitted, n explicit Null) and try a P032 Set on the already admitted read handle. No writer or patch staging callback is permitted; committing from a typed projection or broadening read visibility on refusal blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Select distinct admitted SDL-D1 read or separately qualified P032 patch route from explicit profile and scoped collection identity before exposing a typed operation boundary. Path and patch logic consume stable descriptor/rights, not provider guesses; caller retains publication decision. Read/write distinction absent or disabled profile blocks routing before a snapshot/patch effect is opened; a read grant never becomes mutation authority.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

An authorized SDL-D1 read with an admitted descriptor returns typed path states; an attempted P032 write through that port refuses before creating private revision staging. Missing path capability is distinct from a valid authorized Missing result. Close the read-owned scope/buffer and retry patch only through separately qualified writer route and an explicit expected revision, never by promoting the prior read token.

## Master clause reconciliation R121 M09-015

[Pinned master clause M09-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L376-L376) · [Reconciliation register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m09-015). Reviewed-partial; design only, runtime NotRun.

Treat JSON-compatible shape as an adapter property, not as the internal authority for typed document admission. Passing an authorized JSON-derived literal to the SDL-D1 read or separately qualified patch route must preserve explicit Null and precise typed values without forcing them through host double or implying support for all JSON Patch operations. Unsupported grammar, precision or path semantics refuses before effects; JSON text of a mutation is inert by default.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-D1 read and separately qualified P032 write dispatch: admit only the explicit operation and descriptor/profile, so successfully validated path data cannot open a writer. Leave unqualified patch route closed without weakening a read or staging a partial revision. Exit with distinct typed read and writer admission/failure fixtures under [136 sdl d1 document and hierarchy profile](../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) and [206 p032 exact document patch](../../../../docs/implementation/206-p032-exact-document-patch.md).

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Keep document façade scoped to declared model dependencies and owner's explicitly admitted read/patch ports. Model provides logical shape/intent and external operation owner provides runtime, profile and writer privileges; no direct frontend, wire, planner or transaction dependency. Lack of write qualification means no mutation route, even when read binding and typed update syntax are independently valid.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-DOC-ROUTE: authorized SDL-D1 read of exact Member("a") in {"a":4} returns the Integer 4. Present that read handle to an otherwise valid P032 Set and require zero writer opening; independently qualified patch must use its own authority. Keep profile/operation dispatch counters and scope refusal as evidence without treating a validated path as mutation proof.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-013 · DocumentRoot](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-013)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | L95: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-854EDFE887C0CC31F965-813FFB0E44 | 12 | requirement_group |
| REQ-854EDFE887C0CC31F965-6D2BA34116 | 17 | requirement_group |
| TEST-854EDFE887C0CC31F965-A2E94225D0 | 22 | evidence_group |
| TEST-854EDFE887C0CC31F965-9FC8F8A341 | 61 | evidence_group |
| TEST-854EDFE887C0CC31F965-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: OpenDocumentAccess takes declared profile, request class, collection identity and an authorized snapshot or writer context. Return explicit validated read or patch entry, never a patch permission from read admission. Fixture SDL-D1 read binding with a valid path cannot use Set; P032 patch requires its own profile plus exact expected revision before source copy or effect construction. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for model; bind declared sibling modules (document, path, update), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-854EDFE887C0CC31F965-813FFB0E44, REQ-854EDFE887C0CC31F965-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: Keep document façade scoped to declared model dependencies and owner's explicitly admitted read/patch ports. Model provides logical shape/intent and external operation owner provides runtime, profile and writer privileges; no direct frontend, wire, planner or transaction dependency. Lack of write qualification means no mutation route, even when read binding and typed update syntax are independently valid.; existing IDs TEST-854EDFE887C0CC31F965-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: An authorized SDL-D1 read with an admitted descriptor returns typed path states; an attempted P032 write through that port refuses before creating private revision staging. Missing path capability is distinct from a valid authorized Missing result. Close the read-owned scope/buffer and retry patch only through separately qualified writer route and an explicit expected revision, never by promoting the prior read token. | Review applicability and completeness |
| Acceptance evidence | L98–103, Implementation evidence packet R134; L102: V134-DOC-ROUTE: authorized SDL-D1 read of exact Member("a") in {"a":4} returns the Integer 4. Present that read handle to an otherwise valid P032 Set and require zero writer opening; independently qualified patch must use its own authority. Keep profile/operation dispatch counters and scope refusal as evidence without treating a validated path as mutation proof.; existing IDs TEST-854EDFE887C0CC31F965-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-854EDFE887C0CC31F965-813FFB0E44, REQ-854EDFE887C0CC31F965-6D2BA34116 and existing verification identifiers TEST-854EDFE887C0CC31F965-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Document façade routes descriptor-bound read and separately admitted patch. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [206-p032-exact-document-patch.md](../../../../docs/implementation/206-p032-exact-document-patch.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [422-r091-paired-failure-and-release-review.md](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [document.contract.md](document.contract.md).

### Normative behaviour and paired acceptance

**REQ-854EDFE887C0CC31F965-R153-01.** MUST gate patch independently of read admission

**TEST-854EDFE887C0CC31F965-R153-01 (NotRun; verifies REQ-854EDFE887C0CC31F965-R153-01).** Valid SDL-D1 read of d1 followed by P032 update without write qualification: read available, update refuses before staging. (NotRun).

**REQ-854EDFE887C0CC31F965-R153-02.** MUST expose declared document/path/update surfaces without implicit provider activation

**TEST-854EDFE887C0CC31F965-R153-02 (NotRun; verifies REQ-854EDFE887C0CC31F965-R153-02).** Import read-only façade with no writer capability; inspect compiled public API and call trace; an unsupported patch cannot acquire writer or parser fallback. (NotRun).

### Applicability and remaining decisions

SDL-D1 and distinct P032. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish document façade routes descriptor-bound read and separately admitted patch under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Expose document descriptor, path evaluation and ordered patch staging as separate model operations. Path readers cannot import the patch publication path by namespace activation. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-854EDFE887C0CC31F965-R193-01.** Expose document descriptor, path evaluation and ordered patch staging as separate model operations; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-854EDFE887C0CC31F965-R193-01 (NotRun; verifies REQ-854EDFE887C0CC31F965-R193-01).** Minimal model profile cannot invoke patch/provider through importing document namespace; enabled path helper still has no writer.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Exact document module exposure and qualified profile graph.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose only immutable document descriptor and typed path helper in DOC1-path. Existing update module and mutation/provider interfaces stay excluded. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Qualification hold: G1-V Types source graph excludes array/composite/map. This role cannot create duplicate recursive Value or directly use the private collection-local1 cell as authority. Hold positive nested path profile until the exact Types-owned descriptor/value interface and approved source/dependency graph are reconciled.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [137-sdl-d1-path-state-and-bounds.md](../../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [document.contract.md](document.contract.md) · [path.contract.md](path.contract.md).

**REQ-854EDFE887C0CC31F965-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim.

**TEST-854EDFE887C0CC31F965-R195-01 (NotRun; verifies REQ-854EDFE887C0CC31F965-R195-01).** Construct valid descriptor and resolve one path through facade; update/commit API cannot be selected by DOC1-path. Actual verification NotRun.

**Design handoff disposition:** Proposed design and positive fixture; held below scoped D4 because nested Types representation is not qualified..

**Remaining gate:** Nested Document descriptor and actual recursive map/array/composite value carrier not qualified under G1-V Types. Explicit separate Types→Model owner interface, type graph and borrowed/owned nested shape coverage needed before DOC1-path can close..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

MODEL-DOC1-path-pure: Expose pure document descriptor/path helpers with exact DOC1-TYPED carrier branch; no generic document storage, update or authority override.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

For DOC1 only select existing Types edge with separate doc1-typed feature (Types 12 selected source roles including array/map/composite, plus exact 46 inherited roles in coordinated DOC1-TYPED scope). Consume original immutable flat arena views; no baseline Value expansion or CV1, duplicate tree representation or new dependency. Model path uses same approved carrier and resource-owner custody; query fixture selects matching Model and Types branch.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [137-sdl-d1-path-state-and-bounds.md](../../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [document.contract.md](document.contract.md) · [path.contract.md](path.contract.md) · [types.md](../../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../../../samueldb-types/Cargo.toml.contract.md) · [lib.contract.md](../../../samueldb-types/src/lib.contract.md) · [value.contract.md](../../../samueldb-types/src/value.contract.md) · [type_descriptor.contract.md](../../../samueldb-types/src/type_descriptor.contract.md) · [map.contract.md](../../../samueldb-types/src/map.contract.md) · [array.contract.md](../../../samueldb-types/src/array.contract.md) · [composite.contract.md](../../../samueldb-types/src/composite.contract.md).

**REQ-854EDFE887C0CC31F965-R196-01.** This document/mod role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-854EDFE887C0CC31F965-R196-01 (NotRun; verifies REQ-854EDFE887C0CC31F965-R196-01).** Selected helper resolves one valid typed leaf via owner borrowed carrier; default G1-V branch cannot expose recursive DocValue or document provider. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact MODEL-DOC1-path-pure typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-model/src/document/mod.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MODEL-DOC1-path-pure; QUERY-DOC1-path-fixture; MODEL-DOC1-set-proposal. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-854EDFE887C0CC31F965-R197-01.** Preserve exact approved role crates/samueldb-model/src/document/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-854EDFE887C0CC31F965-R197-01 (NotRun; verifies REQ-854EDFE887C0CC31F965-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-model/src/document/mod.contract.md membership and scope MODEL-DOC1-path-pure; QUERY-DOC1-path-fixture; MODEL-DOC1-set-proposal with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Expose typed Model fixture route and Set-only selected helper independently.

**REQ-R236-SRC-DOCUMENT-MOD-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-DOCUMENT-MOD-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.


## Revision 237 — shared exact fixture owner admission

Expose declared path qualification under exact selected DOC1 fixture, independent of actual data presence.

The selected Query cell may call this same owner gate under original checked grant; refusal or absent fixture evidence is not a qualified result. Actual release qualification remains independent (NotRun).
