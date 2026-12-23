---
document_id: "SDB-DOC-01D1E4AC7E61113F3CA0"
title: "Rust contract: crates/samueldb-model/src/vector/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/vector/mod.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/vector/mod.contract.md"
implementation_path: "crates/samueldb-model/src/vector/mod.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-01D1E4AC7E61113F3CA0-813FFB0E44","REQ-01D1E4AC7E61113F3CA0-6D2BA34116","REQ-01D1E4AC7E61113F3CA0-R153-01","REQ-01D1E4AC7E61113F3CA0-R153-02","REQ-01D1E4AC7E61113F3CA0-R193-01","REQ-01D1E4AC7E61113F3CA0-R195-01","REQ-01D1E4AC7E61113F3CA0-R196-01"]
test_ids: ["TEST-01D1E4AC7E61113F3CA0-A2E94225D0","TEST-01D1E4AC7E61113F3CA0-55116AEEF9","TEST-01D1E4AC7E61113F3CA0-83E15902D6","TEST-01D1E4AC7E61113F3CA0-R153-01","TEST-01D1E4AC7E61113F3CA0-R153-02","TEST-01D1E4AC7E61113F3CA0-R193-01","TEST-01D1E4AC7E61113F3CA0-R195-01","TEST-01D1E4AC7E61113F3CA0-R196-01"]
referenced_requirement_ids: ["F15","F16","F38","F39"]
prior_document_sha256: "8cfd7b385bea9850bdd9ef452c2437208afe4e6606ba8b38a1d5b38007282970"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "12e114733e48c43dd4930eb287c5bfa864a03c939758960336d1d34216ddf1cc"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-01D1E4AC7E61113F3CA0-813FFB0E44","REQ-01D1E4AC7E61113F3CA0-6D2BA34116"],"dependency":["TEST-01D1E4AC7E61113F3CA0-83E15902D6"],"verification":["TEST-01D1E4AC7E61113F3CA0-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-01D1E4AC7E61113F3CA0-R153-01","test":"TEST-01D1E4AC7E61113F3CA0-R153-01","status":"NotRun"},{"requirement":"REQ-01D1E4AC7E61113F3CA0-R153-02","test":"TEST-01D1E4AC7E61113F3CA0-R153-02","status":"NotRun"},{"requirement":"REQ-01D1E4AC7E61113F3CA0-R193-01","test":"TEST-01D1E4AC7E61113F3CA0-R193-01","status":"NotRun"},{"requirement":"REQ-01D1E4AC7E61113F3CA0-R195-01","test":"TEST-01D1E4AC7E61113F3CA0-R195-01","status":"NotRun"},{"requirement":"REQ-01D1E4AC7E61113F3CA0-R196-01","test":"TEST-01D1E4AC7E61113F3CA0-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Selected model vector module graph and metric profile"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
approved_design_scopes: ["MODEL-VEC1-l2-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/vector/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/vector/mod.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for model; bind declared sibling modules (embedding, metric, vector), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

Expose typed vector construction, qualified embedding provenance access, and metric-specific comparable operations separately. Support for exact squared L2 over a vector descriptor implies neither rank-only cosine nor ANN nor model inference. A caller asking for exact distance disclosure cannot receive an implicit approximate candidate list promoted to exact output.

## Implementation handoff R088

[Build order and qualification evidence](../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AdmitVectorOperation takes admitted vector descriptor, lane/output class and exact comparison/coverage evidence requirements. Separate ordered IDs, materialized exact distance and approximate candidates; dispatch only if that output is qualified. Fixture a rank-only cosine request may return authorized ordered evidence but cannot expose rounded score bytes or qualify an L2 range; insufficient completeness evidence cannot become an exact final list.

## Paired interface R093 · N06

[Integration rule N06](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n06) · [Counterpart](../../../../crates/samueldb-model/src/vector/metric.contract.md).

N06 → crates/samueldb-model/src/vector/metric.contract.md. BindVectorOutputUse pins same-space identity, authorized inputs, requested exact metric and admitted output role (exact score or rank-only) before invoking the metric owner. Do not hand score authority to an approximate candidate list. Fixture rank-only cosine may accept ordering contract if separately qualified, but an exact numeric score request under that binding refuses.

## Implementation acceptance R097-MODEL-17

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

Qualified SDL-V1 exact squared L2 query (1,1) versus (2,3) yields score 5 only under that approved output semantics. If a separately admitted rank-only profile is requested instead, a materialized numeric score request cannot borrow L2 or round a cosine. Fixture callback count verifies correct metric invoked once when admitted and zero when the output class is unsupported; no partial ranking envelope.

## End-to-end schedule R102-N06-3

[Implementation schedule N06](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n06) · [Step 1](../../../../crates/samueldb-types/src/lib.contract.md#end-to-end-schedule-r102-n06-1) · [Step 2](../../../../crates/samueldb-types/src/validation.contract.md#end-to-end-schedule-r102-n06-2). Documentary acceptance only; not executed.

N06 role 3/3 · With explicitly admitted SDL-V1 exact squared L2 and authorized matching descriptor, order/distance evidence for [1,−2] to [4,2] is 25, using charged 3²+4². No rounded score, projection or unsupported approximate fallback. Inject cancellation/scope loss after partial term 9: withhold candidate output and discard pending ranking without changing stored vectors or issuing a terminal complete result.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For qualified R102-N06 compute squared L2 of [1,−2] to [4,2] independently as 9+16=25 with matched descriptor and output role. Drop scope after first term and observe no final score, row or terminal ranking plus scoped buffer cleanup. Unsupported output role selecting a package-default approximate provider or admitting standalone 9 as success blocks gate.

## Build prerequisites and handoff R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Select qualified vector operation and output class using scoped descriptor, exact metric, dimension/model edition and required coverage proof; hand bounded typed request to vector/metric ownership through caller. Approximate candidates, rank-only results and materialized exact scores are distinct. Unsupported output or missing eligibility/completeness refuses before score release, rather than quietly moving to a different metric or provider.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

An eligible exact rank or distance request may dispatch under verified space/metric and current scope; approximate candidates and rank-only ordering do not satisfy a materialized exact score or complete exact rank. Withhold pending envelope when qualifier/coverage unavailable, release staging after drain. Retry with separately selected eligible output class or complete proof under a fresh lawful basis, never broadening a qualified lower class.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/134-sdl-vector-candidate-index-and-qualification.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Pin requested exact versus approximate output class before dispatch. An approximate candidate generator can feed qualified refinement only when it has the completeness evidence the selected exact mode requires; rescoring seen candidates does not prove they include needed winners. If required coverage disappears, refuse exact completion or separately request an allowed approximate profile; do not silently downgrade after seeing a plausible top-k.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-V1 exact ordered results and independently admitted candidate refinements: optional approximate candidates, exact scores and rank-only outputs are not interchangeable. Unproved complete candidate coverage or unsupported metric/output class must refuse exact release without approximate downgrade. Exit with typed ordered endpoint controls and exact reference parity for any acceleration under [132 sdl v1 exact vector profile](../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) and [134 sdl vector candidate index and qualification](../../../../docs/implementation/134-sdl-vector-candidate-index-and-qualification.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Bind exact authorized model descriptor and separately eligible output role over existing model dependencies. Metric, index and execution proof are consumed from caller; no direct numeric/query/index edge to approximate or complete missing score evidence. If exact or rank-only role cannot qualify, refuse rather than widening via façade dispatch or publishing a candidate list as exact.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-VECTOR-ROLE: separately qualified SDL-V1 query (−2,1) versus (1,5) yields squared L2 25. Explicit rank-only profile cannot emit that materialized score merely because both return ordering; missing approved output class refuses before invoking wrong route. Keep independent exact arithmetic, selected metric/space and callback/refusal observations, with no approximate substitution.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Model façade, authority and relational binding (R082) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L65: literal candidate | Review context |
| Determinism | L41: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-01D1E4AC7E61113F3CA0-813FFB0E44 | 12 | requirement_group |
| REQ-01D1E4AC7E61113F3CA0-6D2BA34116 | 17 | requirement_group |
| TEST-01D1E4AC7E61113F3CA0-A2E94225D0 | 22 | evidence_group |
| TEST-01D1E4AC7E61113F3CA0-55116AEEF9 | 55 | evidence_group |
| TEST-01D1E4AC7E61113F3CA0-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: AdmitVectorOperation takes admitted vector descriptor, lane/output class and exact comparison/coverage evidence requirements. Separate ordered IDs, materialized exact distance and approximate candidates; dispatch only if that output is qualified. Fixture a rank-only cosine request may return authorized ordered evidence but cannot expose rounded score bytes or qualify an L2 range; insufficient completeness evidence cannot become an exact final list. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for model; bind declared sibling modules (embedding, metric, vector), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-01D1E4AC7E61113F3CA0-813FFB0E44, REQ-01D1E4AC7E61113F3CA0-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Bind exact authorized model descriptor and separately eligible output role over existing model dependencies. Metric, index and execution proof are consumed from caller; no direct numeric/query/index edge to approximate or complete missing score evidence. If exact or rank-only role cannot qualify, refuse rather than widening via façade dispatch or publishing a candidate list as exact.; existing IDs TEST-01D1E4AC7E61113F3CA0-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: An eligible exact rank or distance request may dispatch under verified space/metric and current scope; approximate candidates and rank-only ordering do not satisfy a materialized exact score or complete exact rank. Withhold pending envelope when qualifier/coverage unavailable, release staging after drain. Retry with separately selected eligible output class or complete proof under a fresh lawful basis, never broadening a qualified lower class. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: V134-VECTOR-ROLE: separately qualified SDL-V1 query (−2,1) versus (1,5) yields squared L2 25. Explicit rank-only profile cannot emit that materialized score merely because both return ordering; missing approved output class refuses before invoking wrong route. Keep independent exact arithmetic, selected metric/space and callback/refusal observations, with no approximate substitution.; existing IDs TEST-01D1E4AC7E61113F3CA0-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-01D1E4AC7E61113F3CA0-813FFB0E44, REQ-01D1E4AC7E61113F3CA0-6D2BA34116 and existing verification identifiers TEST-01D1E4AC7E61113F3CA0-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Vector facet selects exact versus explicitly qualified rank-only result roles. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [132-sdl-v1-exact-vector-profile.md](../../../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [134-sdl-vector-candidate-index-and-qualification.md](../../../../docs/implementation/134-sdl-vector-candidate-index-and-qualification.md) · [461-r130-complete-dependency-and-authority-register.md](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md) · [metric.contract.md](metric.contract.md).

### Normative behaviour and paired acceptance

**REQ-01D1E4AC7E61113F3CA0-R153-01.** MUST not claim exact coverage from approximate candidate list

**TEST-01D1E4AC7E61113F3CA0-R153-01 (NotRun; verifies REQ-01D1E4AC7E61113F3CA0-R153-01).** Index produces candidates a,b but authoritative c scores better; exact route without full universe proof refuses. (NotRun).

**REQ-01D1E4AC7E61113F3CA0-R153-02.** MUST gate output role and space before scorer invocation

**TEST-01D1E4AC7E61113F3CA0-R153-02 (NotRun; verifies REQ-01D1E4AC7E61113F3CA0-R153-02).** Request exact scores with rank-only provider: refuse rather than invent score or downgrade response silently. (NotRun).

### Applicability and remaining decisions

Later SDL-V1. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish vector facet selects exact versus explicitly qualified rank-only result roles under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Expose vector descriptor, embedding provenance and metric roles without enabling retrieval engine or index. Metric qualification does not imply approximate search authorization. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-01D1E4AC7E61113F3CA0-R193-01.** Expose vector descriptor, embedding provenance and metric roles without enabling retrieval engine or index; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-01D1E4AC7E61113F3CA0-R193-01 (NotRun; verifies REQ-01D1E4AC7E61113F3CA0-R193-01).** Exact metric facade import cannot run ANN path; unavailable index is not silently replaced with provider call.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Selected model vector module graph and metric profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose immutable descriptor, vector and scoped exact Integer metric helper in VEC1-l2 only; no ANN rank/provider or inference. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [133-sdl-v1-reference-scoring-and-ranking.md](../../../../docs/implementation/133-sdl-v1-reference-scoring-and-ranking.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [embedding_space.contract.md](../embedding_space.contract.md) · [embedding.contract.md](embedding.contract.md) · [metric.contract.md](metric.contract.md) · [vector.contract.md](vector.contract.md).

**REQ-01D1E4AC7E61113F3CA0-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim.

**TEST-01D1E4AC7E61113F3CA0-R195-01 (NotRun; verifies REQ-01D1E4AC7E61113F3CA0-R195-01).** Same descriptor vectors [0,0] and [3,4] yield 25 through selected metric export; ANN and unqualified cosine modes remain unavailable. Actual verification NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/vector/mod.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-VEC1-l2-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-01D1E4AC7E61113F3CA0-R196-01.** Preserve exact approved role crates/samueldb-model/src/vector/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-01D1E4AC7E61113F3CA0-R196-01 (NotRun; verifies REQ-01D1E4AC7E61113F3CA0-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/vector/mod.contract.md membership and scope MODEL-VEC1-l2-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Expose selected synthetic Integer vector/provenance and squared L2 only.

**REQ-R236-SRC-VECTOR-MOD-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-VECTOR-MOD-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.
