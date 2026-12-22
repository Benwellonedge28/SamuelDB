---
document_id: "SDB-DOC-110D6CB4C9B6AA1F7FF6"
title: "Rust contract: crates/samueldb-index-vector/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-index-vector/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-index-vector/src/lib.contract.md"
implementation_path: "crates/samueldb-index-vector/src/lib.rs"
parent_contract: "docs/implementation/crates/index-vector.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-110D6CB4C9B6AA1F7FF6-813FFB0E44","REQ-110D6CB4C9B6AA1F7FF6-6D2BA34116","REQ-110D6CB4C9B6AA1F7FF6-R153-01","REQ-110D6CB4C9B6AA1F7FF6-R153-02"]
test_ids: ["TEST-110D6CB4C9B6AA1F7FF6-A2E94225D0","TEST-110D6CB4C9B6AA1F7FF6-E3C1872F0A","TEST-110D6CB4C9B6AA1F7FF6-D7459C4D65","TEST-110D6CB4C9B6AA1F7FF6-R153-01","TEST-110D6CB4C9B6AA1F7FF6-R153-02"]
referenced_requirement_ids: ["F42","P099"]
prior_document_sha256: "d1215d6f88772ea7ccac96affb799d83d80b06f7c812975d156ad9f4521b4b83"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "307d7527d536607942ae0efe9069d405ee15d6b034c0dfd4e3fb008fed83a4d0"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-110D6CB4C9B6AA1F7FF6-813FFB0E44","REQ-110D6CB4C9B6AA1F7FF6-6D2BA34116"],"dependency":["TEST-110D6CB4C9B6AA1F7FF6-D7459C4D65"],"verification":["TEST-110D6CB4C9B6AA1F7FF6-D7459C4D65"]}}
paired_requirement_tests: [{"requirement":"REQ-110D6CB4C9B6AA1F7FF6-R153-01","test":"TEST-110D6CB4C9B6AA1F7FF6-R153-01","status":"NotRun"},{"requirement":"REQ-110D6CB4C9B6AA1F7FF6-R153-02","test":"TEST-110D6CB4C9B6AA1F7FF6-R153-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-index-vector/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-index-vector/src/lib.rs` · **Owner:** [index-vector authority](../../../docs/implementation/crates/index-vector.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F42](../../../docs/implementation/features/F42.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped embedding space, query vector and requested exact or ANN profile → candidates with metric, mode and snapshot provenance.

This file operates inside the index-vector boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Respect authorized predicate scope, stable ties and qualified dimensions, and require explicit opt-in before approximate retrieval.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
If filtering or compatibility cannot be proved, use a permitted exact bounded path or return explicit unsupported/incomplete status.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** ANN under restricted fixture never leaks candidates from denied rows, and a caller requesting exact cannot receive unlabeled approximation.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact cosine ranking without numeric scores (R076)

Do not serve COS-RANK1 from a descriptor/candidate index qualified only for L2, ANN or rounded cosine. A future exact index requires proof of complete rank and tie coverage under this exact signed comparison, including negative scores and all required error observations.

## Derived index keys, candidate evidence and provider dispatch (R082)

Keep ANN candidate production and exact ranking permission distinct. For exact mode the caller must obtain authoritative exhaustive evidence or another qualified exact certificate; insufficient ANN recall cannot be relabelled exact. Stable tie-break uses governed row identity under the chosen metric, not insertion order; expired embedding generation invalidates the run.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-047](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-047), [M16-007](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m16-007).

A vector index identifies metric, coordinate type, fixed space and pinned authoritative source scope. Approximate candidates may rank approximately only by explicit admission; a top-k rescore of an ANN candidate subset cannot certify exact coverage. Same dimension and matching metric with the wrong model space refuse before scanning.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input MetricSpaceDescriptor, scoped candidate request and provider quality class; output scoped candidate identities with explicit quality/coverage status. Validate same model/metric/type and exactness request before opening provider; no exact answer from ANN-only proof. Discard stale provider result and release lease. Fixture: qualified approximate result stays approximate after exact rescoring; same dimension but changed space refuses before request.

## Paired interface R091 · J07

[Integration rule J07](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j07) · [Counterpart](../../../crates/samueldb-query/src/execution/exact_nearest.contract.md).

J07 producer for execution/exact_nearest. Carry admitted space/metric, snapshot/candidate scope and exact-versus-approximate evidence to the operator; quality statistics never imply exact cover. Close provider lease on mismatch. Fixture: authorized complete reference evidence across same space may proceed; ANN candidate subset stays incomplete for exact SDL-V1, even if its rows are individually valid.

## Implementation acceptance R095-QUERY-10

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B10 exact rescore is not exact cover. Optional approximate request for space E may return candidate ID a under admitted quality marker. Feed the same candidate to an exact request with authorized data containing a nearer omitted b; scanner cannot produce complete exact evidence. Preserve approximate label after local exact scoring and close its lease on incompatible use, without disclosing b outside scope.

## End-to-end schedule R099-Q04-2

[Implementation schedule Q04](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q04) · [Step 1](../../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#end-to-end-schedule-r099-q04-1) · [Step 3](../../../crates/samueldb-query/src/execution/exact_nearest.contract.md#end-to-end-schedule-r099-q04-3). Documentary acceptance only; not executed.

Q04/2 provider evidence. For granted compatible scope/space, any optional vector index emits explicitly scoped candidate evidence with qualified coverage class, not direct top-k truth. In fixture rows b=(0,5), a=(3,4) tie and complete reference cover may proceed. Control ANN-only source containing b but missing a is not exact cover; close lease or replan through independent qualified full reference.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Collect admitted space/metric quality attributes, candidate identities and quality provenance before optional exact scoring. Independent complete scan over (3,4) and (0,5) against zero ties at 25 and chooses authorized a before b. ANN subset containing only b cannot prove exactness from re-scoring; any exact completion label or mismatched-space reuse under that control blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Use qualified index-api provider/space descriptor and exact candidate role under explicitly admitted quality class. Bind model, dimension, type and metric to pinned scope before lookup, then pass candidate identities and actual cover/quality to retrieval owner. Unknown required coverage or incompatible space stops exact candidate use; ANN evidence, equal dimensions or re-scoring never create exactness or automatic cross-profile downgrade.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Matching space/dimension/metric plus independently complete scope may supply exact-refinement candidate evidence. ANN subset or wrong embedding space is only approximate or ineligible as declared and never a complete exact result. Close unsupported probe and let query select independently qualified same-cut exact reference or refuse; no rescoring-to-exact or fallback to hosted vector/model provider.

## Master clause reconciliation R118 M16-007

[Pinned master clause M16-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L881-L881) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m16-007). Reviewed-partial; design only, runtime NotRun.

Carry effective candidate-domain proof separately from metric metadata: the domain reflects qualified visibility, required filters and provider coverage at the same cut. Exact scoring of every returned candidate says nothing about omitted eligible members outside an approximate candidate budget. An adaptive index replacement with same metric/space must still supply independently valid cover under the requester role before supporting an exact query.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later optional exact/candidate vector indexing, not G1-V scalar typed reads and not enabled merely by SDL-V1 exact reference ranking. Need same-space comparator/coverage proof, actual authorized exact-versus-approximate result labeling and missing-candidate control. Requalify changed metric/model space. Until then use separately admitted exact reference only or refuse, never promote ANN rescoring to exact answer.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use index-api/types/numeric/resource/error descriptions of admitted embedding space and typed candidate metric, no direct hosted inference, query optimizer or active catalog edge. Provider returns scoped identities and quality proof under its own lease; retrieval owner adjudicates authorized exact coverage and scoring. Wrong space or missing cover stops exact use, not model invocation, automatic ANN promotion or metric substitution.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Optional vector-index worksheet uses q zero, authorized a=(3,4), b=(0,5) and TOP 1 stable key ascending. Independent exact scan yields a; candidate-only provider returning only b with valid metric/shape is not exact cover. Retain metric/space/quality and individually admitted presence of cover/refinement evidence; wrong shape-compatible space refuses before provider dispatch and no ANN upgrade.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L18: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R125 | Review section |
| Observability | L31: Derived index keys, candidate evidence and provider dispatch (R082) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-index-vector/src/lib.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-110D6CB4C9B6AA1F7FF6-813FFB0E44 | 12 | requirement_group |
| REQ-110D6CB4C9B6AA1F7FF6-6D2BA34116 | 17 | requirement_group |
| TEST-110D6CB4C9B6AA1F7FF6-A2E94225D0 | 22 | evidence_group |
| TEST-110D6CB4C9B6AA1F7FF6-E3C1872F0A | 65 | evidence_group |
| TEST-110D6CB4C9B6AA1F7FF6-D7459C4D65 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/index-vector.md](../../../docs/implementation/crates/index-vector.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: Input MetricSpaceDescriptor, scoped candidate request and provider quality class; output scoped candidate identities with explicit quality/coverage status. Validate same model/metric/type and exactness request before opening provider; no exact answer from ANN-only proof. Discard stale provider result and release lease. Fixture: qualified approximate result stays approximate after exact rescoring; same dimension but changed space refuses before request. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Respect authorized predicate scope, stable ties and qualified dimensions, and require explicit opt-in before approximate retrieval.; existing IDs REQ-110D6CB4C9B6AA1F7FF6-813FFB0E44, REQ-110D6CB4C9B6AA1F7FF6-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R129; L100: Use index-api/types/numeric/resource/error descriptions of admitted embedding space and typed candidate metric, no direct hosted inference, query optimizer or active catalog edge. Provider returns scoped identities and quality proof under its own lease; retrieval owner adjudicates authorized exact coverage and scoring. Wrong space or missing cover stops exact use, not model invocation, automatic ANN promotion or metric substitution.; existing IDs TEST-110D6CB4C9B6AA1F7FF6-D7459C4D65 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R113; L82: Matching space/dimension/metric plus independently complete scope may supply exact-refinement candidate evidence. ANN subset or wrong embedding space is only approximate or ineligible as declared and never a complete exact result. Close unsupported probe and let query select independently qualified same-cut exact reference or refuse; no rescoring-to-exact or fallback to hosted vector/model provider. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R133; L106: Optional vector-index worksheet uses q zero, authorized a=(3,4), b=(0,5) and TOP 1 stable key ascending. Independent exact scan yields a; candidate-only provider returning only b with valid metric/shape is not exact cover. Retain metric/space/quality and individually admitted presence of cover/refinement evidence; wrong shape-compatible space refuses before provider dispatch and no ANN upgrade.; existing IDs TEST-110D6CB4C9B6AA1F7FF6-D7459C4D65 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-110D6CB4C9B6AA1F7FF6-813FFB0E44, REQ-110D6CB4C9B6AA1F7FF6-6D2BA34116 and existing verification identifiers TEST-110D6CB4C9B6AA1F7FF6-D7459C4D65 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Pinned embedding-space metric, mode and quality profile to candidate identities.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [index-vector.md](../../../docs/implementation/crates/index-vector.md).

### Normative behaviour and paired acceptance

**REQ-110D6CB4C9B6AA1F7FF6-R153-01.** Provider MUST NOT report ANN ranking as exact without qualified complete rank and tie evidence.

**TEST-110D6CB4C9B6AA1F7FF6-R153-01 (NotRun; verifies REQ-110D6CB4C9B6AA1F7FF6-R153-01).** NotRun — ANN returns two rows at score 0.8 but omits third tied row; exact top-k request refuses qualification.

**REQ-110D6CB4C9B6AA1F7FF6-R153-02.** Provider MUST validate model identity, element type and metric, not dimension alone.

**TEST-110D6CB4C9B6AA1F7FF6-R153-02 (NotRun; verifies REQ-110D6CB4C9B6AA1F7FF6-R153-02).** NotRun — Two three-dimensional embeddings use separate model versions and L2 versus cosine; no cross-space search by length alone.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
