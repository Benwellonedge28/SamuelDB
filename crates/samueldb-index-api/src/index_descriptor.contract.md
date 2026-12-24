---
document_id: "SDB-DOC-1B16071292C1AC51BCA8"
title: "Rust contract: crates/samueldb-index-api/src/index_descriptor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-index-api/src/index_descriptor.rs"
contract_level: 4
design_path: "crates/samueldb-index-api/src/index_descriptor.contract.md"
implementation_path: "crates/samueldb-index-api/src/index_descriptor.rs"
parent_contract: "docs/implementation/crates/index-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1B16071292C1AC51BCA8-813FFB0E44","REQ-1B16071292C1AC51BCA8-6D2BA34116","REQ-1B16071292C1AC51BCA8-R153-01","REQ-1B16071292C1AC51BCA8-R153-02","REQ-1B16071292C1AC51BCA8-R164-01","REQ-1B16071292C1AC51BCA8-R193-01","REQ-1B16071292C1AC51BCA8-R196-01","REQ-1B16071292C1AC51BCA8-R197-01","REQ-1B16071292C1AC51BCA8-R234-01"]
test_ids: ["TEST-1B16071292C1AC51BCA8-A2E94225D0","TEST-1B16071292C1AC51BCA8-FAA3E4B4D5","TEST-1B16071292C1AC51BCA8-D7459C4D65","TEST-1B16071292C1AC51BCA8-R153-01","TEST-1B16071292C1AC51BCA8-R153-02","TEST-1B16071292C1AC51BCA8-R164-01","TEST-1B16071292C1AC51BCA8-R193-01","TEST-1B16071292C1AC51BCA8-R196-01","TEST-1B16071292C1AC51BCA8-R197-01","TEST-1B16071292C1AC51BCA8-R234-01"]
referenced_requirement_ids: ["F18","F46","P099"]
prior_document_sha256: "be24667cf149d698aa1e5576dce479095c99f7f158bcbe4b3827a7aa48375f71"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "08f6394940b86655c2aa572c5a2a0ee8d9b3f155850bafeeec97448b8d377a51"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1B16071292C1AC51BCA8-813FFB0E44","REQ-1B16071292C1AC51BCA8-6D2BA34116"],"dependency":["TEST-1B16071292C1AC51BCA8-D7459C4D65"],"verification":["TEST-1B16071292C1AC51BCA8-D7459C4D65"]}}
paired_requirement_tests: [{"requirement":"REQ-1B16071292C1AC51BCA8-R153-01","test":"TEST-1B16071292C1AC51BCA8-R153-01","status":"NotRun"},{"requirement":"REQ-1B16071292C1AC51BCA8-R153-02","test":"TEST-1B16071292C1AC51BCA8-R153-02","status":"NotRun"},{"requirement":"REQ-1B16071292C1AC51BCA8-R164-01","test":"TEST-1B16071292C1AC51BCA8-R164-01","status":"NotRun"},{"requirement":"REQ-1B16071292C1AC51BCA8-R193-01","test":"TEST-1B16071292C1AC51BCA8-R193-01","status":"NotRun"},{"requirement":"REQ-1B16071292C1AC51BCA8-R196-01","test":"TEST-1B16071292C1AC51BCA8-R196-01","status":"NotRun"},{"requirement":"REQ-1B16071292C1AC51BCA8-R197-01","test":"TEST-1B16071292C1AC51BCA8-R197-01","status":"NotRun"},{"requirement":"REQ-1B16071292C1AC51BCA8-R234-01","test":"TEST-1B16071292C1AC51BCA8-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Exact descriptor and owner atomic activation witness identities/edition registry remain unassigned."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["IX-BTREE-F1: D4 scoped; runtime NotRun","IX-HASH-F1: D4 scoped; runtime NotRun","IX-INVERTED-F1: D4 scoped; runtime NotRun","IX-SPATIAL-F1: D4 scoped; runtime NotRun","IX-VECTOR-F1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-index-api/src/index_descriptor.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-index-api/src/index_descriptor.rs` · **Owner:** [index-api authority](../../../docs/implementation/crates/index-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F18](../../../docs/implementation/features/F18.md), [F46](../../../docs/implementation/features/F46.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Catalog authority, indexed fields, profile and physical generation → typed descriptor and eligibility facts.

This file operates inside the index-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind comparator/equality versions, snapshot coverage, catch-up frontier and activation epoch before advertising query eligibility.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Invalidate mismatched generation or missing catch-up proof without treating a shadow as published.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A collation change rejects a cached plan targeting the formerly active index even when the file still exists.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Commit-aligned online index cutover (R070)

Freeze nonunique secondary index scope, stable fields, typed comparator, key encoding, partial predicate and explicit NULL eligibility before admission. Key identity is distinct from row identity and row version. Preserve equal-key postings for distinct rows; no uniqueness changes.

## Derived index keys, candidate evidence and provider dispatch (R082)

Describe query eligibility separately from diagnostic state. A descriptor is eligible only for a snapshot within its proved coverage interval and an activation generation admitted for that caller; a high catch-up watermark alone cannot attest history before the build base. Test a requested snapshot immediately before the base as ineligible even though the watermark is later.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M16-016](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m16-016), [M39-156](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-156).

Adaptive selection is an independently qualified shadow with a versioned key shape, complete baseline-plus-change frontier and exact reference comparison, not a mutable active-descriptor rewrite. A measured faster candidate with stale semantic version cannot activate as exact. Activation is atomic through existing catalog authority and replacement does not steal old readers' pins.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input RequestedMode, RegisteredDescriptor and CurrentCatalog; output eligible derived access contract or ineligible reason. Check secondary-profile selection independently from typed primary-key support and verify descriptor/mode/generation. Stale metadata cannot mark authoritative rows absent; release acquired derived lease. Fixture: admitted exact primary reference can scan; default D1C request for a secondary-index operation refuses.

## Paired interface R090 · C08

[Integration rule C08](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c08) · [Counterpart](../../../crates/samueldb-index-api/src/index_key.contract.md).

C08 producer for index_key. Expose pinned indexed field/order roles, equality and comparator versions, coverage/activation identity and provider descriptor as one witness; comparator version is not equivalent to frame version. Fixture: an active descriptor supplies key role under same cut; shadow generation cannot grant an exact live probe.

## Implementation acceptance R096-QUERY-06

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C06 shadow-proof is not active lease. Freeze qualified active descriptor G with comparator C and pinned cut 10; returning matching G evidence may enable candidate consideration. Shadow G+1 has exact matched values and current metrics but lacks qualified activation at 10; verify ineligible rather than upgrading it because names match. Record comparator/generation/activation evidence and unchanged active state.

## End-to-end schedule R098-Q08-1

[Implementation schedule Q08](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q08) · [Step 2](../../../crates/samueldb-index-api/src/index_scan.contract.md#end-to-end-schedule-r098-q08-2) · [Step 3](../../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#end-to-end-schedule-r098-q08-3). Documentary acceptance only; not executed.

Q08/1 optional cutover evidence. Qualified index shadow g2 built from baseline before cut W plus all required scoped deltas through W, with exact comparator and complete verification. Activation is existing catalog owner's independently authorized event, never a shadow descriptor flag. Control omit a required delete delta: cannot activate exact cover even if returned sample rows match; g1 stays authority.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Measure shadow build baseline, exact ordered delta/coverage frontier, verification/reference parity status and independent owner activation decision with live reader pin. Independent reference applies claimed baseline and every delta through W including deletion, then compares exact key occurrence set. Omitted required delete, stale descriptor, unsupported comparator or publishing qualified current lease before verified authorized switch blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Represent immutable declared indexed fields, comparator role, generation and coverage/activation proof with scoped API values. Catalog owner supplies publication authorities and provider supplies physical evidence without owning activation. Descriptor construction/advice stays private and must not create live read eligibility absent validated witnesses; stale or shadow generation cannot substitute for old authorized cut by consulting catalog directly.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Active qualified generation with exact comparator/coverage can provide admission facts; verified shadow bytes before authorized activation, mismatched comparator, or missing delete-delta evidence cannot. Retire private descriptor eligibility handles without retiring actual preexisting reader leases. Retry through catalog-owned independently authorized cutover with required proofs or eligible same-cut reference; no enabling index pointer from faster shadow evidence.

## Master clause reconciliation R117 M16-016

[Pinned master clause M16-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L892-L892) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m16-016). Reviewed-partial; design only, runtime NotRun.

Do not reuse a stable shadow build descriptor as live eligibility simply by replacing its generation number. Qualify exact field/comparator context, activated authority and complete coverage under one atomic owner switch witness, and preserve old pinned-reader evidence separately. New-admission retirement of g1 closes availability for new readers but neither erases old pins nor qualifies g2 to serve g1's earlier cut.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later optional activated exact-index descriptor/cutover. Require separately verified complete baseline and caught-up deltas, comparator and scoped owner atomic switch evidence; performance/identical sample rows don't qualify. G1-V remains typed primary-key reference without secondary indices; while gated shadow descriptors stay private and cannot suppress authoritative rows or lease another cut.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Define candidate family/coverage witness from caller-provided authorized catalog generation and typed comparator identity through allowed descriptor/capability interfaces. Concrete providers stage evidence and catalog owner activates; index API neither imports catalog mutation nor publishes readiness from names. A shadow whose activation cut is missing or wrong rejects admission, preserving original readers and exact owner-generation checks.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

In the qualified exact cutover fixture g2 declares matching comparator and source baseline, then independently verify every committed delta/delete through W before owner considers activation. Reference replay computes exact covered occurrence bag; omitting required delete despite same sampled hits invalidates g2 evidence. Retain independent catalog activation trace, proof coverage and live g1 reader lease status; no owner switch from descriptor metadata alone.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-010

**Canonical decimal set role.**

- **Input and exact expected result:** For separately qualified Decimal-key comparison descriptor, values coefficient 10 exponent −1 and coefficient 100 exponent −2 are both canonical Decimal 1. Integer 1 stays different typed domain without qualified conversion. A comparator version change cannot inherit old coverage just because examples normalize equal
- **Scope, failure and reviewer evidence:** First primary-key role only admits named key types, so Decimal example is no default G1-V key or automatic index support. Require actual descriptor comparator/activation and cover parity; reject stale/generation or incompatible domain.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-index-api/src/index_descriptor.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L113: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R114 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R123 | Review section |
| Observability | L31: Derived index keys, candidate evidence and provider dispatch (R082) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-index-api/src/index_descriptor.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1B16071292C1AC51BCA8-813FFB0E44 | 12 | requirement_group |
| REQ-1B16071292C1AC51BCA8-6D2BA34116 | 17 | requirement_group |
| TEST-1B16071292C1AC51BCA8-A2E94225D0 | 22 | evidence_group |
| TEST-1B16071292C1AC51BCA8-FAA3E4B4D5 | 65 | evidence_group |
| TEST-1B16071292C1AC51BCA8-D7459C4D65 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/index-api.md](../../../docs/implementation/crates/index-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R085; L46: Input RequestedMode, RegisteredDescriptor and CurrentCatalog; output eligible derived access contract or ineligible reason. Check secondary-profile selection independently from typed primary-key support and verify descriptor/mode/generation. Stale metadata cannot mark authoritative rows absent; release acquired derived lease. Fixture: admitted exact primary reference can scan; default D1C request for a secondary-index operation refuses. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Bind comparator/equality versions, snapshot coverage, catch-up frontier and activation epoch before advertising query eligibility.; existing IDs REQ-1B16071292C1AC51BCA8-813FFB0E44, REQ-1B16071292C1AC51BCA8-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R127; L100: Define candidate family/coverage witness from caller-provided authorized catalog generation and typed comparator identity through allowed descriptor/capability interfaces. Concrete providers stage evidence and catalog owner activates; index API neither imports catalog mutation nor publishes readiness from names. A shadow whose activation cut is missing or wrong rejects admission, preserving original readers and exact owner-generation checks.; existing IDs TEST-1B16071292C1AC51BCA8-D7459C4D65 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R114; L82: Active qualified generation with exact comparator/coverage can provide admission facts; verified shadow bytes before authorized activation, mismatched comparator, or missing delete-delta evidence cannot. Retire private descriptor eligibility handles without retiring actual preexisting reader leases. Retry through catalog-owned independently authorized cutover with required proofs or eligible same-cut reference; no enabling index pointer from faster shadow evidence. | Review applicability and completeness |
| Acceptance evidence | L102–107, Implementation evidence packet R133; L106: In the qualified exact cutover fixture g2 declares matching comparator and source baseline, then independently verify every committed delta/delete through W before owner considers activation. Reference replay computes exact covered occurrence bag; omitting required delete despite same sampled hits invalidates g2 evidence. Retain independent catalog activation trace, proof coverage and live g1 reader lease status; no owner switch from descriptor metadata alone.; existing IDs TEST-1B16071292C1AC51BCA8-D7459C4D65 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1B16071292C1AC51BCA8-813FFB0E44, REQ-1B16071292C1AC51BCA8-6D2BA34116 and existing verification identifiers TEST-1B16071292C1AC51BCA8-D7459C4D65 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Catalog-supplied fields, comparator and physical generation to eligibility witness.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [index-api.md](../../../docs/implementation/crates/index-api.md) · [index_provider.contract.md](index_provider.contract.md) · [index_scan.contract.md](index_scan.contract.md).

### Normative behaviour and paired acceptance

**REQ-1B16071292C1AC51BCA8-R153-01.** Descriptor activation MUST bind exact field/comparator and coverage with atomic owner switch witness.

**TEST-1B16071292C1AC51BCA8-R153-01 (NotRun; verifies REQ-1B16071292C1AC51BCA8-R153-01).** NotRun — Stage G8 for field F under comparator C2 and attempt activation with C1 witness; G8 remains ineligible.

**REQ-1B16071292C1AC51BCA8-R153-02.** Closing new admission MUST retain admitted reader generation proof until authorized pin release.

**TEST-1B16071292C1AC51BCA8-R153-02 (NotRun; verifies REQ-1B16071292C1AC51BCA8-R153-02).** NotRun — Pin G3 then retire it for new users and install G4; old cursor remains G3 and cannot silently migrate.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Design-only first G1-V adjunct. The reference implementation is the only selected query path; no physical provider, online activation, dependency, format, write, runtime claim or D4 promotion is implied.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [index.contract.md](index.contract.md) · [index_key.contract.md](index_key.contract.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md).

**REQ-1B16071292C1AC51BCA8-R164-01.** Advisory descriptor MUST bind the exact qualified database/tenant scope, one relation and stable indexed field/key expression, pinned schema/catalog generation and snapshot cut, current policy context, exact typed predicate and optional partial/NULL inclusion rule, canonical comparator/key profile and coverage interval. Refuse missing/drifted binding and do not rely on generation or watermark alone.

**TEST-1B16071292C1AC51BCA8-R164-01 (NotRun; verifies REQ-1B16071292C1AC51BCA8-R164-01).** NotRun: Offer same snapshot and generation but swap field ID or change comparator or policy context; classify each ineligible without touching rows or provider.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 193 — Remaining source-companion contract reconciliation

Treat a descriptor identity as immutable field order, comparator/encoding/equality edition, scope and predicate semantics plus generation and coverage frontier. Preserve old admitted descriptor with each reader; staged replacement is a distinct object. New admission rechecks publication witness and requested cut; latest generation alone does not prove coverage.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md).

**REQ-1B16071292C1AC51BCA8-R193-01.** Descriptor eligibility MUST refuse prefix or predicate membership if only a newer incompatible descriptor has a matching name.

**TEST-1B16071292C1AC51BCA8-R193-01 (NotRun; verifies REQ-1B16071292C1AC51BCA8-R193-01).** G3 indexes fields [F1,F2] under C1; G4 indexes [F2,F1] under C1, both named ix. A pinned G3 range on F1 cannot be admitted on G4 by name. Retain the old reader pin for G3.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Exact descriptor and owner atomic activation witness identities/edition registry remain unassigned..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

BindDescriptor(expected witness, family selector, typed field/metric/analyzer domain, grant)→private BoundDescriptor. Require exact original scope/cut/generation and edition identity; Text raw UTF8 for Btree/Hash/Inverted (nonnull); Spatial ordered Rational x/y closed bounds under named synthetic CRS and axis edition; Vector ordered Rational coordinates and exact squared Euclidean space descriptor. No cross-family comparison or same-name identity. Full exact field comparison, no constraint uniqueness or partial predicate in local fixture selectors. Stage only after descriptor checked.

IX-*-F1 synthetic immutable candidate profiles: actual typed candidate index construction/retrieval on complete admitted in-memory original fixture source; no live provider, persistence, transaction maintenance, catalog activation, public query release or policy implementation. Each family independently selected. Scope=(source identity,tenant,relation,catalog/descriptor epoch,policy scope,original cut,generation), each identity exact owner-supplied fixture witness. Row identity nonzero private 16-byte identity separate from logical key. Expected complete row ID inventory separately supplied before family stage, exact comparison of independently supplied identities against complete observed records; reject duplicates/missing/additions after charged original enumeration, never infer empty from incomplete. Private IndexStage retains exact descriptor/generation and origin source borrow tied to lifetime; no new live lease. Current fixture policy/scope checked at admission and final candidate transfer; no live authority claim. Candidate result = complete private ordered list of row IDs, optionally positions/scores as named family plus exact origin/descriptor/cut witness. Candidate completeness only relative to declared fixture predicate; not public result, public row truth or actual database coverage. No fallback, automatic provider installation or cursor migration.

Use existing RequestGrant, immutable borrowed inputs and measured retained tickets/charged backing. Exact same-domain Types comparators when admitted; Rational math only through a selected permitted Numeric edge. Checked extent/work, fallible measured capacity, no unchecked code or infallible allocating Clone. Validate scope/selector/cut/generation/descriptor and current stop before payload. Invalid semantic evidence only after charged complete observation; unsupported operation distinct from incomplete/corrupt proof; uninspected data gives only actual scoped refusal. Stage all private row IDs/keys/scores/positions separately charged; final whole result after origin proof and current grant; no partial prefix. Dispose each backing before refund, retain unresolved custody on uncertain cleanup. Stable exact comparisons, no fixed logical limit or host float. No live provider/cutover qualification.

Graph: existing x86_64-unknown-linux-gnu edition2021 lib targets, default-off independent family selector ix-btree-f1/ix-hash-f1/ix-inverted-f1/ix-spatial-f1/ix-vector-f1 selects index-api local-fixture selector and existing g1-v default-off dependencies. Index API exact seven roles index,index_descriptor,index_error,index_key,index_provider,index_scan,lib; API→Types,Core,Resource,Error. Family one existing lib.rs; family→API,Types,Resource,Error; additional Encoding for B-tree/Hash and Numeric for Spatial/Vector only. Inherited closure Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. If Encoding selected Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource. Existing G1-V roles Types9, Numeric13, Core11, Registry7, Resource8, Error7; B-tree/Hash add Encoding10,Platform6. API+family+55 dependencies=63, B-tree/Hash add16=79. No other role, source, dependency, proc-macro/dev/build/external edge or target. Private fixtures inside existing lib; no actual manifest or source, no build or runtime evidence.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md) · [type_descriptor.contract.md](../../samueldb-types/src/type_descriptor.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-1B16071292C1AC51BCA8-R196-01.** Descriptor admission MUST bind exact original fixture identity and family-specific comparator/domain before provider use.

**TEST-1B16071292C1AC51BCA8-R196-01 (NotRun; verifies REQ-1B16071292C1AC51BCA8-R196-01).** IXD01 same name generation G1 vs G2 refuses before lookup; dimension2 L2 cannot bind Spatial despite both Rational pairs. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-index-api/src/index_descriptor.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): IX-BTREE-F1; IX-HASH-F1; IX-INVERTED-F1; IX-SPATIAL-F1; IX-VECTOR-F1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1B16071292C1AC51BCA8-R197-01.** Preserve exact approved role crates/samueldb-index-api/src/index_descriptor.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1B16071292C1AC51BCA8-R197-01 (NotRun; verifies REQ-1B16071292C1AC51BCA8-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-index-api/src/index_descriptor.contract.md membership and scope IX-BTREE-F1; IX-HASH-F1; IX-INVERTED-F1; IX-SPATIAL-F1; IX-VECTOR-F1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 selected immutable fixture source candidate

REQ-1B16071292C1AC51BCA8-R234-01: Bind exact supplied source/tenant/relation/policy/epoch/cut/generation and family descriptor. Identity coordinates remain opaque; vector dimension must be positive.

TEST-1B16071292C1AC51BCA8-R234-01: Foreign generation/analyzer/CRS/model refuse before predicate inspection. Local independently selected build evidence is separate. No live provider, public query result, new external dependency, workspace activation, persistence or cutover claim.
