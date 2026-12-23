---
document_id: "SDB-DOC-B8B695C9B8126A8107E8"
title: "Rust contract: crates/samueldb-model/src/document/path.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/document/path.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/document/path.contract.md"
implementation_path: "crates/samueldb-model/src/document/path.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B8B695C9B8126A8107E8-9E73E878F3","REQ-B8B695C9B8126A8107E8-53D0C7ED15","REQ-B8B695C9B8126A8107E8-R153-01","REQ-B8B695C9B8126A8107E8-R153-02","REQ-B8B695C9B8126A8107E8-R165-01","REQ-B8B695C9B8126A8107E8-R193-01","REQ-B8B695C9B8126A8107E8-R195-01","REQ-B8B695C9B8126A8107E8-R196-01","REQ-B8B695C9B8126A8107E8-R197-01"]
test_ids: ["TEST-B8B695C9B8126A8107E8-2B1D6194EB","TEST-B8B695C9B8126A8107E8-1407B53B47","TEST-B8B695C9B8126A8107E8-97D40E00E0","TEST-B8B695C9B8126A8107E8-R153-01","TEST-B8B695C9B8126A8107E8-R153-02","TEST-B8B695C9B8126A8107E8-R165-01","TEST-B8B695C9B8126A8107E8-R193-01","TEST-B8B695C9B8126A8107E8-R195-01","TEST-B8B695C9B8126A8107E8-R196-01","TEST-B8B695C9B8126A8107E8-R197-01"]
referenced_requirement_ids: ["F15","F16","F38","F39"]
prior_document_sha256: "bd0119150caf66f6555bf33a5a282d0d873806297783187048b27f608807a365"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bbb53b0dfc105fe1667820861087213d530f04316ffcf661443ef51761e07600"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-B8B695C9B8126A8107E8-9E73E878F3","REQ-B8B695C9B8126A8107E8-53D0C7ED15"],"dependency":["TEST-B8B695C9B8126A8107E8-97D40E00E0"],"verification":["TEST-B8B695C9B8126A8107E8-97D40E00E0"]}}
paired_requirement_tests: [{"requirement":"REQ-B8B695C9B8126A8107E8-R153-01","test":"TEST-B8B695C9B8126A8107E8-R153-01","status":"NotRun"},{"requirement":"REQ-B8B695C9B8126A8107E8-R153-02","test":"TEST-B8B695C9B8126A8107E8-R153-02","status":"NotRun"},{"requirement":"REQ-B8B695C9B8126A8107E8-R165-01","test":"TEST-B8B695C9B8126A8107E8-R165-01","status":"NotRun"},{"requirement":"REQ-B8B695C9B8126A8107E8-R193-01","test":"TEST-B8B695C9B8126A8107E8-R193-01","status":"NotRun"},{"requirement":"REQ-B8B695C9B8126A8107E8-R195-01","test":"TEST-B8B695C9B8126A8107E8-R195-01","status":"NotRun"},{"requirement":"REQ-B8B695C9B8126A8107E8-R196-01","test":"TEST-B8B695C9B8126A8107E8-R196-01","status":"NotRun"},{"requirement":"REQ-B8B695C9B8126A8107E8-R197-01","test":"TEST-B8B695C9B8126A8107E8-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"SDL-D1 path presence and descriptor/authorization semantics"}
r195_review: {"disposition":"Proposed design and positive fixture; held below scoped D4 because nested Types representation is not qualified.","remaining_gate":"Nested Document descriptor and actual recursive map/array/composite value carrier not qualified under G1-V Types. Explicit separate Types→Model owner interface, type graph and borrowed/owned nested shape coverage needed before DOC1-path can close."}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact MODEL-DOC1-path-pure typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["MODEL-DOC1-path-pure: D4 scoped; runtime NotRun","QUERY-DOC1-path-fixture: D4 scoped; runtime NotRun","MODEL-DOC1-set-proposal: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/document/path.rs

**Revision 030 model seam:** Qualified SDL-D1 traversal retains Missing and explicit Null distinctly. Malformed required data and denied path components do not become valid path state. [Acceptance](../../../../docs/implementation/140-sdl-document-kv-fixtures-and-paths.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/document/path.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bound typed path and authorized canonical document → checked selector or distinct Missing/NULL/value result.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Preserve native Member and Index roles, validate bounds, and create no implicit objects or arrays. Decode textual escape forms only at qualified adapter boundaries.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject malformed escape, invalid index or unsupported path before applying a document mutation.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A fixture selects a map key containing a literal slash through its qualified escaped path and distinguishes its NULL from an absent sibling.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed document and event API boundaries (R082)

Native typed Member(0 as text) and Index(0 as integer) remain distinct; escape decoding belongs only to an explicitly qualified textual adapter. An empty typed path addresses the root, while one empty-text member addresses its named member. Do not try an alternate container interpretation, normalize Unicode or synthesize intermediate containers on mismatch.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ResolveBoundPath takes one descriptor-qualified typed member/index route and one pinned authorized document. Check each step's permission before disclosing container evidence; validate shape then compare exact indices with length before host conversion. A direct nullable parent can yield Null; descent through it yields Missing only when permitted. Fixture Member("0") on an object is distinct from Index(0) on an array, and denied parent cannot yield Missing.

## Paired interface R089 · N04

[Integration rule N04](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n04) · [Counterpart](../../../../crates/samueldb-types/src/optional.contract.md).

N04 ← crates/samueldb-types/src/optional.contract.md. WalkDocumentPath(authorizedDescriptor,pinnedDocument,steps) checks path and rights before consulting actual presence. A direct named nullable parent returns Null; a known descendant under that nullable parent yields Missing per SDL-D1, not Null even when the leaf is required on a present parent. Fixture malformed present object missing a required leaf is integrity failure, and denied parent cannot yield either absence state.

## Implementation acceptance R096-MODEL-01

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under SDL-D1 bind an authorized nullable record member n with required typed child k in the non-null shape. For document n=Null, direct n is explicit typed Null and n.k is Missing; if n is present as {} then missing required k is an integrity refusal. Compare distinct states, no unauthorized field/shape disclosure, and verify a denied prefix/canceled traversal releases all owned lookup scratch without a successful projection.

## End-to-end schedule R098-N04-2

[Implementation schedule N04](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n04) · [Step 1](../../../../crates/samueldb-types/src/map.contract.md#end-to-end-schedule-r098-n04-1) · [Step 3](../../../../crates/samueldb-model/src/document/update.contract.md#end-to-end-schedule-r098-n04-3). Documentary acceptance only; not executed.

N04 role 2/3 · Bind route [Member("0"),Index(1)] under pinned docK@7 and exact qualified path syntax; it identifies B, while [Index(0)] cannot reinterpret the object as an array. Scope denial on first step returns non-disclosing refusal and no validated route; complete route is still not a write or view of a newer document revision.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R098-N04 capture exact ordered path steps Member("0"),Index(1), docK@7 and applicable scoped shape. Independent fixture array [A,B,C] yields B, while Index(0) as the first step is invalid against the object; a denied member must not be exposed as Missing. Require evidence of no lookup into denied subtree and no returned validated resolver token on refusal.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Consume immutable scoped document/descriptor, typed Member/Index steps and current existence/disclosure rights. Bind each step before inspecting nested value, compare exact bounds and return Present/Null/Missing only when qualified by structure and eligibility. Missing shape authority or hidden path refuses without replacing it with authorized Missing; no string-to-index coercion or path-as-permission for mutation.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A valid declared descendant under an allowed absent optional parent can be Missing, while forbidden prefix is non-disclosing refusal and an existing malformed required container is integrity refusal. Never convert one to another based on failed traversal. Discard private result/offset scratch; retry must rebind exact path and scope when required, not probe alternate shape or expose prefix details.

## Master clause reconciliation R119 M09-017

[Pinned master clause M09-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L378-L378) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-017). Reviewed-partial; design only, runtime NotRun.

Path binding keeps explicit Member(key) and Index(n) so an object member "00" never becomes array index zero. Validate authorized descriptor step kind and exact nonnegative index against length before host-size conversion. A known optional parent permits Missing descendants per profile; a present wrong-shaped value or required missing member is invalid document evidence, and a hidden step cannot return Missing merely because extent was unavailable.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-D1 typed document path: exact typed Member/Index and authorized prefix are prerequisites before read projection; Missing, explicit Null and denied existence must not collapse. Out-of-profile shape or hidden member refuses without inferred absence or patch ability. Exit with scoped nested path, Unicode identity and malformed/hidden negative controls in [137 sdl d1 path state and bounds](../../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md).

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use declared types/schema/catalog/core/error seams for qualified exact document shape and scoped read identity supplied by owner. Model resolves typed Member/Index and presence; it need not depend on encoding/parser/query to reinterpret spelling or open another representation. Unknown path descriptor or denied prefix blocks qualified projection without turning it into Missing or broadening read scope.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-DOC-PATH-ROLE: qualified nullable member p is explicit Null and its known descendant p.k is Missing, while resolving denied p cannot report either state. For authorized arrays a valid index equal to length yields Missing; Member("0") never guesses that index. Retain descriptor and independent typed-state truth table, observed permission order and no leaked subtree membership.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-007 · DocumentArray](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-007)
- [TYPE-STR-014 · DocumentPath](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-014)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R115 | Review section |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L81: Release qualification relevance R124 | Review section |
| Observability | L57: Implementation sign-off evidence R106 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-B8B695C9B8126A8107E8-9E73E878F3 | 14 | requirement_group |
| REQ-B8B695C9B8126A8107E8-53D0C7ED15 | 19 | requirement_group |
| TEST-B8B695C9B8126A8107E8-2B1D6194EB | 24 | evidence_group |
| TEST-B8B695C9B8126A8107E8-1407B53B47 | 57 | evidence_group |
| TEST-B8B695C9B8126A8107E8-97D40E00E0 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R087; L38: ResolveBoundPath takes one descriptor-qualified typed member/index route and one pinned authorized document. Check each step's permission before disclosing container evidence; validate shape then compare exact indices with length before host conversion. A direct nullable parent can yield Null; descent through it yields Missing only when permitted. Fixture Member("0") on an object is distinct from Index(0) on an array, and denied parent cannot yield Missing. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Preserve native Member and Index roles, validate bounds, and create no implicit objects or arrays. Decode textual escape forms only at qualified adapter boundaries.; existing IDs REQ-B8B695C9B8126A8107E8-9E73E878F3, REQ-B8B695C9B8126A8107E8-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R128; L92: Use declared types/schema/catalog/core/error seams for qualified exact document shape and scoped read identity supplied by owner. Model resolves typed Member/Index and presence; it need not depend on encoding/parser/query to reinterpret spelling or open another representation. Unknown path descriptor or denied prefix blocks qualified projection without turning it into Missing or broadening read scope.; existing IDs TEST-B8B695C9B8126A8107E8-97D40E00E0 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R115; L74: A valid declared descendant under an allowed absent optional parent can be Missing, while forbidden prefix is non-disclosing refusal and an existing malformed required container is integrity refusal. Never convert one to another based on failed traversal. Discard private result/offset scratch; retry must rebind exact path and scope when required, not probe alternate shape or expose prefix details. | Review applicability and completeness |
| Acceptance evidence | L94–99, Implementation evidence packet R134; L98: V134-DOC-PATH-ROLE: qualified nullable member p is explicit Null and its known descendant p.k is Missing, while resolving denied p cannot report either state. For authorized arrays a valid index equal to length yields Missing; Member("0") never guesses that index. Retain descriptor and independent typed-state truth table, observed permission order and no leaked subtree membership.; existing IDs TEST-B8B695C9B8126A8107E8-97D40E00E0 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-B8B695C9B8126A8107E8-9E73E878F3, REQ-B8B695C9B8126A8107E8-53D0C7ED15 and existing verification identifiers TEST-B8B695C9B8126A8107E8-97D40E00E0 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed Member/Index sequence and authorized document → scoped value, Missing or refusal. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [137-sdl-d1-path-state-and-bounds.md](../../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) · [140-sdl-document-kv-fixtures-and-paths.md](../../../../docs/implementation/140-sdl-document-kv-fixtures-and-paths.md) · [420-r089-paired-interface-consistency-review.md](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [update.contract.md](update.contract.md).

### Normative behaviour and paired acceptance

**REQ-B8B695C9B8126A8107E8-R153-01.** MUST preserve Member versus Index semantics without implicit creation

**TEST-B8B695C9B8126A8107E8-R153-01 (NotRun; verifies REQ-B8B695C9B8126A8107E8-R153-01).** Map key "0" resolves as Member("0"); Index(0) against same map refuses; no object created. (NotRun).

**REQ-B8B695C9B8126A8107E8-R153-02.** MUST check authorization at each traversed prefix before revealing absence

**TEST-B8B695C9B8126A8107E8-R153-02 (NotRun; verifies REQ-B8B695C9B8126A8107E8-R153-02).** null-valued visible sibling and hidden subtree requested with absent nested member: visible returns NULL, hidden refuses without reporting Missing. (NotRun).

### Applicability and remaining decisions

Later SDL-D1. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish typed member/index sequence and authorized document under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [136-sdl-d1-document-and-hierarchy-profile.md](../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [206-p032-exact-document-patch.md](../../../../docs/implementation/206-p032-exact-document-patch.md) · [217-p033-document-schema-evolution.md](../../../../docs/implementation/217-p033-document-schema-evolution.md).

**REQ-B8B695C9B8126A8107E8-R165-01.** Path resolution MUST distinguish absent member/index under the expected container from wrong traversal container and typed NULL at the endpoint, and leave native typed role unchanged through adapter resolution.

**TEST-B8B695C9B8126A8107E8-R165-01 (NotRun; verifies REQ-B8B695C9B8126A8107E8-R165-01).** NotRun: Member '0' on a map returns present NULL; Index 0 on that same map refuses wrong container; absent sibling returns Missing, without creating containers.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Walk only authorized descriptor-qualified steps. Track whether an intermediate container is legitimately absent or null, or present and malformed. A qualified descendant behind an absent/nullable parent yields Missing according to SDL-D1 even when that child is required on a present object; a required child missing from a present object is integrity failure. Out-of-range legal array index yields Missing. Explicit terminal Null remains distinct. Test requested sibling paths independently and preserve the same pinned descriptor and source.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [140-sdl-document-kv-fixtures-and-paths.md](../../../../docs/implementation/140-sdl-document-kv-fixtures-and-paths.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md).

**REQ-B8B695C9B8126A8107E8-R193-01.** The resolver MUST distinguish legitimately unreachable descendants from invalid present containers with required children; denied traversal MUST NOT report either Missing or Null.

**TEST-B8B695C9B8126A8107E8-R193-01 (NotRun; verifies REQ-B8B695C9B8126A8107E8-R193-01).** For a qualified object member n nullable with required child k, n=Null gives Null for n and Missing for n.k; n={} gives integrity refusal for n.k; n=[...] wrong shape gives refusal. A denied n reports no prefix state. Repeat with an out-of-range legal array slot and compare all typed result tags without reading another snapshot.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** SDL-D1 path presence and descriptor/authorization semantics.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Traverse validated descriptor then actual typed tree. Exact boxed path steps and explicit Missing/Null/Present are distinct; valid absent optional ancestor or out-of-range legal array slot yields Missing, required child missing from present object errors. Compare indices before host conversion. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Qualification hold: G1-V Types source graph excludes array/composite/map. This role cannot create duplicate recursive Value or directly use the private collection-local1 cell as authority. Hold positive nested path profile until the exact Types-owned descriptor/value interface and approved source/dependency graph are reconciled.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [137-sdl-d1-path-state-and-bounds.md](../../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [document.contract.md](document.contract.md) · [mod.contract.md](mod.contract.md).

**REQ-B8B695C9B8126A8107E8-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim.

**TEST-B8B695C9B8126A8107E8-R195-01 (NotRun; verifies REQ-B8B695C9B8126A8107E8-R195-01).** n=Null then paths n and n.k produce typed Null and Missing respectively; n={} required k errors; object Member("0") differs Index(0), [] Index(0) Missing. Actual verification NotRun.

**Design handoff disposition:** Proposed design and positive fixture; held below scoped D4 because nested Types representation is not qualified..

**Remaining gate:** Nested Document descriptor and actual recursive map/array/composite value carrier not qualified under G1-V Types. Explicit separate Types→Model owner interface, type graph and borrowed/owned nested shape coverage needed before DOC1-path can close..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

MODEL-DOC1-path-pure: Bind full typed Member/Index route using DocDescView and fixture prefix-use permission before actual DocView read; legitimate ancestor absence produces typed Missing, direct Null is explicit Null. Compare exact BigInt array index through owner checked accessor, never host truncate.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

For DOC1 only select existing Types edge with separate doc1-typed feature (Types 12 selected source roles including array/map/composite, plus exact 46 inherited roles in coordinated DOC1-TYPED scope). Consume original immutable flat arena views; no baseline Value expansion or CV1, duplicate tree representation or new dependency. Model path uses same approved carrier and resource-owner custody; query fixture selects matching Model and Types branch.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [137-sdl-d1-path-state-and-bounds.md](../../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [document.contract.md](document.contract.md) · [mod.contract.md](mod.contract.md) · [types.md](../../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../../../samueldb-types/Cargo.toml.contract.md) · [lib.contract.md](../../../samueldb-types/src/lib.contract.md) · [value.contract.md](../../../samueldb-types/src/value.contract.md) · [type_descriptor.contract.md](../../../samueldb-types/src/type_descriptor.contract.md) · [map.contract.md](../../../samueldb-types/src/map.contract.md) · [array.contract.md](../../../samueldb-types/src/array.contract.md) · [composite.contract.md](../../../samueldb-types/src/composite.contract.md).

**REQ-B8B695C9B8126A8107E8-R196-01.** This document/path role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-B8B695C9B8126A8107E8-R196-01 (NotRun; verifies REQ-B8B695C9B8126A8107E8-R196-01).** For n=Null direct n gives Null and n.k Missing; typed Index equal length Missing; Member("0") on sequence invalid. Denied prefix yields refusal without child access. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact MODEL-DOC1-path-pure typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-model/src/document/path.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MODEL-DOC1-path-pure; QUERY-DOC1-path-fixture; MODEL-DOC1-set-proposal. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-B8B695C9B8126A8107E8-R197-01.** Preserve exact approved role crates/samueldb-model/src/document/path.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-B8B695C9B8126A8107E8-R197-01 (NotRun; verifies REQ-B8B695C9B8126A8107E8-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-model/src/document/path.contract.md membership and scope MODEL-DOC1-path-pure; QUERY-DOC1-path-fixture; MODEL-DOC1-set-proposal with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Check entire typed prefix permission basis before any data traversal. Owner descriptor validates member/index kind and exact nonnegative BigInt index even behind absent ancestor. Missing, terminal Null and refusal are distinct.

**REQ-R236-SRC-DOCUMENT-PATH-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-DOCUMENT-PATH-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.


## Revision 237 — shared exact fixture owner admission

Share exact complete route/permission qualification between original resolution and Query empty-input validation, same owner descriptor ledger and basis, before tree reads. No live authorization, missing-data inference or general path execution.

The selected Query cell may call this same owner gate under original checked grant; refusal or absent fixture evidence is not a qualified result. Actual release qualification remains independent (NotRun).
