---
document_id: "SDB-DOC-9244710E9F0D07663DDF"
title: "Rust contract: crates/samueldb-model/src/document/document.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/document/document.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/document/document.contract.md"
implementation_path: "crates/samueldb-model/src/document/document.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9244710E9F0D07663DDF-813FFB0E44","REQ-9244710E9F0D07663DDF-6D2BA34116","REQ-9244710E9F0D07663DDF-R153-01","REQ-9244710E9F0D07663DDF-R153-02","REQ-9244710E9F0D07663DDF-R193-01","REQ-9244710E9F0D07663DDF-R195-01","REQ-9244710E9F0D07663DDF-R196-01","REQ-9244710E9F0D07663DDF-R197-01"]
test_ids: ["TEST-9244710E9F0D07663DDF-A2E94225D0","TEST-9244710E9F0D07663DDF-1559B87472","TEST-9244710E9F0D07663DDF-462CB555EF","TEST-9244710E9F0D07663DDF-R153-01","TEST-9244710E9F0D07663DDF-R153-02","TEST-9244710E9F0D07663DDF-R193-01","TEST-9244710E9F0D07663DDF-R195-01","TEST-9244710E9F0D07663DDF-R196-01","TEST-9244710E9F0D07663DDF-R197-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "dbfed78af0e00eec0574cc7f2cd7b939284c94bd30aab3f6126e604bfb99cdf3"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f292aa3e6edbc37905ba1bd4c5291933687ac34d9e4b0ac65face433c93575ae"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-9244710E9F0D07663DDF-813FFB0E44","REQ-9244710E9F0D07663DDF-6D2BA34116"],"dependency":["TEST-9244710E9F0D07663DDF-462CB555EF"],"verification":["TEST-9244710E9F0D07663DDF-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-9244710E9F0D07663DDF-R153-01","test":"TEST-9244710E9F0D07663DDF-R153-01","status":"NotRun"},{"requirement":"REQ-9244710E9F0D07663DDF-R153-02","test":"TEST-9244710E9F0D07663DDF-R153-02","status":"NotRun"},{"requirement":"REQ-9244710E9F0D07663DDF-R193-01","test":"TEST-9244710E9F0D07663DDF-R193-01","status":"NotRun"},{"requirement":"REQ-9244710E9F0D07663DDF-R195-01","test":"TEST-9244710E9F0D07663DDF-R195-01","status":"NotRun"},{"requirement":"REQ-9244710E9F0D07663DDF-R196-01","test":"TEST-9244710E9F0D07663DDF-R196-01","status":"NotRun"},{"requirement":"REQ-9244710E9F0D07663DDF-R197-01","test":"TEST-9244710E9F0D07663DDF-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Document descriptor/field identity and catalog-approved evolution"}
r195_review: {"disposition":"Proposed design and positive fixture; held below scoped D4 because nested Types representation is not qualified.","remaining_gate":"Nested Document descriptor and actual recursive map/array/composite value carrier not qualified under G1-V Types. Explicit separate Types→Model owner interface, type graph and borrowed/owned nested shape coverage needed before DOC1-path can close."}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact MODEL-DOC1-path-pure typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["MODEL-DOC1-path-pure: D4 scoped; runtime NotRun","QUERY-DOC1-path-fixture: D4 scoped; runtime NotRun","MODEL-DOC1-set-proposal: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/document/document.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/document/document.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed fields, identity and catalog epoch → qualified descriptor/evolution or projected value

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check scope/types/defaults/constraints and attach catalog epoch; descriptor does not publish core decision

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StaleSchema or ConstraintViolation before change

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Rename preserves identity while incompatible schema/provider refuses silent retyping
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact source and dialect boundary (R078)

Detect duplicate decoded keys before staging, preserve declared exact UTF-8 identity and original array ordinals. An escape spelling of an existing key refuses; byte-distinct Unicode keys under binary identity remain distinct.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-014](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-014), [M09-015](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-015), [M09-016](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-016).

A qualified document shape admits explicitly typed arrays and member maps recursively; schema-less mode relaxes field-schema checking, not duplicate canonical member names or resource bounds. Certified JSON interchange may preserve exact numbers and distinguish present null/member omission, but it must refuse an unsupported value rather than write a stringified surrogate. Validate nested structure before reserving a revision.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ValidateDocumentRevision takes a scoped collection descriptor, exact document payload and grant. Verify registered representation and schema edition, walk containers with exact member identity and checked count/depth, then bind a fully checked immutable revision to its logical document ID; this object cannot publish itself. Fixture object {"x":null} under nullable x validates a present Null, while absence of required x or repeated x refuses before constructing a usable revision.

## Paired interface R090 · A04

[Integration rule A04](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a04) · [Counterpart](../../../../crates/samueldb-model/src/document/update.contract.md).

A04 → crates/samueldb-model/src/document/update.contract.md. PinDocumentForMutation(modelDescriptor,scopedKey,expectedRevision,readEvidence) validates and captures exact base identity/schema and gives immutable full document plus writer-independent pin, never a write claim. Fixture source revision 7 is eligible for stage against its shape; a changed head or same document bytes under revision 8 does not manufacture the old write precondition.

## Implementation acceptance R097-MODEL-02

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

In qualified SDL-D1 descriptor nullable member n is allowed independently of optional member p. With document {"n":null}, authorized projection obtains explicit Null at n and appropriate Missing at omitted p; a repeated exact member n, even with identical value, fails canonical shape validation. Assert one immutable valid revision only, no ownership of a partial invalid document or replacement of old revision.

## End-to-end schedule R100-N04-2

[Implementation schedule N04](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n04) · [Step 1](../../../../crates/samueldb-model/src/document/mod.contract.md#end-to-end-schedule-r100-n04-1) · [Step 3](../../../../crates/samueldb-types/src/optional.contract.md#end-to-end-schedule-r100-n04-3). Documentary acceptance only; not executed.

N04 role 2/3 · Resolve exact authorized doc@d6 with n=Null and p absent. Verify canonical member uniqueness and schema before producing a frozen view. If competing revision changes n to Text(""), retain authorized original snapshot under policy, never rebind following projection to the latest payload; scope revocation means no released view rather than silent substitution.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-N04 record scoped document ID/revision, d6 descriptor and held cut, plus independently expected direct states n=Null and p=Missing. Publish a newer revision n=Present(empty Text) during the check; observed authorized pinned view must keep old n=Null or explicitly refuse under current rights, never rebind to empty Text. Duplicated keys, hidden-field disclosure or any returned canceled view block signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require pinned logical collection/revision, authorized descriptor and typed shape evidence from the model caller. Verify member uniqueness and full declared shape using shared type rules, preserving null/missing distinctions, then hand an immutable document proposal/view to owning operation. Missing schema proof or required member blocks normal value admission; model owns logical document, not codec recovery, defaults, staging IO or root publication.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Authorized optional p absent and explicitly nullable n=Null are distinct; required member missing in an otherwise present object or duplicate member key invalidates candidate document. Drop invalid private revision/rows with no publish, and a changed current revision never updates a pinned view by reinterpretation. Retry requires exact admitted descriptor/cut and fully validated typed shape, not placeholder Null or copying a denied member.

## Master clause reconciliation R120 M09-014

[Pinned master clause M09-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L375-L375) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-014). Reviewed-partial; design only, runtime NotRun.

Keep nested document structure and scope independent from textual serialization: validate subcontainers with checked depth/member/element budgets and unique exact keys before handing out any complete document value. A valid optional absent parent yields traversal Missing only when allowed; a present malformed child cannot be skipped to satisfy a projection by default. Report insufficient grant without certifying unexamined suffix and retain prior immutable revision unchanged.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-D1 typed hierarchical document profile: exact registered shape, member uniqueness, context and authorization are independent of generic scalar codec validity. Reject unsupported paths or invalid required-member shape without silently repairing Null/Missing. Exit with positive scoped immutable document and negative malformed/omitted/denied shape evidence in [136 sdl d1 document and hierarchy profile](../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) and [137 sdl d1 path state and bounds](../../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md).

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use types/schema/catalog/core/error for scoped immutable document shape, member identity and presence; checked canonical encoding/spans can arrive from caller without model importing encoding or storage. Document validates and returns logical document/revision basis, not writer effects. Missing member proof or authoritative descriptor refuses transfer, not silent repair by loading a newer document or choosing permissive decoder.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-DOC-SHAPE: qualified nested document has required object "m" containing optional "x" and nullable "n"; document with {"m":{"n":null}} validates pinnings while "m" as Integer or duplicate "n" refuses full shape. Independent named-field oracle distinguishes nested Null and absent x. Retain stable schema/revision identity, checked output and both negative controls with no staged alternate document.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-006 · DocumentObject](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-006)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Exact source and dialect boundary (R078) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L71: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L27: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9244710E9F0D07663DDF-813FFB0E44 | 12 | requirement_group |
| REQ-9244710E9F0D07663DDF-6D2BA34116 | 17 | requirement_group |
| TEST-9244710E9F0D07663DDF-A2E94225D0 | 22 | evidence_group |
| TEST-9244710E9F0D07663DDF-1559B87472 | 61 | evidence_group |
| TEST-9244710E9F0D07663DDF-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: ValidateDocumentRevision takes a scoped collection descriptor, exact document payload and grant. Verify registered representation and schema edition, walk containers with exact member identity and checked count/depth, then bind a fully checked immutable revision to its logical document ID; this object cannot publish itself. Fixture object {"x":null} under nullable x validates a present Null, while absence of required x or repeated x refuses before constructing a usable revision. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check scope/types/defaults/constraints and attach catalog epoch; descriptor does not publish core decision; existing IDs REQ-9244710E9F0D07663DDF-813FFB0E44, REQ-9244710E9F0D07663DDF-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: Use types/schema/catalog/core/error for scoped immutable document shape, member identity and presence; checked canonical encoding/spans can arrive from caller without model importing encoding or storage. Document validates and returns logical document/revision basis, not writer effects. Missing member proof or authoritative descriptor refuses transfer, not silent repair by loading a newer document or choosing permissive decoder.; existing IDs TEST-9244710E9F0D07663DDF-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: Authorized optional p absent and explicitly nullable n=Null are distinct; required member missing in an otherwise present object or duplicate member key invalidates candidate document. Drop invalid private revision/rows with no publish, and a changed current revision never updates a pinned view by reinterpretation. Retry requires exact admitted descriptor/cut and fully validated typed shape, not placeholder Null or copying a denied member. | Review applicability and completeness |
| Acceptance evidence | L98–103, Implementation evidence packet R134; L102: V134-DOC-SHAPE: qualified nested document has required object "m" containing optional "x" and nullable "n"; document with {"m":{"n":null}} validates pinnings while "m" as Integer or duplicate "n" refuses full shape. Independent named-field oracle distinguishes nested Null and absent x. Retain stable schema/revision identity, checked output and both negative controls with no staged alternate document.; existing IDs TEST-9244710E9F0D07663DDF-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-9244710E9F0D07663DDF-813FFB0E44, REQ-9244710E9F0D07663DDF-6D2BA34116 and existing verification identifiers TEST-9244710E9F0D07663DDF-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Document shape, member identities and pinned catalog epoch → typed logical document. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [137-sdl-d1-path-state-and-bounds.md](../../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [update.contract.md](update.contract.md).

### Normative behaviour and paired acceptance

**REQ-9244710E9F0D07663DDF-R153-01.** MUST distinguish absent required member from explicit nullable value

**TEST-9244710E9F0D07663DDF-R153-01 (NotRun; verifies REQ-9244710E9F0D07663DDF-R153-01).** Schema requires nullable field x; {} refuses, {x:NULL} valid when admitted. (NotRun).

**REQ-9244710E9F0D07663DDF-R153-02.** MUST preserve distinct member identities through authorized rename

**TEST-9244710E9F0D07663DDF-R153-02 (NotRun; verifies REQ-9244710E9F0D07663DDF-R153-02).** Rename field F7 old→new under edition e2; old e1 snapshot still targets F7 with old name; recreated name F8 cannot substitute. (NotRun).

### Applicability and remaining decisions

Later SDL-D1 typed hierarchy. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish document shape, member identities and pinned catalog epoch under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Capture immutable document identity and catalog epoch with each validated staged representation. Schema migration preserves unchanged field identity independently of spelling; unknown old field identity is not a guessed rename. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-9244710E9F0D07663DDF-R193-01.** Capture immutable document identity and catalog epoch with each validated staged representation; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-9244710E9F0D07663DDF-R193-01 (NotRun; verifies REQ-9244710E9F0D07663DDF-R193-01).** Given two equally named fields from different catalog epochs, old version cannot be rebound by spelling alone; authorized migration retains the nominated ID.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Document descriptor/field identity and catalog-approved evolution.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate supplied exact immutable document descriptor and typed tree, preserving field identity, optionality/nullability and unique raw UTF-8 member names. Do not choose field descriptor by matching data shape. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Qualification hold: G1-V Types source graph excludes array/composite/map. This role cannot create duplicate recursive Value or directly use the private collection-local1 cell as authority. Hold positive nested path profile until the exact Types-owned descriptor/value interface and approved source/dependency graph are reconciled.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [137-sdl-d1-path-state-and-bounds.md](../../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [mod.contract.md](mod.contract.md) · [path.contract.md](path.contract.md).

**REQ-9244710E9F0D07663DDF-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim.

**TEST-9244710E9F0D07663DDF-R195-01 (NotRun; verifies REQ-9244710E9F0D07663DDF-R195-01).** Fixture object n={{k:"v"}} validates exact declared member/child type; duplicate k or wrong typed value on required field fails immutable material validation. Actual verification NotRun.

**Design handoff disposition:** Proposed design and positive fixture; held below scoped D4 because nested Types representation is not qualified..

**Remaining gate:** Nested Document descriptor and actual recursive map/array/composite value carrier not qualified under G1-V Types. Explicit separate Types→Model owner interface, type graph and borrowed/owned nested shape coverage needed before DOC1-path can close..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

MODEL-DOC1-path-pure: Consume Types-owned immutable DocDescriptor/DocValue, validate paired descriptor identity and declared complete fixture; no new recursive Value or schema registry. Use original owner constructors rather than accepting raw map records.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

For DOC1 only select existing Types edge with separate doc1-typed feature (Types 12 selected source roles including array/map/composite, plus exact 46 inherited roles in coordinated DOC1-TYPED scope). Consume original immutable flat arena views; no baseline Value expansion or CV1, duplicate tree representation or new dependency. Model path uses same approved carrier and resource-owner custody; query fixture selects matching Model and Types branch.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [137-sdl-d1-path-state-and-bounds.md](../../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [mod.contract.md](mod.contract.md) · [path.contract.md](path.contract.md) · [types.md](../../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../../../samueldb-types/Cargo.toml.contract.md) · [lib.contract.md](../../../samueldb-types/src/lib.contract.md) · [value.contract.md](../../../samueldb-types/src/value.contract.md) · [type_descriptor.contract.md](../../../samueldb-types/src/type_descriptor.contract.md) · [map.contract.md](../../../samueldb-types/src/map.contract.md) · [array.contract.md](../../../samueldb-types/src/array.contract.md) · [composite.contract.md](../../../samueldb-types/src/composite.contract.md).

**REQ-9244710E9F0D07663DDF-R196-01.** This document/document role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-9244710E9F0D07663DDF-R196-01 (NotRun; verifies REQ-9244710E9F0D07663DDF-R196-01).** Required child absent in present object rejected by complete Types constructor; valid optional absent and explicit Null remain distinct paired descriptor states. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact MODEL-DOC1-path-pure typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-model/src/document/document.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MODEL-DOC1-path-pure; QUERY-DOC1-path-fixture; MODEL-DOC1-set-proposal. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-9244710E9F0D07663DDF-R197-01.** Preserve exact approved role crates/samueldb-model/src/document/document.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-9244710E9F0D07663DDF-R197-01 (NotRun; verifies REQ-9244710E9F0D07663DDF-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-model/src/document/document.contract.md membership and scope MODEL-DOC1-path-pure; QUERY-DOC1-path-fixture; MODEL-DOC1-set-proposal with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Bind exact immutable supplied scope, identity, revision and descriptor identity to original Types-owned arena under same Resource custody.

**REQ-R236-SRC-DOCUMENT-DOCUMENT-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-DOCUMENT-DOCUMENT-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.
