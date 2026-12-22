---
document_id: "SDB-DOC-88DCC4F16034EFFD18B2"
title: "Rust contract: crates/samueldb-index-spatial/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-index-spatial/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-index-spatial/src/lib.contract.md"
implementation_path: "crates/samueldb-index-spatial/src/lib.rs"
parent_contract: "docs/implementation/crates/index-spatial.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-88DCC4F16034EFFD18B2-9E73E878F3","REQ-88DCC4F16034EFFD18B2-53D0C7ED15","REQ-88DCC4F16034EFFD18B2-R153-01","REQ-88DCC4F16034EFFD18B2-R153-02"]
test_ids: ["TEST-88DCC4F16034EFFD18B2-2B1D6194EB","TEST-88DCC4F16034EFFD18B2-82B97136A0","TEST-88DCC4F16034EFFD18B2-AB7845C4C1","TEST-88DCC4F16034EFFD18B2-R153-01","TEST-88DCC4F16034EFFD18B2-R153-02"]
referenced_requirement_ids: ["F41"]
prior_document_sha256: "6194e4e10cb53a659165960b8c2bca89b069247436f3212fe5e85177323c8727"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "182001a39f957c364ff4b49b8a6588643656114deecd1c44810dd2713b7e4c83"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-88DCC4F16034EFFD18B2-9E73E878F3","REQ-88DCC4F16034EFFD18B2-53D0C7ED15"],"dependency":["TEST-88DCC4F16034EFFD18B2-AB7845C4C1"],"verification":["TEST-88DCC4F16034EFFD18B2-AB7845C4C1"]}}
paired_requirement_tests: [{"requirement":"REQ-88DCC4F16034EFFD18B2-R153-01","test":"TEST-88DCC4F16034EFFD18B2-R153-01","status":"NotRun"},{"requirement":"REQ-88DCC4F16034EFFD18B2-R153-02","test":"TEST-88DCC4F16034EFFD18B2-R153-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-index-spatial/src/lib.rs

**SDL-SP1 seam:** SDL-SP1 scope requires conservative candidate completeness, inclusive boundary coverage and authoritative exact refinement, not index-origin truth. [Qualification](../../../docs/implementation/148-sdl-sp1-fixtures-and-paths.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-index-spatial/src/lib.rs` · **Owner:** [index-spatial authority](../../../docs/implementation/crates/index-spatial.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F41](../../../docs/implementation/features/F41.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved same-CRS predicate and snapshot → conservative extent candidates for authorized exact geometry refinement.

This file operates inside the index-spatial boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Preserve possible boundary matches before refinement, bind CRS/axis versions and use policy scopes during seek and output.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
On mismatched CRS or unsafe coverage, report index ineligible instead of projecting or discarding possible matches.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A point on a polygon boundary remains a candidate, while a point in its hole is removed by exact refinement.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Derived index keys, candidate evidence and provider dispatch (R082)

Where closed extent overlap is the qualified conservative filter, reject only when strictly separated on at least one matching axis. Extents [0,1] and [1,2] on one axis remain candidates if the other axes overlap. Refine exact geometry before publishing; a box overlap alone proves no topology.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ExactSpaceQuery, scoped active generation and required candidate cover; output conservative spatial hints, not exact geometry truth. Validate coordinate version and type before lookup, expand boundary-safe candidates and require exact authorized refinement. Release runs on wrong proof. Fixture: touching extents are retained for closed intersects; wrong unit/reference identity cannot claim verified disjointness.

## Paired interface R091 · J10

[Integration rule J10](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j10) · [Counterpart](../../../crates/samueldb-query/src/execution/spatial_filter.contract.md).

J10 producer for execution/spatial_filter. Emit conservative candidates qualified by exact axes/space and same cut; retain closed-boundary touches and proof of cover. If wrong descriptor or uncertain extent, refuse candidate exclusion authority. Fixture: point at query corner remains possible; unsupported swapped axis model cannot claim verified disjointness.

## Paired interface R093 · Q21

[Integration rule Q21](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q21) · [Counterpart](../../../crates/samueldb-query/src/execution/spatial_join.contract.md).

Q21 producer of optional conservative extent evidence for qualified spatial joins. Preserve role tags, candidate superset and closure under exact typed axes/scope/cut; do not collapse duplicate occurrences because bounding boxes match. Fixture: boundary-touching pair remains possible; unavailable extent cover doesn't prove disjointness even for visually non-overlapping cached bounds.

## Implementation acceptance R095-QUERY-11

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B11 conservative closed touch. Under qualified planar exact descriptor produce candidate source record at (2,2) for closed box [0,2]×[0,2]. Replay a similarly covered index with axis order reversed or edge-elision rule and reject use as exclusion evidence. Capture generation/space/closure basis in internal assurance, release leased index if alternate reference required.

## End-to-end schedule R099-Q05-2

[Implementation schedule Q05](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q05) · [Step 1](../../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#end-to-end-schedule-r099-q05-1) · [Step 3](../../../crates/samueldb-query/src/execution/spatial_filter.contract.md#end-to-end-schedule-r099-q05-3). Documentary acceptance only; not executed.

Q05/2 conservative extent proof. Under checked exact same planar reference and cut, candidate source must retain extent touching at (2,2), before authorization/refinement. Control descriptor swaps axes while matching printable CRS and stored bytes: refuse as cover/exclusion witness and release candidate lease. No altered extent or inferred coordinate transform.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Record conservative boundary candidates, qualified descriptor versions, same-cut coverage witness and released extent leases. Independent closed-box bounds over fixture [0,2]×[0,2] require retaining the candidate at (2,2). Silent pruning at open boundary, equal printable CRS with incompatible axes, or unknown stripe treated as disjoint blocks signoff while authoritative geometry remains intact.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Use typed geometry/coordinate qualifiers through approved provider/index interfaces, match reference-space version, axis roles and exact pinned cut before staging conservative extent hints. Send proof and candidates privately to exact geometry query refinement. Missing stripe coverage or mismatched boundary/coordinate context blocks exclusion; no epsilon, implicit transformation or authoritative geometry result from extent summary.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Qualified closed extent cover may preserve candidate at a touching boundary for exact authorized refinement. Missing stripe proof, unsupported CRS/axes or stale extent generation cannot supply proof of disjointness. Candidate owner closes leased seek and hands typed ineligibility to query; retry only by same-cut conservative qualified evidence or independently authorized exact reference, not implicit coordinate transforms or dropping candidate.

## Master clause reconciliation R118 M16-010

[Pinned master clause M16-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L886-L886) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m16-010). Reviewed-partial; design only, runtime NotRun.

Treat each candidate extent as conservative only for the registered closed/open predicate, axis order and planar reference descriptor. Verify hull summaries and inclusion convention for the query's boundary before suppressing candidate regions; under a closed query never use an open-edge extent proof to drop a boundary-only match. Corrupt or incomparable extent leaves reference evaluation authority with query and underlying data.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later optional exact-covered spatial candidate family for independently qualified spatial profiles. Require same typed CRS/axes, conservative closed-boundary superset/parity and proof-blocked failure behavior under actual authorized scope. G1-V cannot infer spatial index eligibility from a typed storage result; disabled behavior is qualified same-cut model reference if supported, or refuse rather than dropping possible geometry.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use index-api/types/numeric/resource/error for exact conservative extent candidate evidence under injected provider lease. Qualified coordinate descriptors come from owner/binder; no independent GIS runtime or unapproved transform edge. Query owns exact residual and publication. Mismatched CRS/version or incomplete extent proof cannot exclude rows or imply disjointness; refuse candidate suppression instead of projecting coordinates opportunistically.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Use qualified conservative index covers for closed intersection at point (2,2) on [0,2]×[0,2]. Independent exact bounding test insists the touching candidate is retained, but authoritative residual determines result. Change physical stripe cover, reference axes or live generation while keeping bytes same; candidate cannot suppress rows. Keep covered-span/corner witness and lease disposition, no inferred filter authority by registration.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R129 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R110 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R124 | Review section |
| Observability | L29: Derived index keys, candidate evidence and provider dispatch (R082) | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-index-spatial/src/lib.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-88DCC4F16034EFFD18B2-9E73E878F3 | 14 | requirement_group |
| REQ-88DCC4F16034EFFD18B2-53D0C7ED15 | 19 | requirement_group |
| TEST-88DCC4F16034EFFD18B2-2B1D6194EB | 24 | evidence_group |
| TEST-88DCC4F16034EFFD18B2-82B97136A0 | 63 | evidence_group |
| TEST-88DCC4F16034EFFD18B2-AB7845C4C1 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/index-spatial.md](../../../docs/implementation/crates/index-spatial.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R087; L38: Input ExactSpaceQuery, scoped active generation and required candidate cover; output conservative spatial hints, not exact geometry truth. Validate coordinate version and type before lookup, expand boundary-safe candidates and require exact authorized refinement. Release runs on wrong proof. Fixture: touching extents are retained for closed intersects; wrong unit/reference identity cannot claim verified disjointness. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Preserve possible boundary matches before refinement, bind CRS/axis versions and use policy scopes during seek and output.; existing IDs REQ-88DCC4F16034EFFD18B2-9E73E878F3, REQ-88DCC4F16034EFFD18B2-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R129; L98: Use index-api/types/numeric/resource/error for exact conservative extent candidate evidence under injected provider lease. Qualified coordinate descriptors come from owner/binder; no independent GIS runtime or unapproved transform edge. Query owns exact residual and publication. Mismatched CRS/version or incomplete extent proof cannot exclude rows or imply disjointness; refuse candidate suppression instead of projecting coordinates opportunistically.; existing IDs TEST-88DCC4F16034EFFD18B2-AB7845C4C1 | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R114; L80: Qualified closed extent cover may preserve candidate at a touching boundary for exact authorized refinement. Missing stripe proof, unsupported CRS/axes or stale extent generation cannot supply proof of disjointness. Candidate owner closes leased seek and hands typed ineligibility to query; retry only by same-cut conservative qualified evidence or independently authorized exact reference, not implicit coordinate transforms or dropping candidate. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R132; L104: Use qualified conservative index covers for closed intersection at point (2,2) on [0,2]×[0,2]. Independent exact bounding test insists the touching candidate is retained, but authoritative residual determines result. Change physical stripe cover, reference axes or live generation while keeping bytes same; candidate cannot suppress rows. Keep covered-span/corner witness and lease disposition, no inferred filter authority by registration.; existing IDs TEST-88DCC4F16034EFFD18B2-AB7845C4C1 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-88DCC4F16034EFFD18B2-9E73E878F3, REQ-88DCC4F16034EFFD18B2-53D0C7ED15 and existing verification identifiers TEST-88DCC4F16034EFFD18B2-AB7845C4C1 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Same-CRS boundary query and cover to conservative extent candidates.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [index-spatial.md](../../../docs/implementation/crates/index-spatial.md).

### Normative behaviour and paired acceptance

**REQ-88DCC4F16034EFFD18B2-R153-01.** Provider MUST preserve closed-boundary contacts for exact refinement.

**TEST-88DCC4F16034EFFD18B2-R153-01 (NotRun; verifies REQ-88DCC4F16034EFFD18B2-R153-01).** NotRun — Query box [4,6]×[4,6] against extent [6,8]×[6,8]; touching corner remains candidate.

**REQ-88DCC4F16034EFFD18B2-R153-02.** Provider MUST refuse candidate exclusion on mismatched CRS or axis role.

**TEST-88DCC4F16034EFFD18B2-R153-02 (NotRun; verifies REQ-88DCC4F16034EFFD18B2-R153-02).** NotRun — Same coordinate numbers with swapped axis metadata; no disjointness proof issued.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
