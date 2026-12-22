---
document_id: "SDB-DOC-708E1753161BAFF4BB8E"
title: "Rust contract: crates/samueldb-index-api/src/index_provider.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 164
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-index-api/src/index_provider.rs"
contract_level: 4
design_path: "crates/samueldb-index-api/src/index_provider.contract.md"
implementation_path: "crates/samueldb-index-api/src/index_provider.rs"
parent_contract: "docs/implementation/crates/index-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-708E1753161BAFF4BB8E-813FFB0E44","REQ-708E1753161BAFF4BB8E-6D2BA34116","REQ-708E1753161BAFF4BB8E-R153-01","REQ-708E1753161BAFF4BB8E-R153-02","REQ-708E1753161BAFF4BB8E-R164-01"]
test_ids: ["TEST-708E1753161BAFF4BB8E-A2E94225D0","TEST-708E1753161BAFF4BB8E-48C4A42302","TEST-708E1753161BAFF4BB8E-E7C1DD2897","TEST-708E1753161BAFF4BB8E-R153-01","TEST-708E1753161BAFF4BB8E-R153-02","TEST-708E1753161BAFF4BB8E-R164-01"]
referenced_requirement_ids: ["F18","F46","P099"]
prior_document_sha256: "3109602b5c9778072984bec5aaf72535801466e583e827bd8ddf2417f5705a65"
source_revision: "Rev145"
coverage_status: "R164 typed reference Query and advisory index design; Q0 scoped gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1a28d4a0e0618bae657010a8fd75d0612a28e02acbd46074ebb3d3b324518c5f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-708E1753161BAFF4BB8E-813FFB0E44","REQ-708E1753161BAFF4BB8E-6D2BA34116"],"dependency":["TEST-708E1753161BAFF4BB8E-E7C1DD2897"],"verification":["TEST-708E1753161BAFF4BB8E-E7C1DD2897"]}}
paired_requirement_tests: [{"requirement":"REQ-708E1753161BAFF4BB8E-R153-01","test":"TEST-708E1753161BAFF4BB8E-R153-01","status":"NotRun"},{"requirement":"REQ-708E1753161BAFF4BB8E-R153-02","test":"TEST-708E1753161BAFF4BB8E-R153-02","status":"NotRun"},{"requirement":"REQ-708E1753161BAFF4BB8E-R164-01","test":"TEST-708E1753161BAFF4BB8E-R164-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-index-api/src/index_provider.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-index-api/src/index_provider.rs` · **Owner:** [index-api authority](../../../docs/implementation/crates/index-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F18](../../../docs/implementation/features/F18.md), [F46](../../../docs/implementation/features/F46.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed plan/criteria, permission context and snapshot → scoped bounded rows or derived candidates

This file operates inside the index-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind policy+comparator first, use exact or declared approximation and supported ordering; indexes refine not authoritative

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported for incompatible operator/version, typed terminal failure on bounds

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compare reference and optimized cases with hidden rows and cancellation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Commit-aligned online index cutover (R070)

Qualified staging consumes committed before/after row versions at the pinned cut sequence. Atomically apply the whole commit posting difference and exact physical/logical progress, including no-posting commits. Exact replay is idempotent; contradictory identity/digest or expected-old mismatch invalidates this stage.

## Derived index keys, candidate evidence and provider dispatch (R082)

Return a manifest of supported index operations keyed by descriptor semantics, including covered shapes and exact candidate-completeness obligations. Planner must consider a filtered range unsupported when only unfiltered search was qualified; it cannot infer support from the trait or request mode name.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-069](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-069), [M16-001](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m16-001), [M39-141](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-141).

Providers register read-only candidate/evidence capabilities by family, descriptor generation and supported qualifier class. Admission requires an independent exact refinement and complete coverage witness for replacement of an authoritative scan. Registration cannot grant storage/catalog mutation; an unknown required qualifier refuses candidate-based suppression.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M06-009](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-009), [M56-016](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-016), [M57-005](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-005), [M57-023](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-023).

Expose an independently qualified derived-access interface whose missing or inconsistent postings are never proof of authoritative absence. Exact residual checks and required completeness come from the owning read basis, not provider branding. Drop one candidate posting under fixture authority and test complete-reference fallback only if explicitly qualified on the same cut; otherwise refuse.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input RegisteredFamily, UsageRequest and exact candidate-contract evidence; output qualified eligibility plus declared candidate role, not rows or publication. Bind descriptor generation, scope/comparator and coverage class before opening provider path; reject required unknown qualifier and close any provisional lease. Fixture: complete exact range candidate path with admitted residual can proceed; vector recall statistics alone are not completeness proof.

## Paired interface R089 · Q06

[Integration rule Q06](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q06) · [Counterpart](../../../crates/samueldb-index-api/src/index_scan.contract.md).

Q06 · Producer for index_scan. Return candidate-source evidence tied to the admitted descriptor generation, typed bounds, scope/cut and explicit complete/approximate proof class. Candidate provider cannot publish authoritative rows; fail before opening a stale generation or cleanly close after unexpected evidence. Fixture: same-scope candidate superset proof can be consumed; ANN-only quality marker cannot attest complete exact range.

## Implementation acceptance R096-QUERY-07

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C07 provider evidence downgrade trap. Optional provider P supplies qualified exact typed cover for admitted same-cut span. Hold returned rows constant but change its advertised quality class to approximate or weaken terminal proof; no exact suppression, fallback only through same-cut independently admitted reference or refusal. Label private candidate proof class, no rows released from unqualified lease, and require cursor cleanup.

## End-to-end schedule R101-Q04-2

[Implementation schedule Q04](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q04) · [Step 1](../../../crates/samueldb-index-hash/src/lib.contract.md#end-to-end-schedule-r101-q04-1) · [Step 3](../../../crates/samueldb-index-api/src/index.contract.md#end-to-end-schedule-r101-q04-3). Documentary acceptance only; not executed.

Q04 role 2. Qualify optional provider result against equality role, candidate cover and pinned cut; recheck exact key/visibility via authoritative refinement. Matched proof can admit key 2. Control a provider marking order/coverage unsupported denies exact substitute; close candidate cursor before fallback, retain declared evidence class rather than accepting identical row payload as proof.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Record exactly admitted family, descriptor/comparator generations, candidate-versus-authoritative role and independently qualified coverage proof at the same cut. Compare approved reference results with candidate-refined rows after deliberately dropping one eligible occurrence. Report exact qualification only when completeness and parity hold; accepting the partial set due to favorable cost or quality score fails signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Define provider-facing request and candidate/evidence outputs over allowed core/types/resource/error boundaries. Owner/caller supplies admitted scope, descriptor and read-cut witness; provider binds lease and checks coverage before handing private candidates back to query's authoritative refinement and policy gate. No reverse query or concrete storage dependency; unsupported qualifier or unknown coverage means refusal, never forged exact or active index evidence.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Complete scoped candidate-cover witness may qualify independent exact refinement. Same candidate rows with absent terminal proof, mismatched comparator or approximate class cannot be promoted to exact provider output. Close tentative candidate lease and route typed ineligibility to query. Retry with independent same-cut reference/coverage, not interpreting partial success as empty or widening fields/projection.

## Master clause reconciliation R118 M16-001

[Pinned master clause M16-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L873-L873) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m16-001). Reviewed-partial; design only, runtime NotRun.

Registration must describe candidate-only/refined access, evidence input dependencies and work ownership independently of family identity. A recognized family with missing qualifier, exact comparator or complete-coverage contract cannot be admitted by combining separately offered features. Pass provider refusal and lease status to optimizer/refinement owner; do not let a new provider register an authoritative row or publication callback behind a capability name.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later separately qualified optional derived-index access, not a blocker for first G1-V complete typed reference scan. Enable only after actual provider descriptor/comparator, authorization and independent same-cut candidate-cover/refinement proof; a qualifying provider build alone is not runtime witness. Continue admitted reference path with explicit ResourceExhausted if it cannot finish; no use of unqualified candidate-only source to suppress authoritative data.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Index API depends on core/types/resource/error for scoped descriptor/evidence ports; family providers implement the contract through approved assembly, not an API dependency on concrete B-tree/vector implementations or query planning. Query owner independently checks refinement, visibility and release. Unknown coverage or comparator mismatch keeps path ineligible and blocks provider self-promotion.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Optional provider matrix takes identical candidate rows [a] under a complete authorized superset set {a} and an approximate candidate subset of authoritative {a,b}. Independent reference plus proof-class checks admit first only. Change only qualifier or generation, still refuse exact use before release; retain registration, returned candidate/proof role, same-cut fallback/refusal and zero unauthorized authority changes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-index-api/src/index_provider.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R086 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L83: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L95: Release qualification relevance R122 | Review section |
| Observability | L31: Derived index keys, candidate evidence and provider dispatch (R082) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-index-api/src/index_provider.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-708E1753161BAFF4BB8E-813FFB0E44 | 12 | requirement_group |
| REQ-708E1753161BAFF4BB8E-6D2BA34116 | 17 | requirement_group |
| TEST-708E1753161BAFF4BB8E-A2E94225D0 | 22 | evidence_group |
| TEST-708E1753161BAFF4BB8E-48C4A42302 | 71 | evidence_group |
| TEST-708E1753161BAFF4BB8E-E7C1DD2897 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/index-api.md](../../../docs/implementation/crates/index-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L48–53, Implementation handoff R086; L52: Input RegisteredFamily, UsageRequest and exact candidate-contract evidence; output qualified eligibility plus declared candidate role, not rows or publication. Bind descriptor generation, scope/comparator and coverage class before opening provider path; reject required unknown qualifier and close any provisional lease. Fixture: complete exact range candidate path with admitted residual can proceed; vector recall statistics alone are not completeness proof. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Bind policy+comparator first, use exact or declared approximation and supported ordering; indexes refine not authoritative; existing IDs REQ-708E1753161BAFF4BB8E-813FFB0E44, REQ-708E1753161BAFF4BB8E-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L102–107, Dependency and authority boundary R126; L106: Index API depends on core/types/resource/error for scoped descriptor/evidence ports; family providers implement the contract through approved assembly, not an API dependency on concrete B-tree/vector implementations or query planning. Query owner independently checks refinement, visibility and release. Unknown coverage or comparator mismatch keeps path ineligible and blocks provider self-promotion.; existing IDs TEST-708E1753161BAFF4BB8E-E7C1DD2897 | Review applicability and completeness |
| Failure/recovery | L84–89, Failure decisions R115; L88: Complete scoped candidate-cover witness may qualify independent exact refinement. Same candidate rows with absent terminal proof, mismatched comparator or approximate class cannot be promoted to exact provider output. Close tentative candidate lease and route typed ineligibility to query. Retry with independent same-cut reference/coverage, not interpreting partial success as empty or widening fields/projection. | Review applicability and completeness |
| Acceptance evidence | L108–114, Implementation evidence packet R133; L112: Optional provider matrix takes identical candidate rows [a] under a complete authorized superset set {a} and an approximate candidate subset of authoritative {a,b}. Independent reference plus proof-class checks admit first only. Change only qualifier or generation, still refuse exact use before release; retain registration, returned candidate/proof role, same-cut fallback/refusal and zero unauthorized authority changes.; existing IDs TEST-708E1753161BAFF4BB8E-E7C1DD2897 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-708E1753161BAFF4BB8E-813FFB0E44, REQ-708E1753161BAFF4BB8E-6D2BA34116 and existing verification identifiers TEST-708E1753161BAFF4BB8E-E7C1DD2897 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Admitted operation criteria and capability evidence to scoped provider eligibility.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [index-api.md](../../../docs/implementation/crates/index-api.md) · [index_descriptor.contract.md](index_descriptor.contract.md) · [index_error.contract.md](index_error.contract.md).

### Normative behaviour and paired acceptance

**REQ-708E1753161BAFF4BB8E-R153-01.** Provider MUST declare supported predicate shape, comparator and cover completeness before dispatch.

**TEST-708E1753161BAFF4BB8E-R153-01 (NotRun; verifies REQ-708E1753161BAFF4BB8E-R153-01).** NotRun — Register unfiltered ANN provider and request filter-aware exact query; no exact capability is inferred.

**REQ-708E1753161BAFF4BB8E-R153-02.** Provider MUST NOT self-promote unqualified generation to live eligibility.

**TEST-708E1753161BAFF4BB8E-R153-02 (NotRun; verifies REQ-708E1753161BAFF4BB8E-R153-02).** NotRun — Return matching descriptor but incomplete build coverage from provider; registry and query continue to refuse.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Design-only first G1-V adjunct. The reference implementation is the only selected query path; no physical provider, online activation, dependency, format, write, runtime claim or D4 promotion is implied.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [index.contract.md](index.contract.md) · [Cargo.toml.contract.md](../../samueldb-index-btree/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../samueldb-index-hash/Cargo.toml.contract.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md).

**REQ-708E1753161BAFF4BB8E-R164-01.** Provider interface MUST remain unselected for first G1-V, with advisory proof consuming descriptor facts only and no provider callback, registration, recommendation-driven activation or alternate physical kind. A future provider manifest must separately prove the exact predicate shape, comparator and coverage and receive explicit profile selection.

**TEST-708E1753161BAFF4BB8E-R164-01 (NotRun; verifies REQ-708E1753161BAFF4BB8E-R164-01).** NotRun: Register or make visible a purportedly exact B-tree descriptor and then a hash descriptor; neither is opened by a reference-only G1-V query.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.
