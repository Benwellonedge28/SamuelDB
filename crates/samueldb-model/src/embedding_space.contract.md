---
document_id: "SDB-DOC-FE7D89DE12384CE15BFE"
title: "Rust contract: crates/samueldb-model/src/embedding_space.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/embedding_space.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/embedding_space.contract.md"
implementation_path: "crates/samueldb-model/src/embedding_space.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-FE7D89DE12384CE15BFE-813FFB0E44","REQ-FE7D89DE12384CE15BFE-6D2BA34116","REQ-FE7D89DE12384CE15BFE-R153-01","REQ-FE7D89DE12384CE15BFE-R153-02","REQ-FE7D89DE12384CE15BFE-R193-01","REQ-FE7D89DE12384CE15BFE-R195-01","REQ-FE7D89DE12384CE15BFE-R196-01"]
test_ids: ["TEST-FE7D89DE12384CE15BFE-A2E94225D0","TEST-FE7D89DE12384CE15BFE-08540E713A","TEST-FE7D89DE12384CE15BFE-F61641013B","TEST-FE7D89DE12384CE15BFE-R153-01","TEST-FE7D89DE12384CE15BFE-R153-02","TEST-FE7D89DE12384CE15BFE-R193-01","TEST-FE7D89DE12384CE15BFE-R195-01","TEST-FE7D89DE12384CE15BFE-R196-01"]
referenced_requirement_ids: ["F72","P099"]
prior_document_sha256: "b211faa614680e11a07b8a16455e1603314ee5b21e90a7d18a697675306139ef"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5f7a5340ca7b2db5e1810b6f14c510671d605a6a0553c1382ba0b0bf72ac22bc"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-FE7D89DE12384CE15BFE-813FFB0E44","REQ-FE7D89DE12384CE15BFE-6D2BA34116"],"dependency":["TEST-FE7D89DE12384CE15BFE-F61641013B"],"verification":["TEST-FE7D89DE12384CE15BFE-F61641013B"]}}
paired_requirement_tests: [{"requirement":"REQ-FE7D89DE12384CE15BFE-R153-01","test":"TEST-FE7D89DE12384CE15BFE-R153-01","status":"NotRun"},{"requirement":"REQ-FE7D89DE12384CE15BFE-R153-02","test":"TEST-FE7D89DE12384CE15BFE-R153-02","status":"NotRun"},{"requirement":"REQ-FE7D89DE12384CE15BFE-R193-01","test":"TEST-FE7D89DE12384CE15BFE-R193-01","status":"NotRun"},{"requirement":"REQ-FE7D89DE12384CE15BFE-R195-01","test":"TEST-FE7D89DE12384CE15BFE-R195-01","status":"NotRun"},{"requirement":"REQ-FE7D89DE12384CE15BFE-R196-01","test":"TEST-FE7D89DE12384CE15BFE-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Versioned space descriptor and approved model compatibility mapping"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
approved_design_scopes: ["MODEL-VEC1-l2-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/embedding_space.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/embedding_space.rs` · **Owner:** [model authority](../../../docs/implementation/crates/model.md) · **Origin:** [49-audit-work-packages](../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F72](../../../docs/implementation/features/F72.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed vector/model and scoped snapshot → approved rank/descriptor with provenance

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify space/dtype/context and authorization, use only qualified exact/approximate mode

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported on incompatible space or missing provider; never leak hidden candidates

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Same dimension different model refuses search; recall compared to scoped exact baseline
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Multimodal identity and typed coordinates (R081)

Use the immutable qualified space identity, model/configuration provenance and typed coordinate descriptor as a single comparison domain. Two 768-dimensional vectors with byte-identical coordinates but different admitted model versions cannot join a common exact ranking by dimension or bytes. A cross-space mapping is an independently qualified transform that produces a new value with provenance, not an alias rewrite.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M01-007](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-007), [M08-038](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-038).

The model descriptor carries data and provenance for a named vector space; the engine does not infer or execute an AI model merely because its identifier is present. Same dimensions with different model descriptor or version refuse exact common ranking. Separately admitted embedding generation and approximate search require their own consent, scope and provider proof.

Register dimension, component domain and model/metric edition together as the comparison space. Refuse scoring under a different space unless a separately qualified mapping explicitly preserves the requested semantics. Fixture two 768-coordinate outputs from unrelated model editions may be individually valid yet incomparable in exact native retrieval.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindEmbeddingLane takes immutable collection identity, exact requested descriptor, vector dimension/component domain, processor/model edition and lane-use authorization. Compare each descriptor element prior to granting an eligible score input; changing only provider artifact provenance still requires its own qualification evidence. Fixture two same-length vectors from spaces with different registered model editions are both valid but cannot share the same ranking binding.

## Paired interface R089 · N11

[Integration rule N11](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n11) · [Counterpart](../../../crates/samueldb-model/src/vector/metric.contract.md).

N11 → crates/samueldb-model/src/vector/metric.contract.md. BindExactVectorSpace freezes qualified dimension, component and comparison/score semantics, collection descriptor and model/space revision before obtaining an eligible scoring binding. Same nominal dimension is insufficient to pass this seam; fixed inputs/score output class cannot change during ranking.

## Implementation acceptance R096-MODEL-17

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

Use two authorized descriptor references S1 and S2 with equal dimensions and components but different model/config edition. An S1 pair may score only after all applicable qualifiers; S2 never combines with it merely because cells match. Capture metric callback count on rejection as zero, revoke publication eligibility before output to discard private rank results, and do not disclose existence of denied slots.

## End-to-end schedule R099-N08-2

[Implementation schedule N08](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n08) · [Step 1](../../../crates/samueldb-model/src/vector/vector.contract.md#end-to-end-schedule-r099-n08-1) · [Step 3](../../../crates/samueldb-model/src/vector/metric.contract.md#end-to-end-schedule-r099-n08-3). Documentary acceptance only; not executed.

N08 role 2/3 · Freeze one eligible exact space S/model edition and authorized collection/source generation, require exact matching comparison evidence on both candidate vectors. Equal dimension with candidate from S′ cannot pass, and membership change does not permit transparently refreshing the collection at the same result plan.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R099-N08 record exact space S/model edition, authorized collection and source generation before two dimension-two candidates enter score eligibility. Use a fixture with one candidate same shape but S′ edition and independently confirm only S qualifies for this comparison. Any metric call on unqualified S′ or silent refresh to a changed collection generation blocks entry qualification, even if numeric scores would coincide.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require exact descriptor tying model/config edition, typed dimension, metric qualifier, collection context and authorized source before giving a vector scorer/embedding caller scoped space evidence. Bind these before interpreting derived value or admitting ranking. Equal dimensions/type alone cannot satisfy another model edition; missing authorized mapping or current generation blocks cross-space/use and does not enable approximate index or inference runtime.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Same dimension does not qualify a vector from another model/space version; eligible exact comparison requires the frozen common space and authorized generation. If a provider input changes space before ranking, withhold metric submission/results and release candidate ownership without widening data use. Retry under current exact space and qualified membership/cut, not cross-space scoring or silently treating approximate mapping as equivalent.

## Master clause reconciliation R120 M31-004

[Pinned master clause M31-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1283-L1283) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m31-004). Reviewed-partial; design only, runtime NotRun.

Store AI embedding descriptor evidence independently of model execution: pin exact model/space edition, component/dimension, metric and source lineage so equal-size vectors from unrelated models are not comparable by default. Processing qualification and authorized extraction/egress remain separate from storage; reading a model identifier or valid stored vector cannot execute that model or grant access to the underlying media.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified exact vector and MEDIA-CURRENT1 lineage: model/space edition, source binding, dimension and eligible metric must match before scoring. Unknown space or required authorized Pending cannot borrow older Ready data even with equal bytes; withhold exact current output. Exit after cross-space refusal and exact current manifest generation/visibility controls in [132 sdl v1 exact vector profile](../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) and [410 r068 current media derivative generations](../../../docs/implementation/410-r068-current-media-derivative-generations.md).

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use existing shared type/descriptor/core/catalog/error seams to bind exact embedding space identity and typed model lineage, not a direct numeric, model-runtime, vector-index or external AI dependency. Caller provides qualified qualified metric/eligibility proof and earns no inference access by using the descriptor. Mismatched model/metric edition or unavailable required space proof blocks exact ranking binding, not a dimensional fallback.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-SPACE-EDITION: authorized two-component vector [2,−1] in space S/edition 4 cannot act as current metric input for same-dimension S/edition 5. Positive same-space binding uses exact type and model/config; negative cross-edition fixture records zero score provider calls. Preserve approved model/space and exact membership generation manifests, never a readiness inference from shape alone.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R086 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L75: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R124 | Review section |
| Observability | L63: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-FE7D89DE12384CE15BFE-813FFB0E44 | 12 | requirement_group |
| REQ-FE7D89DE12384CE15BFE-6D2BA34116 | 17 | requirement_group |
| TEST-FE7D89DE12384CE15BFE-A2E94225D0 | 22 | evidence_group |
| TEST-FE7D89DE12384CE15BFE-08540E713A | 63 | evidence_group |
| TEST-FE7D89DE12384CE15BFE-F61641013B | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R086; L44: BindEmbeddingLane takes immutable collection identity, exact requested descriptor, vector dimension/component domain, processor/model edition and lane-use authorization. Compare each descriptor element prior to granting an eligible score input; changing only provider artifact provenance still requires its own qualification evidence. Fixture two same-length vectors from spaces with different registered model editions are both valid but cannot share the same ranking binding. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Verify space/dtype/context and authorization, use only qualified exact/approximate mode; existing IDs REQ-FE7D89DE12384CE15BFE-813FFB0E44, REQ-FE7D89DE12384CE15BFE-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R129; L98: Use existing shared type/descriptor/core/catalog/error seams to bind exact embedding space identity and typed model lineage, not a direct numeric, model-runtime, vector-index or external AI dependency. Caller provides qualified qualified metric/eligibility proof and earns no inference access by using the descriptor. Mismatched model/metric edition or unavailable required space proof blocks exact ranking binding, not a dimensional fallback.; existing IDs TEST-FE7D89DE12384CE15BFE-F61641013B | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R115; L80: Same dimension does not qualify a vector from another model/space version; eligible exact comparison requires the frozen common space and authorized generation. If a provider input changes space before ranking, withhold metric submission/results and release candidate ownership without widening data use. Retry under current exact space and qualified membership/cut, not cross-space scoring or silently treating approximate mapping as equivalent. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R134; L104: V134-SPACE-EDITION: authorized two-component vector [2,−1] in space S/edition 4 cannot act as current metric input for same-dimension S/edition 5. Positive same-space binding uses exact type and model/config; negative cross-edition fixture records zero score provider calls. Preserve approved model/space and exact membership generation manifests, never a readiness inference from shape alone.; existing IDs TEST-FE7D89DE12384CE15BFE-F61641013B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-FE7D89DE12384CE15BFE-813FFB0E44, REQ-FE7D89DE12384CE15BFE-6D2BA34116 and existing verification identifiers TEST-FE7D89DE12384CE15BFE-F61641013B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Space edition, dimension, dtype, metric and lineage proof → eligible descriptor or refusal. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../docs/implementation/crates/model.md) · [132-sdl-v1-exact-vector-profile.md](../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [410-r068-current-media-derivative-generations.md](../../../docs/implementation/410-r068-current-media-derivative-generations.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [420-r089-paired-interface-consistency-review.md](../../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [metric.contract.md](vector/metric.contract.md).

### Normative behaviour and paired acceptance

**REQ-FE7D89DE12384CE15BFE-R153-01.** MUST distinguish same-dimension spaces by immutable edition

**TEST-FE7D89DE12384CE15BFE-R153-01 (NotRun; verifies REQ-FE7D89DE12384CE15BFE-R153-01).** A-v1 and B-v1 both dim2; reject cross-space score despite identical [1,2]. (NotRun).

**REQ-FE7D89DE12384CE15BFE-R153-02.** MUST bind source/metric qualification before accepting a current embedding slot

**TEST-FE7D89DE12384CE15BFE-R153-02 (NotRun; verifies REQ-FE7D89DE12384CE15BFE-R153-02).** Asset r8 expected A-v2 Ready; only r7 A-v2 Ready and r8 A-v1 present, withhold r8 current result. (NotRun).

### Applicability and remaining decisions

Later exact vector and MEDIA-CURRENT1. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish space edition, dimension, dtype, metric and lineage proof under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Store model edition, coordinate domain, dimension and axis meaning in space identity; equality of dimensions or same provider label does not authorize conversion. A compatible exact metric requires exact space evidence. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [49-audit-work-packages.md](../../../docs/implementation/49-audit-work-packages.md) · [F72.md](../../../docs/implementation/features/F72.md) · [RUST-CONTRACT-INDEX.md](../../../docs/implementation/RUST-CONTRACT-INDEX.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-FE7D89DE12384CE15BFE-R193-01.** Store model edition, coordinate domain, dimension and axis meaning in space identity; equality of dimensions or same provider label does not authorize conversion; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-FE7D89DE12384CE15BFE-R193-01 (NotRun; verifies REQ-FE7D89DE12384CE15BFE-R193-01).** Equal 2D vectors from distinct embedding model revisions refuse comparison despite identical components.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Versioned space descriptor and approved model compatibility mapping.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Require exact immutable space/version/axis order/dimension and homogeneous Integer domain; same count or identical components do not prove compatibility. Return inert descriptor comparison eligibility only. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [133-sdl-v1-reference-scoring-and-ranking.md](../../../docs/implementation/133-sdl-v1-reference-scoring-and-ranking.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [embedding.contract.md](vector/embedding.contract.md) · [metric.contract.md](vector/metric.contract.md) · [mod.contract.md](vector/mod.contract.md) · [vector.contract.md](vector/vector.contract.md).

**REQ-FE7D89DE12384CE15BFE-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim.

**TEST-FE7D89DE12384CE15BFE-R195-01 (NotRun; verifies REQ-FE7D89DE12384CE15BFE-R195-01).** Two vectors equal dimensions but different registered embedding version fail space match before score, whereas same exact descriptor admits positive compatibility. Actual verification NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/embedding_space.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-VEC1-l2-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-FE7D89DE12384CE15BFE-R196-01.** Preserve exact approved role crates/samueldb-model/src/embedding_space.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-FE7D89DE12384CE15BFE-R196-01 (NotRun; verifies REQ-FE7D89DE12384CE15BFE-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/embedding_space.contract.md membership and scope MODEL-VEC1-l2-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Validate complete immutable bound Integer space descriptor, dimensions and exact ordered unique axes. Equality of coordinate count alone insufficient.

**REQ-R236-SRC-EMBEDDING_SPACE-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-EMBEDDING_SPACE-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.
