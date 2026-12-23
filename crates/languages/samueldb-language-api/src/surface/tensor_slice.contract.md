---
document_id: "SDB-DOC-A948EC1E4B8796320E4B"
title: "Contract: crates/languages/samueldb-language-api/src/surface/tensor_slice.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/src/surface/tensor_slice.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/surface/tensor_slice.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A948EC1E4B8796320E4B-R153-01","REQ-A948EC1E4B8796320E4B-R153-02","REQ-A948EC1E4B8796320E4B-R193-01","REQ-A948EC1E4B8796320E4B-R195-01","REQ-A948EC1E4B8796320E4B-R196-01","REQ-A948EC1E4B8796320E4B-R236-01"]
test_ids: ["TEST-A948EC1E4B8796320E4B-BE183EDA05","TEST-A948EC1E4B8796320E4B-ABF6A0061D","TEST-A948EC1E4B8796320E4B-R153-01","TEST-A948EC1E4B8796320E4B-R153-02","TEST-A948EC1E4B8796320E4B-R193-01","TEST-A948EC1E4B8796320E4B-R195-01","TEST-A948EC1E4B8796320E4B-R196-01","TEST-A948EC1E4B8796320E4B-R236-01"]
referenced_requirement_ids: []
prior_document_sha256: "6f5e5c0d9831e671d20567b5364c993d13786ef809c612b48a862ae63d6e7867"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a497b8f3dcb49f74f6f63891dc5fdd1fc6aeb7588d277ea3fdf5fc11703c7f1c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-A948EC1E4B8796320E4B-ABF6A0061D"],"verification":["TEST-A948EC1E4B8796320E4B-ABF6A0061D"]}}
paired_requirement_tests: [{"requirement":"REQ-A948EC1E4B8796320E4B-R153-01","test":"TEST-A948EC1E4B8796320E4B-R153-01","status":"NotRun"},{"requirement":"REQ-A948EC1E4B8796320E4B-R153-02","test":"TEST-A948EC1E4B8796320E4B-R153-02","status":"NotRun"},{"requirement":"REQ-A948EC1E4B8796320E4B-R193-01","test":"TEST-A948EC1E4B8796320E4B-R193-01","status":"NotRun"},{"requirement":"REQ-A948EC1E4B8796320E4B-R195-01","test":"TEST-A948EC1E4B8796320E4B-R195-01","status":"NotRun"},{"requirement":"REQ-A948EC1E4B8796320E4B-R196-01","test":"TEST-A948EC1E4B8796320E4B-R196-01","status":"NotRun"},{"requirement":"REQ-A948EC1E4B8796320E4B-R236-01","test":"TEST-A948EC1E4B8796320E4B-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"TENSOR1 typed immutable shape/coverage and reducer rights"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-TENSOR1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-language-api/src/surface/tensor_slice.rs

**Proposed Safe Rust source; not implemented.** Owner: language-api. [SDL-TENSOR1](../../../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Carry unbound tensor identity, ordered literal range/stride steps and explicit output mode; no codec assumptions or mutable read authority.

## Required acceptance
Reject unknown output kind or unsafe cross-frontend shape inference.

## Sparse reshape by exact ordinal (R077)

Existing slice request retains exact source coordinate semantics. Only a separately qualified reshape request can carry target shape and exact source revision. Validate source/target grants and never return a partial reshaped result on failure.

## Typed frontend request boundaries (R081)

Normalize omitted step to one only where declared, reject zero step and retain ordered full-axis selectors including empty slices. Two axes with singleton selections remain a rank-two request. Never infer chosen lengths from values or collapse a singleton axis when projecting the VALUES variant.

## Implementation handoff R088

[Build order and qualification evidence](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input VersionedSliceSyntax, ordered axis/selector roles and optional qualified reducer token; output inert exact slice request. Preserve role order and omitted versus bound endpoint, reject duplicates/out-of-profile operator before provider dispatch. Fixture: an explicitly empty selection remains representable and retains rank intent; reversed roles never silently sort by axis name.

## Paired interface R090 · C03

[Integration rule C03](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c03) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md).

C03 consumer of SDL parser/tensor_slice. Validate inert role shape and freeze selector order, preserving empty selection intent and output mode for semantic binding; exact extent and access checks are later. Fixture: changing axis order changes inert request roles, while injecting unknown reducer mode rejects without applying a default.

## Paired interface R093 · Q23

[Integration rule Q23](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q23) · [Counterpart](../../../../../crates/samueldb-query/src/execution/tensor_slice.contract.md).

Q23 controlling inert slice source through authorized binder. Preserve ordered axes, positive-step qualification where declared and requested result shape/reducer role. Fixture: explicitly zero-width selector remains in shape contract; unspecified axis cannot be silently replaced or merged with adjacent axis.

## Implementation acceptance R097-LANGUAGE-12

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Preserve ordered selectors [0:0,1:4:2] with mode VALUES in an SDL-TENSOR1 handoff; assert both selector slots exist, with explicit empty first axis and step 2 second. Reuse them with unknown mode MEDIAN: assert refusal before tensor provider access and no default VALUES substitution.

## End-to-end schedule R101-Q05-2

[Implementation schedule Q05](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q05) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#end-to-end-schedule-r101-q05-1) · [Step 3](../../../../../crates/samueldb-query/src/execution/tensor_slice.contract.md#end-to-end-schedule-r101-q05-3). Documentary acceptance only; not executed.

Q05 role 2. Carry immutable ordered axis roles and explicit rank-preserving slice output mode through binder; descriptor authorization is independent. Positive input first-axis [1,1), second full [0,3), shape later bound [2,3]. Control omitted axis role not covered by grammar cannot be injected as default or reinterpreted, drop inert request before provider preflight.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For Q05 use a two-axis manual oracle from descriptor lengths [2,3]: selectors [1,1) then [0,3) retain rank and imply resulting extents [0,3], not shape [0] or omitted axis. The tensor surface owner must submit the ordered inert selectors and omitted-axis refusal before preflight. Treat invented full-axis defaults or any provider preflight during refusal as blockers.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Take the SDL-TENSOR1 parser's complete ordered axis clauses and selected result/reducer mode after its EOF seal. Check registered role shape before handing the same selectors to tensor binding; the binder owns bounds, descriptor and rights proof. Missing axis role or unknown mode stops handoff, and an explicitly zero-width selector is preserved instead of being omitted or expanded.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

An explicit zero-width first axis and complete second axis are valid shape intent, with rank retained; missing axis or unknown reducer mode stops before provider work. Bounds or disclosure proof that cannot be established is not a zero-cell result. Drop unopened candidate state and rebind only a complete fresh request with exact descriptor and rights, not a repaired slice inferred from extent.

## Master clause reconciliation R117 M15-009

[Pinned master clause M15-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L799-L799) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-009). Reviewed-partial; design only, runtime NotRun.

For the named SDL-TENSOR1 tensor interface, retain each ordered dense slice axis and the requested result mode. Explicit empty extents keep their rank; actual dimensions, exact selected shape and rights are binder evidence. The master tensor-query obligation does not make sparse defaults or omitted-axis expansion part of this profile.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

SDL-TENSOR1 is a separately qualified exact dense tensor slice/reduction view, not implied by G1-V's scalar typing. Require immutable dtype/shape/axis descriptor, complete authorized coverage and reducer disclosure whenever requested, including an empty slice. Missing axis or incomplete coverage blocks the route; keep it disabled without collapsing rank, inventing zeros, or enabling sparse semantics.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Keep ordered slice selectors, explicit empty extents and reducer mode as inert request roles. Do not import tensor storage, numeric kernels or shape providers to infer missing axes or allocate arrays. The downstream tensor binder qualifies descriptor, extent and rights; absent role/qualification refuses rather than flattening rank or filling inaccessible components.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Under SDL-TENSOR1 bind dense source shape [2,3] with selectors [1:1,0:3] and VALUES. Expected empty result retains shape [0,3] and ordered axis descriptor. Inject a missing selector or unsupported reducer into equivalent syntax and prove no default full axis, array allocation or data scan. Compare syntax-projection witness with independent qualified shape/coverage counters.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L59: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L79: Dependency and authority boundary R127 | Review section |
| Requirements | L53: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | L55: Build prerequisites and handoff R108 | Review section |
| Data model | L47: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/surface/tensor_slice.rs | Review section |
| Behaviour | L9: literal candidate | Review context |
| Integration | L19: Implementation handoff R088 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L63: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L61: Failure decisions R113 | Review section |
| Recovery | L61: Failure decisions R113 | Review section |
| Serialization | L6: literal candidate | Review context |
| Compatibility | L73: Release qualification relevance R122 | Review section |
| Observability | L49: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-A948EC1E4B8796320E4B-BE183EDA05 | 49 | evidence_group |
| TEST-A948EC1E4B8796320E4B-ABF6A0061D | 85 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R088; L24: Input VersionedSliceSyntax, ordered axis/selector roles and optional qualified reducer token; output inert exact slice request. Preserve role order and omitted versus bound endpoint, reject duplicates/out-of-profile operator before provider dispatch. Fixture: an explicitly empty selection remains representable and retains rank intent; reversed roles never silently sort by axis name. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L80–85, Dependency and authority boundary R127; L84: Keep ordered slice selectors, explicit empty extents and reducer mode as inert request roles. Do not import tensor storage, numeric kernels or shape providers to infer missing axes or allocate arrays. The downstream tensor binder qualifies descriptor, extent and rights; absent role/qualification refuses rather than flattening rank or filling inaccessible components.; existing IDs TEST-A948EC1E4B8796320E4B-ABF6A0061D | Review applicability and completeness |
| Failure/recovery | L62–67, Failure decisions R113; L66: An explicit zero-width first axis and complete second axis are valid shape intent, with rank retained; missing axis or unknown reducer mode stops before provider work. Bounds or disclosure proof that cannot be established is not a zero-cell result. Drop unopened candidate state and rebind only a complete fresh request with exact descriptor and rights, not a repaired slice inferred from extent. | Review applicability and completeness |
| Acceptance evidence | L86–92, Implementation evidence packet R131; L90: Under SDL-TENSOR1 bind dense source shape [2,3] with selectors [1:1,0:3] and VALUES. Expected empty result retains shape [0,3] and ordered axis descriptor. Inject a missing selector or unsupported reducer into equivalent syntax and prove no default full axis, array allocation or data scan. Compare syntax-projection witness with independent qualified shape/coverage counters.; existing IDs TEST-A948EC1E4B8796320E4B-ABF6A0061D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Ordered unbound tensor axis selectors and explicit output mode.

Controlling and related design paths: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [149-sdl-tensor1-slice-profile.md](../../../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [tensor_slice.contract.md](../../../samueldb-sdl/src/parser/tensor_slice.contract.md).

### Normative behaviour and paired acceptance

**REQ-A948EC1E4B8796320E4B-R153-01.** MUST preserve ordered range/stride roles including only profile-permitted default step; never reorder axes

**TEST-A948EC1E4B8796320E4B-R153-01 (NotRun; verifies REQ-A948EC1E4B8796320E4B-R153-01).** NotRun: compare [range A, range B] and reversed axis sequence and assert no canonical equality

**REQ-A948EC1E4B8796320E4B-R153-02.** MUST refuse unsupported output mode or reshape target fields within slice request without shape reinterpretation

**TEST-A948EC1E4B8796320E4B-R153-02 (NotRun; verifies REQ-A948EC1E4B8796320E4B-R153-02).** NotRun: inject unqualified reshape target extent into slice variant and assert no admitted selector

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep axis steps in input order, including explicit zero-width intervals, and retain the difference between VALUES and reducer mode. Shape fitting stays in the binder. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [149-sdl-tensor1-slice-profile.md](../../../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [419-r088-complete-file-implementation-handoff.md](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md).

**REQ-A948EC1E4B8796320E4B-R193-01.** Keep axis steps in input order, including explicit zero-width intervals, and retain the difference between VALUES and reducer mode; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-A948EC1E4B8796320E4B-R193-01 (NotRun; verifies REQ-A948EC1E4B8796320E4B-R193-01).** Range [2,2) remains present instead of removing an axis; output mode cannot be inferred from cardinality.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** TENSOR1 typed immutable shape/coverage and reducer rights.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-TENSOR1-syntax: Own only the positively constructible selected inert neutral variant. Retain ordered literal axis ranges and strides (default one), nonnegative minimal unsigned and positive stride. Preserve explicit zero-width interval and exact rank of syntactic list. Do not bind source shape; no negative or omitted bounds, ellipsis, sparse mode or index reordering. Distinct VALUES and reducer variants. Neutral record preserves edition/profile and original span provenance, cannot carry executable handle; valid artifact produced without owner dispatch.

Specific carrier observation: downstream neutral tensor_slice variant has explicit grammar tags and original occurrence order, not an AST-owned authority token or inferred bound descriptor.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [149-sdl-tensor1-slice-profile.md](../../../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [tensor_slice.contract.md](../../../samueldb-sdl/src/parser/tensor_slice.contract.md).

**REQ-A948EC1E4B8796320E4B-R195-01.** Neutral variant MUST retain exact syntax discriminants and explicit roles without synthesizing authority or defaults.

**TEST-A948EC1E4B8796320E4B-R195-01 (NotRun; verifies REQ-A948EC1E4B8796320E4B-R195-01).** Neutral tensor_slice carrier: using the complete syntax fixture, inspect exact discriminant, role/field order and span correspondence at the lower-to-neutral boundary, not scanner or parser counts. An injected wrong variant/profile, omitted required neutral field or fabricated authority slot must not be admitted. Shared syntax fixtures: Positive parse FROM TENSOR samples SLICE [0:0,0:6:2] RETURN VALUES; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM TENSOR samples SLICE [1:4,0:6:2] REDUCE SUM; negative FROM TENSOR samples SLICE [1:4:0] RETURN VALUES; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-TENSOR1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-A948EC1E4B8796320E4B-R196-01.** Preserve exact approved role crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-A948EC1E4B8796320E4B-R196-01 (NotRun; verifies REQ-A948EC1E4B8796320E4B-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md membership and scope SDL-TENSOR1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 independently selected syntax-only candidate

REQ-A948EC1E4B8796320E4B-R236-01: This role MUST preserve explicit rank-axis slice descriptors, minimal coordinate and stride tokens, retained source spans; no tensor loading or slicing execution. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-A948EC1E4B8796320E4B-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.
