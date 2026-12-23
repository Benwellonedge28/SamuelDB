---
document_id: "SDB-DOC-FA1781BFED72608CA3EA"
title: "Rust contract: crates/samueldb-model/src/vector/metric.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/vector/metric.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/vector/metric.contract.md"
implementation_path: "crates/samueldb-model/src/vector/metric.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-FA1781BFED72608CA3EA-9E73E878F3","REQ-FA1781BFED72608CA3EA-53D0C7ED15","REQ-FA1781BFED72608CA3EA-R153-01","REQ-FA1781BFED72608CA3EA-R153-02","REQ-FA1781BFED72608CA3EA-R193-01","REQ-FA1781BFED72608CA3EA-R195-01","REQ-FA1781BFED72608CA3EA-R196-01"]
test_ids: ["TEST-FA1781BFED72608CA3EA-2B1D6194EB","TEST-FA1781BFED72608CA3EA-0D13250ACB","TEST-FA1781BFED72608CA3EA-2097E7EB35","TEST-FA1781BFED72608CA3EA-R153-01","TEST-FA1781BFED72608CA3EA-R153-02","TEST-FA1781BFED72608CA3EA-R193-01","TEST-FA1781BFED72608CA3EA-R195-01","TEST-FA1781BFED72608CA3EA-R196-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "4e9a6f29a56db086644416982ee51ba10cfe9867330bdd3cfc8fae44344500fb"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4cf8e0af71be9edf288d86577fdb1cfd090d3ea9ece526a2a6be0d9be50de381"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-FA1781BFED72608CA3EA-9E73E878F3","REQ-FA1781BFED72608CA3EA-53D0C7ED15"],"dependency":["TEST-FA1781BFED72608CA3EA-2097E7EB35"],"verification":["TEST-FA1781BFED72608CA3EA-2097E7EB35"]}}
paired_requirement_tests: [{"requirement":"REQ-FA1781BFED72608CA3EA-R153-01","test":"TEST-FA1781BFED72608CA3EA-R153-01","status":"NotRun"},{"requirement":"REQ-FA1781BFED72608CA3EA-R153-02","test":"TEST-FA1781BFED72608CA3EA-R153-02","status":"NotRun"},{"requirement":"REQ-FA1781BFED72608CA3EA-R193-01","test":"TEST-FA1781BFED72608CA3EA-R193-01","status":"NotRun"},{"requirement":"REQ-FA1781BFED72608CA3EA-R195-01","test":"TEST-FA1781BFED72608CA3EA-R195-01","status":"NotRun"},{"requirement":"REQ-FA1781BFED72608CA3EA-R196-01","test":"TEST-FA1781BFED72608CA3EA-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"V1 exact numeric comparator, domain and budget qualification"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
approved_design_scopes: ["MODEL-VEC1-l2-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/vector/metric.rs

**SDL-V1 seam:** SDL-V1 defines an exact, typed squared L2 result; no sqrt, dimension coercion, cross-space comparison or host f64 fallback. [Vector qualification](../../../../docs/implementation/135-sdl-v1-fixtures-and-paths.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/vector/metric.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified embedding space and equal-shape vectors → score tagged with metric and exactness context.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate model, dimension and numeric profile before exact squared L2, and admit cosine only under a qualified rounded context with zero-norm rule.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject unknown space, incompatible shape or unqualified numeric domain rather than narrowing input or substituting a score.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Squared L2 for [0,0] versus [3,4] is exactly 25 and the cosine fixture with [0,0] refuses.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact cosine ranking without numeric scores (R076)

COS-RANK1 orders exact rational-component vectors against one fixed nonzero query. Let p=dot(q,x) and n=dot(x,x)>0. Positive p precedes zero, which precedes negative. Same positive sign: larger p1²*n2 beats p2²*n1; same negative sign: reverse the comparison. Exact tie or two zeros use the pinned unique ascending typed identity. Cross-cancel/compare rationals with checked work, no square root or floating-point approximation.

## Multimodal identity and typed coordinates (R081)

Choose squared L2 or COS-RANK1 by the pinned qualified operation; neither implies the other or authorizes cosine score materialization. With q=(1,0), negative candidates x=(−2,1) and y=(−1,1), rank y before x because −1/√2 is greater than −2/√5; squaring before sign partition would reverse this relative order. Compare exactly and keep ties keyed by authorized identity.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M08-028](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-028).

Admit only the exact metric and context declared by the qualified profile; equality of lengths does not qualify cross-model scoring. Rank-only cosine may compare exact order without furnishing a materialized or rounded score; an unsupported request fails before reading approximate candidates. Fixture changing the metric or embedding-space edition cannot reuse an existing authorization and candidate proof.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ExactSquaredL2 takes same-typed admitted vectors, one immutable metric context and work grant; visit each index once, compute exact difference, square and add in the declared numeric domain, then give score identity and tie evidence without a square root. Fixture query (0,0) and candidates (3,4),(0,5) both score 25 and tie by canonical key; overflow in bounded work or a dimension mismatch yields no approximate/rankable score.

## Paired interface R089 · N11

[Integration rule N11](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n11) · [Counterpart](../../../../crates/samueldb-model/src/embedding_space.contract.md).

N11 ← crates/samueldb-model/src/embedding_space.contract.md. ScoreVectorPair(spaceBinding,left,right,grant) checks each operand belongs to the exact bound descriptor, then computes only the admitted operator and returns score or rank evidence as declared. Exact squared L2 for (0,0) against (3,4) and (0,5) ties at 25; different space, insufficient work or rank-only profile requesting materialized score is refusal before candidate result release.

## Paired interface R093 · N06

[Integration rule N06](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n06) · [Counterpart](../../../../crates/samueldb-model/src/vector/mod.contract.md).

N06 ← crates/samueldb-model/src/vector/mod.contract.md. EvaluateBoundVectorMetric verifies qualified role against requested computation and compares only canonical admitted components with bounded exact work. Fixture under exact squared L2, vectors [0,0] and [3,4] yield 25, whereas a separately qualified rank-only binding cannot output that computation or synthesize a cosine score; refusing unmatched role leaves no partial distance.

## Implementation acceptance R094-MODEL-26

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

In separately qualified exact squared L2, source (2,−1) to target (−1,3) has score 25 (9+16), single exact numeric result after all terms and scope checks. A target with three coordinates or incompatible metric/space is unsupported, and running out of arithmetic grants after first term cannot emit 9 as a rankable result.

## End-to-end schedule R099-N08-3

[Implementation schedule N08](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n08) · [Step 1](../../../../crates/samueldb-model/src/vector/vector.contract.md#end-to-end-schedule-r099-n08-1) · [Step 2](../../../../crates/samueldb-model/src/embedding_space.contract.md#end-to-end-schedule-r099-n08-2). Documentary acceptance only; not executed.

N08 role 3/3 · For both qualified candidates exact squared L2 to (1,2) equals 5; resolve tie by ascending canonical revision key under the applicable exact ranking profile. When authorized generation changes before result admission, discard pending complete list; with missing required candidate evidence no exact list can be published, even if an already scored candidate ties its expected score.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For qualified exact N08 ranking in R099 record frozen scope/space, ordered candidate keys and independent squared-distance oracle: to (1,2), (2,4) and (3,3) both score 5. Compare observed ties using the selected profile's stable key order and negative authorized generation change before response admission. Any late partial release, host-float tie decision or complete label on missing candidate evidence blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Require exact registered vector type/dimension/comparison space, authorized scoped operands and admitted numeric work under existing typed operation boundaries before computing exact score/rank evidence. Return only the requested qualified logical metric result to caller, which owns complete ranking and response fence. Model must not add a direct independent numeric/codec/index/provider authority; unavailable type/operation binding, coverage or grant refuses rather than approximates.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Exact qualified squared L2 requires same admitted vector shape/domain and complete checked arithmetic; a rank-only metric cannot yield materialized score, and a budget stop mid-term yields no score or ordering. Release private accumulators, not the source vectors; retry only the explicit eligible metric/output class and full grant, with no rounding, approximation or candidate fallback silently substituted.

## Master clause reconciliation R119 M09-046

[Pinned master clause M09-046](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L419-L419) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-046). Reviewed-partial; design only, runtime NotRun.

Keep qualified squared L2 score, exact cosine comparison and rank-only output capability distinct. A monotone score transform can preserve ranking without qualifying returned metric values or threshold semantics. Under exact squared L2 from (0,0) to (3,4), the approved value is 25, not 5; if caller demands distance or unsupported score, refuse rather than silently applying a root or treating rank-equivalent scores as interchangeable.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-V1 exact candidate: qualified same-space operands and complete exact score/order proof are prerequisites, not consequences of scalar numeric support or approximate candidates. Refuse unqualified metric/output rather than rounded score or exact-looking partial rank. Exit requires independent squared L2/typed tie accounting and scoped completeness/control fixtures in [ sdl v1 reference scoring and ranking](../../../../docs/implementation/133-sdl-v1-reference-scoring-and-ranking.md); cosine rank-only and later indexed approximations are separate.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model's declared types/schema/catalog/core/error interfaces bind descriptor, operation and typed exact comparison evidence; use caller-provided qualified arithmetic/metric boundary, not direct model→numeric/index/query dependency. Metric proof gives score/order only, not complete candidate universe or final result release. Unknown space/comparator or missing exact evidence refuses with no approximate substitution.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-SDL-V1-SCORE: qualified query (−1,2), candidates (2,6) and (3,5) both score squared L2 25; independent arithmetic is 3²+4² and 4²+3². Record actual exact values, supported output class and canonical key tie ordering for admitted ranking. Cancel after first term and require no partial score or complete rank; rank-only cosine, if eligible separately, does not qualify these score values.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-SCI-009 · ExactSquaredL2Score](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-sci-009)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L103: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L79: Build prerequisites and handoff R108 | Review section |
| Data model | L3: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | L47: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L85: Failure decisions R116 | Review section |
| Serialization | L83: literal candidate | Review context |
| Compatibility | L97: Release qualification relevance R122 | Review section |
| Observability | L1: Rust contract: crates/samueldb-model/src/vector/metric.rs | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-FA1781BFED72608CA3EA-9E73E878F3 | 14 | requirement_group |
| REQ-FA1781BFED72608CA3EA-53D0C7ED15 | 19 | requirement_group |
| TEST-FA1781BFED72608CA3EA-2B1D6194EB | 24 | evidence_group |
| TEST-FA1781BFED72608CA3EA-0D13250ACB | 73 | evidence_group |
| TEST-FA1781BFED72608CA3EA-2097E7EB35 | 109 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R086; L48: ExactSquaredL2 takes same-typed admitted vectors, one immutable metric context and work grant; visit each index once, compute exact difference, square and add in the declared numeric domain, then give score identity and tie evidence without a square root. Fixture query (0,0) and candidates (3,4),(0,5) both score 25 and tie by canonical key; overflow in bounded work or a dimension mismatch yields no approximate/rankable score. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Validate model, dimension and numeric profile before exact squared L2, and admit cosine only under a qualified rounded context with zero-norm rule.; existing IDs REQ-FA1781BFED72608CA3EA-9E73E878F3, REQ-FA1781BFED72608CA3EA-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L104–109, Dependency and authority boundary R127; L108: Model's declared types/schema/catalog/core/error interfaces bind descriptor, operation and typed exact comparison evidence; use caller-provided qualified arithmetic/metric boundary, not direct model→numeric/index/query dependency. Metric proof gives score/order only, not complete candidate universe or final result release. Unknown space/comparator or missing exact evidence refuses with no approximate substitution.; existing IDs TEST-FA1781BFED72608CA3EA-2097E7EB35 | Review applicability and completeness |
| Failure/recovery | L86–91, Failure decisions R116; L90: Exact qualified squared L2 requires same admitted vector shape/domain and complete checked arithmetic; a rank-only metric cannot yield materialized score, and a budget stop mid-term yields no score or ordering. Release private accumulators, not the source vectors; retry only the explicit eligible metric/output class and full grant, with no rounding, approximation or candidate fallback silently substituted. | Review applicability and completeness |
| Acceptance evidence | L110–115, Implementation evidence packet R133; L114: V133-SDL-V1-SCORE: qualified query (−1,2), candidates (2,6) and (3,5) both score squared L2 25; independent arithmetic is 3²+4² and 4²+3². Record actual exact values, supported output class and canonical key tie ordering for admitted ranking. Cancel after first term and require no partial score or complete rank; rank-only cosine, if eligible separately, does not qualify these score values.; existing IDs TEST-FA1781BFED72608CA3EA-2097E7EB35 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-FA1781BFED72608CA3EA-9E73E878F3, REQ-FA1781BFED72608CA3EA-53D0C7ED15 and existing verification identifiers TEST-FA1781BFED72608CA3EA-2097E7EB35 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Admitted space, vectors and arithmetic context → typed score/ordering evidence. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [453-r122-master-dispositions-and-qualified-release-gates.md](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md) · [133-sdl-v1-reference-scoring-and-ranking.md](../../../../docs/implementation/133-sdl-v1-reference-scoring-and-ranking.md) · [135-sdl-v1-fixtures-and-paths.md](../../../../docs/implementation/135-sdl-v1-fixtures-and-paths.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [420-r089-paired-interface-consistency-review.md](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md).

### Normative behaviour and paired acceptance

**REQ-FA1781BFED72608CA3EA-R153-01.** MUST compute exact squared L2 under qualified numeric domain, without approximate substitute

**TEST-FA1781BFED72608CA3EA-R153-01 (NotRun; verifies REQ-FA1781BFED72608CA3EA-R153-01).** Vectors [1,2] and [4,6], result 25 exactly; inject rounded estimate 24.999 and refuse exact label. (NotRun).

**REQ-FA1781BFED72608CA3EA-R153-02.** MUST validate zero-norm cosine rule independently of equal dimension

**TEST-FA1781BFED72608CA3EA-R153-02 (NotRun; verifies REQ-FA1781BFED72608CA3EA-R153-02).** [0,0] and [1,1] cannot produce cosine score under qualified zero-norm refusal; unknown metric cannot fallback to L2. (NotRun).

### Applicability and remaining decisions

Later SDL-V1 exact, cosine separately qualified. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish admitted space, vectors and arithmetic context under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use exact component-domain operations for squared L2, with no sqrt or float coercion. Check type/space before arithmetic; comparator/refusal remains typed. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [135-sdl-v1-fixtures-and-paths.md](../../../../docs/implementation/135-sdl-v1-fixtures-and-paths.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md).

**REQ-FA1781BFED72608CA3EA-R193-01.** Use exact component-domain operations for squared L2, with no sqrt or float coercion; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-FA1781BFED72608CA3EA-R193-01 (NotRun; verifies REQ-FA1781BFED72608CA3EA-R193-01).** Squared distance between [9007199254740993] and [9007199254740992] is exactly 1, not 0; invalid space refuses.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** V1 exact numeric comparator, domain and budget qualification.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compute exact Integer squared L2 over matching qualified pair, using borrowed owner exact arithmetic (difference, square, add in declared coordinate order). No root, rank fusion or candidate-universe claim. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [133-sdl-v1-reference-scoring-and-ranking.md](../../../../docs/implementation/133-sdl-v1-reference-scoring-and-ranking.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [embedding_space.contract.md](../embedding_space.contract.md) · [embedding.contract.md](embedding.contract.md) · [mod.contract.md](mod.contract.md) · [vector.contract.md](vector.contract.md).

**REQ-FA1781BFED72608CA3EA-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim.

**TEST-FA1781BFED72608CA3EA-R195-01 (NotRun; verifies REQ-FA1781BFED72608CA3EA-R195-01).** Pair [9007199254740993,-1] vs [9007199254740992,3] yields exactly 17; grant exhaustion after first term never emits 1 as complete score. Actual verification NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/vector/metric.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-VEC1-l2-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-FA1781BFED72608CA3EA-R196-01.** Preserve exact approved role crates/samueldb-model/src/vector/metric.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-FA1781BFED72608CA3EA-R196-01 (NotRun; verifies REQ-FA1781BFED72608CA3EA-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/vector/metric.contract.md membership and scope MODEL-VEC1-l2-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Compute exact squared L2 using Types-mediated Numeric owner add/subtract/multiply, ordered terms and explicit cleanup; no partial score.

**REQ-R236-SRC-VECTOR-METRIC-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-VECTOR-METRIC-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.
