---
document_id: "SDB-DOC-B8B695C9B8126A8107E8"
title: "Rust contract: crates/samueldb-model/src/document/path.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 165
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
requirement_ids: ["REQ-B8B695C9B8126A8107E8-9E73E878F3","REQ-B8B695C9B8126A8107E8-53D0C7ED15","REQ-B8B695C9B8126A8107E8-R153-01","REQ-B8B695C9B8126A8107E8-R153-02","REQ-B8B695C9B8126A8107E8-R165-01"]
test_ids: ["TEST-B8B695C9B8126A8107E8-2B1D6194EB","TEST-B8B695C9B8126A8107E8-1407B53B47","TEST-B8B695C9B8126A8107E8-97D40E00E0","TEST-B8B695C9B8126A8107E8-R153-01","TEST-B8B695C9B8126A8107E8-R153-02","TEST-B8B695C9B8126A8107E8-R165-01"]
referenced_requirement_ids: ["F15","F16","F38","F39"]
prior_document_sha256: "bd0119150caf66f6555bf33a5a282d0d873806297783187048b27f608807a365"
source_revision: "Rev145"
coverage_status: "R165 remaining owner-contract review; scoped readiness dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ba0a86619aa58229957349fcc87e0a0180412eda3c07e8a8976b4234bae9d386"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-B8B695C9B8126A8107E8-9E73E878F3","REQ-B8B695C9B8126A8107E8-53D0C7ED15"],"dependency":["TEST-B8B695C9B8126A8107E8-97D40E00E0"],"verification":["TEST-B8B695C9B8126A8107E8-97D40E00E0"]}}
paired_requirement_tests: [{"requirement":"REQ-B8B695C9B8126A8107E8-R153-01","test":"TEST-B8B695C9B8126A8107E8-R153-01","status":"NotRun"},{"requirement":"REQ-B8B695C9B8126A8107E8-R153-02","test":"TEST-B8B695C9B8126A8107E8-R153-02","status":"NotRun"},{"requirement":"REQ-B8B695C9B8126A8107E8-R165-01","test":"TEST-B8B695C9B8126A8107E8-R165-01","status":"NotRun"}]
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
