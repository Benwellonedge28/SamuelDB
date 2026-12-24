---
document_id: "SDB-DOC-708E1753161BAFF4BB8E"
title: "Rust contract: crates/samueldb-index-api/src/index_provider.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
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
requirement_ids: ["REQ-708E1753161BAFF4BB8E-813FFB0E44","REQ-708E1753161BAFF4BB8E-6D2BA34116","REQ-708E1753161BAFF4BB8E-R153-01","REQ-708E1753161BAFF4BB8E-R153-02","REQ-708E1753161BAFF4BB8E-R164-01","REQ-708E1753161BAFF4BB8E-R193-01","REQ-708E1753161BAFF4BB8E-R196-01","REQ-708E1753161BAFF4BB8E-R197-01","REQ-708E1753161BAFF4BB8E-R234-01"]
test_ids: ["TEST-708E1753161BAFF4BB8E-A2E94225D0","TEST-708E1753161BAFF4BB8E-48C4A42302","TEST-708E1753161BAFF4BB8E-E7C1DD2897","TEST-708E1753161BAFF4BB8E-R153-01","TEST-708E1753161BAFF4BB8E-R153-02","TEST-708E1753161BAFF4BB8E-R164-01","TEST-708E1753161BAFF4BB8E-R193-01","TEST-708E1753161BAFF4BB8E-R196-01","TEST-708E1753161BAFF4BB8E-R197-01","TEST-708E1753161BAFF4BB8E-R234-01"]
referenced_requirement_ids: ["F18","F46","P099"]
prior_document_sha256: "3109602b5c9778072984bec5aaf72535801466e583e827bd8ddf2417f5705a65"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9295cea462ca2d5a1cf9445ca50f93853907e0ba1b4a50916fdaad4fdc34abb6"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-708E1753161BAFF4BB8E-813FFB0E44","REQ-708E1753161BAFF4BB8E-6D2BA34116"],"dependency":["TEST-708E1753161BAFF4BB8E-E7C1DD2897"],"verification":["TEST-708E1753161BAFF4BB8E-E7C1DD2897"]}}
paired_requirement_tests: [{"requirement":"REQ-708E1753161BAFF4BB8E-R153-01","test":"TEST-708E1753161BAFF4BB8E-R153-01","status":"NotRun"},{"requirement":"REQ-708E1753161BAFF4BB8E-R153-02","test":"TEST-708E1753161BAFF4BB8E-R153-02","status":"NotRun"},{"requirement":"REQ-708E1753161BAFF4BB8E-R164-01","test":"TEST-708E1753161BAFF4BB8E-R164-01","status":"NotRun"},{"requirement":"REQ-708E1753161BAFF4BB8E-R193-01","test":"TEST-708E1753161BAFF4BB8E-R193-01","status":"NotRun"},{"requirement":"REQ-708E1753161BAFF4BB8E-R196-01","test":"TEST-708E1753161BAFF4BB8E-R196-01","status":"NotRun"},{"requirement":"REQ-708E1753161BAFF4BB8E-R197-01","test":"TEST-708E1753161BAFF4BB8E-R197-01","status":"NotRun"},{"requirement":"REQ-708E1753161BAFF4BB8E-R234-01","test":"TEST-708E1753161BAFF4BB8E-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Qualified provider capability manifest, exact build/reader witness and registry selection interface needed."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["IX-BTREE-F1: D4 scoped; runtime NotRun","IX-HASH-F1: D4 scoped; runtime NotRun","IX-INVERTED-F1: D4 scoped; runtime NotRun","IX-SPATIAL-F1: D4 scoped; runtime NotRun","IX-VECTOR-F1: D4 scoped; runtime NotRun"]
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


## Revision 193 — Remaining source-companion contract reconciliation

Capability matching checks exact family, operation, scope, key descriptor, cover class, requested read cut and required resource/lease contract. Provider metadata is evidence to validate, not authorizing policy. Candidate selection may enumerate eligible providers without opening one; only explicit owner admission opens provider and binds a single generation. No implicit family substitution on unsupported predicate.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md).

**REQ-708E1753161BAFF4BB8E-R193-01.** Provider eligibility MUST distinguish supported predicate shape from a compatible generation/cut witness before the first seek.

**TEST-708E1753161BAFF4BB8E-R193-01 (NotRun; verifies REQ-708E1753161BAFF4BB8E-R193-01).** Provider advertises equality on F at cut 100; request range at cut 100 or equality at cut 101 without catch-up evidence. Both ineligible, zero open/seek. Equality at cut 100 still requires current authority before open.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Qualified provider capability manifest, exact build/reader witness and registry selection interface needed..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

AdmitFixtureProvider(bound descriptor, exact fixture inventory, family port, grant)→private borrowed stage. Family port static generic typed operation under selected selector; provider supplied by compiled concrete family, not runtime callback/discovery. Exact supported operations Btree Text equality/range, Hash Text equality, Inverted token, Spatial closed-box intersection, Vector exact squared-L2 nearest K. Verify complete expected row IDs exactly once, typed payload and authorized scope before construction. Family builds only private stage from original fixture; no live ActiveIndex, writer or provider registry.

IX-*-F1 synthetic immutable candidate profiles: actual typed candidate index construction/retrieval on complete admitted in-memory original fixture source; no live provider, persistence, transaction maintenance, catalog activation, public query release or policy implementation. Each family independently selected. Scope=(source identity,tenant,relation,catalog/descriptor epoch,policy scope,original cut,generation), each identity exact owner-supplied fixture witness. Row identity nonzero private 16-byte identity separate from logical key. Expected complete row ID inventory separately supplied before family stage, exact comparison of independently supplied identities against complete observed records; reject duplicates/missing/additions after charged original enumeration, never infer empty from incomplete. Private IndexStage retains exact descriptor/generation and origin source borrow tied to lifetime; no new live lease. Current fixture policy/scope checked at admission and final candidate transfer; no live authority claim. Candidate result = complete private ordered list of row IDs, optionally positions/scores as named family plus exact origin/descriptor/cut witness. Candidate completeness only relative to declared fixture predicate; not public result, public row truth or actual database coverage. No fallback, automatic provider installation or cursor migration.

Use existing RequestGrant, immutable borrowed inputs and measured retained tickets/charged backing. Exact same-domain Types comparators when admitted; Rational math only through a selected permitted Numeric edge. Checked extent/work, fallible measured capacity, no unchecked code or infallible allocating Clone. Validate scope/selector/cut/generation/descriptor and current stop before payload. Invalid semantic evidence only after charged complete observation; unsupported operation distinct from incomplete/corrupt proof; uninspected data gives only actual scoped refusal. Stage all private row IDs/keys/scores/positions separately charged; final whole result after origin proof and current grant; no partial prefix. Dispose each backing before refund, retain unresolved custody on uncertain cleanup. Stable exact comparisons, no fixed logical limit or host float. No live provider/cutover qualification.

Graph: existing x86_64-unknown-linux-gnu edition2021 lib targets, default-off independent family selector ix-btree-f1/ix-hash-f1/ix-inverted-f1/ix-spatial-f1/ix-vector-f1 selects index-api local-fixture selector and existing g1-v default-off dependencies. Index API exact seven roles index,index_descriptor,index_error,index_key,index_provider,index_scan,lib; API→Types,Core,Resource,Error. Family one existing lib.rs; family→API,Types,Resource,Error; additional Encoding for B-tree/Hash and Numeric for Spatial/Vector only. Inherited closure Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. If Encoding selected Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource. Existing G1-V roles Types9, Numeric13, Core11, Registry7, Resource8, Error7; B-tree/Hash add Encoding10,Platform6. API+family+55 dependencies=63, B-tree/Hash add16=79. No other role, source, dependency, proc-macro/dev/build/external edge or target. Private fixtures inside existing lib; no actual manifest or source, no build or runtime evidence.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md) · [type_descriptor.contract.md](../../samueldb-types/src/type_descriptor.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-708E1753161BAFF4BB8E-R196-01.** Provider admission MUST select exact family and preserve closed original fixture inventory before construction.

**TEST-708E1753161BAFF4BB8E-R196-01 (NotRun; verifies REQ-708E1753161BAFF4BB8E-R196-01).** IXP01 Hash equality complete inventory qualifies; Hash range or stream missing expected row refuses; G2 evidence cannot upgrade G1. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-index-api/src/index_provider.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): IX-BTREE-F1; IX-HASH-F1; IX-INVERTED-F1; IX-SPATIAL-F1; IX-VECTOR-F1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-708E1753161BAFF4BB8E-R197-01.** Preserve exact approved role crates/samueldb-index-api/src/index_provider.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-708E1753161BAFF4BB8E-R197-01 (NotRun; verifies REQ-708E1753161BAFF4BB8E-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-index-api/src/index_provider.contract.md membership and scope IX-BTREE-F1; IX-HASH-F1; IX-INVERTED-F1; IX-SPATIAL-F1; IX-VECTOR-F1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 selected immutable fixture source candidate

REQ-708E1753161BAFF4BB8E-R234-01: Compare complete independent expected row identities to immutable supplied original fixture, charging comparisons and rejecting duplicate/zero/missing/additional IDs. Private ordered index retains original ledger.

TEST-708E1753161BAFF4BB8E-R234-01: Independent complete/missing/duplicate/foreign inventory and checked release. Local independently selected build evidence is separate. No live provider, public query result, new external dependency, workspace activation, persistence or cutover claim.
