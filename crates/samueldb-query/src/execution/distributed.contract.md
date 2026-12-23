---
document_id: "SDB-DOC-3EEA8A2A7BF92BFB9B34"
title: "Rust contract: crates/samueldb-query/src/execution/distributed.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 198
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/distributed.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/distributed.contract.md"
implementation_path: "crates/samueldb-query/src/execution/distributed.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3EEA8A2A7BF92BFB9B34-813FFB0E44","REQ-3EEA8A2A7BF92BFB9B34-6D2BA34116","REQ-3EEA8A2A7BF92BFB9B34-R153-01","REQ-3EEA8A2A7BF92BFB9B34-R153-02","REQ-3EEA8A2A7BF92BFB9B34-R193-01","REQ-3EEA8A2A7BF92BFB9B34-R197-01","REQ-3EEA8A2A7BF92BFB9B34-R198-01"]
test_ids: ["TEST-3EEA8A2A7BF92BFB9B34-A2E94225D0","TEST-3EEA8A2A7BF92BFB9B34-FEAEA5B23F","TEST-3EEA8A2A7BF92BFB9B34-765BC025D7","TEST-3EEA8A2A7BF92BFB9B34-R153-01","TEST-3EEA8A2A7BF92BFB9B34-R153-02","TEST-3EEA8A2A7BF92BFB9B34-R193-01","TEST-3EEA8A2A7BF92BFB9B34-R197-01","TEST-3EEA8A2A7BF92BFB9B34-R198-01"]
referenced_requirement_ids: ["F77"]
prior_document_sha256: "c24b6f2cecbce09f4cfd8793f175ce2a47e4cfaad84cf5b301154c2680557ae5"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b9cb2b44eb1e4501273d40c0625858b9c98e6a1eaec10194188aefb40d8d0600"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-3EEA8A2A7BF92BFB9B34-813FFB0E44","REQ-3EEA8A2A7BF92BFB9B34-6D2BA34116"],"dependency":["TEST-3EEA8A2A7BF92BFB9B34-765BC025D7"],"verification":["TEST-3EEA8A2A7BF92BFB9B34-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-3EEA8A2A7BF92BFB9B34-R153-01","test":"TEST-3EEA8A2A7BF92BFB9B34-R153-01","status":"NotRun"},{"requirement":"REQ-3EEA8A2A7BF92BFB9B34-R153-02","test":"TEST-3EEA8A2A7BF92BFB9B34-R153-02","status":"NotRun"},{"requirement":"REQ-3EEA8A2A7BF92BFB9B34-R193-01","test":"TEST-3EEA8A2A7BF92BFB9B34-R193-01","status":"NotRun"},{"requirement":"REQ-3EEA8A2A7BF92BFB9B34-R197-01","test":"TEST-3EEA8A2A7BF92BFB9B34-R197-01","status":"NotRun"},{"requirement":"REQ-3EEA8A2A7BF92BFB9B34-R198-01","test":"TEST-3EEA8A2A7BF92BFB9B34-R198-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Qualified distributed fragment/cut protocol and merge proof"}
r197_review: {"disposition":"Positive exact narrowly scoped private design candidate, not live authority or build evidence","remaining_gate":"Owner approval of exact QUERY-DIST1-fragment-merge-fixture private positive typed fixture role; Actual participant cut authority, transport/fanout, verified real fragment coverage and synchronized policy/result publication remain separately held; DIST-CUT0 fixture cannot certify them. Actual source/build/runtime NotRun."}
approved_design_scopes: ["QUERY-DIST1-fragment-merge-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/execution/distributed.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/execution/distributed.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** [49-audit-work-packages](../../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F77](../../../../docs/implementation/features/F77.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bound distributed physical fragment plan, authorized snapshot and exact range coverage → privately merged result or typed refusal.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Tie each accepted fragment to its expected source, attempt and cut; require complete qualifying coverage before normal bounded result publication. This module does not install shard ownership or activate topologies.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Refuse missing or inconsistent fragment evidence, and preserve nondisclosure and the existing scoped failure behavior.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Missing final coverage from one required source cannot be presented as an empty successful fragment.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact observations and bounded native execution (R082)

Freeze required fragment coverage from a qualified map/cut and bind fragment ID, span, owner generation, plan/projection and comparator context before dispatch. Compare duplicate contributions by exact expected fragment evidence; count an identical replay once and refuse contradictory replay, obsolete overlap or absent required completion. Fixture: top two at A=[(1,8),(2,9)] and B=[(2,2),(3,1)] is [8,2] regardless of arrival; duplicate A never compensates for B missing. Per-shard snapshots or explicit partial reports are distinct admitted result classes, not global exactness.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input QualifiedFragmentMap, source cuts, expected coverage and result descriptor; output one private scoped merge with the admitted consistency label. Validate identities before fanout, match typed span/evidence and owner generation on return, then merge deterministically and fence publication. On failure stop remaining work and close transport resources. Fixture: independent verified A+B form a specified per-source-cut result; stale A bundle or missing B never yields global exactness.

## Paired interface R092 · Q10

[Integration rule Q10](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q10) · [Counterpart](../../../../crates/samueldb-query/src/federation.contract.md).

Q10 consumer of independently qualified source-observation evidence when used by a federated plan, not an assertion that every source implements shard consensus. Match each required source, cut, projection, comparator and role proof, then assign only admitted consistency label. Fixture: verified per-source pair can yield documented per-source result; unknown/expired second participant cannot become complete global exactness.

## Implementation acceptance R097-QUERY-09

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D09 full role map and owner generation. Under independently admitted fragment profile, A and B return complete scoped cover with distinct exact map slots and expected owner generation; merge deterministic compound evidence and retain declared cut class. Control use identical rows but substitute B evidence from obsolete owner generation: refuse normal output even if provisional concatenation matches. Stop sibling work and verify only owned leases drained.

## End-to-end schedule R098-Q05-2

[Implementation schedule Q05](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q05) · [Step 1](../../../../crates/samueldb-query/src/federation.contract.md#end-to-end-schedule-r098-q05-1) · [Step 3](../../../../crates/samueldb-query/src/physical_plan.contract.md#end-to-end-schedule-r098-q05-3). Documentary acceptance only; not executed.

Q05/2 source-role collection. Consume A and B proofs only for their corresponding composed source roles; preserve cut difference and admitted per-source consistency label on one private result [x]. Duplicate A proof cannot cover B even where field schema matches. At missing B stop pending tasks and retire transport/resources; no complete aggregate or union claim.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Measure actual required source roles, per-source independent authorized cuts, proof/generation checks, resulting scoped output label and outstanding transport/worker lease counters. Independently reconstruct each qualified source occurrence and verify B proof separately even for an empty page set. Substitution of duplicate A for missing B, claiming global exactness, or reporting cleanup before an owned resource returns blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Receive qualified immutable fragment topology and scoped source/cut roles via injected execution authority; query need not embed a cluster or connector backend. Admit and freeze fragment scope before dispatch, verify each required complete contribution before private merge, then deliver to authorized result owner. Wrong generation or missing source coverage stops complete result and releases actual owned leases; no cross-source replacement, global exact-cut fabrication or unapproved egress.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Complete matching A/B proofs yield private result labeled with admitted per-source consistency, not global exact. Duplicate A, stale B owner or missing B cover refuses composed normal completion; signal owned fragments and retain pending transport/lease charges until returned. Retry only with independently qualified same required roles/cuts and permissions; no wider egress, shard/source substitution or silent changed snapshot.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/42-elastic-sharding-and-distributed-query.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Freeze expected source-span roles against one qualified routing/map basis before fanout, with per-source cut and owner generation recorded independently. A replacement fragment with overlapping boundaries needs explicit qualified same-cut substitution and cannot fill two roles with one copied completion. The merger preserves its declared per-source or shared-cut label; coverage failure cannot be resolved by erasing a participant from the manifest.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later independently qualified distributed/federated result accounting, never G1-V. Require runtime fragment generation/roles, exact coverage, failure/drain and appropriate consistency-label proof; multiply observed sources does not imply a single cut. While gated no fanout, provider discovery or remote retry, and typed local result release cannot certify cross-node ordering or global exactness.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Allowed query interfaces consume bound read/authorization, typed resource and result evidence; orchestration supplies already qualified fragment ports without query directly depending on cluster/replication/service implementation. Query owns private result merge, not routing membership, replication or fencing authority. Missing role/cut or failed source stops normal completion without obtaining alternate peer access by internal edge.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Under independently qualified fragments, A returns x at a and B returns verified empty at b. Independent expected-role map yields per-source scoped [x] only with both proofs, never global exactness. Deliver stale B owner or duplicate A as control, proving no mandatory completion or broader request. Retain actual source-role/cut traces and owner drain counters after refusal rather than mere correct visible bytes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L47: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3EEA8A2A7BF92BFB9B34-813FFB0E44 | 12 | requirement_group |
| REQ-3EEA8A2A7BF92BFB9B34-6D2BA34116 | 17 | requirement_group |
| TEST-3EEA8A2A7BF92BFB9B34-A2E94225D0 | 22 | evidence_group |
| TEST-3EEA8A2A7BF92BFB9B34-FEAEA5B23F | 55 | evidence_group |
| TEST-3EEA8A2A7BF92BFB9B34-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: Input QualifiedFragmentMap, source cuts, expected coverage and result descriptor; output one private scoped merge with the admitted consistency label. Validate identities before fanout, match typed span/evidence and owner generation on return, then merge deterministically and fence publication. On failure stop remaining work and close transport resources. Fixture: independent verified A+B form a specified per-source-cut result; stale A bundle or missing B never yields global exactness. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Tie each accepted fragment to its expected source, attempt and cut; require complete qualifying coverage before normal bounded result publication. This module does not install shard ownership or activate topologies.; existing IDs REQ-3EEA8A2A7BF92BFB9B34-813FFB0E44, REQ-3EEA8A2A7BF92BFB9B34-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R126; L90: Allowed query interfaces consume bound read/authorization, typed resource and result evidence; orchestration supplies already qualified fragment ports without query directly depending on cluster/replication/service implementation. Query owns private result merge, not routing membership, replication or fencing authority. Missing role/cut or failed source stops normal completion without obtaining alternate peer access by internal edge.; existing IDs TEST-3EEA8A2A7BF92BFB9B34-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R113; L72: Complete matching A/B proofs yield private result labeled with admitted per-source consistency, not global exact. Duplicate A, stale B owner or missing B cover refuses composed normal completion; signal owned fragments and retain pending transport/lease charges until returned. Retry only with independently qualified same required roles/cuts and permissions; no wider egress, shard/source substitution or silent changed snapshot. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: Under independently qualified fragments, A returns x at a and B returns verified empty at b. Independent expected-role map yields per-source scoped [x] only with both proofs, never global exactness. Deliver stale B owner or duplicate A as control, proving no mandatory completion or broader request. Retain actual source-role/cut traces and owner drain counters after refusal rather than mere correct visible bytes.; existing IDs TEST-3EEA8A2A7BF92BFB9B34-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-3EEA8A2A7BF92BFB9B34-813FFB0E44, REQ-3EEA8A2A7BF92BFB9B34-6D2BA34116 and existing verification identifiers TEST-3EEA8A2A7BF92BFB9B34-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bound fragment plan and exact authorized snapshot/range evidence → private merged result.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [pipeline.contract.md](pipeline.contract.md) · [physical_plan.contract.md](../physical_plan.contract.md).

### Normative behaviour and paired acceptance

**REQ-3EEA8A2A7BF92BFB9B34-R153-01.** MUST match fragment source, attempt and cut against expected range before accepting it

**TEST-3EEA8A2A7BF92BFB9B34-R153-01 (NotRun; verifies REQ-3EEA8A2A7BF92BFB9B34-R153-01).** NotRun: Deliver a duplicate range from previous attempt with same records; refuse its evidence instead of increasing multiplicity.

**REQ-3EEA8A2A7BF92BFB9B34-R153-02.** MUST withhold complete bounded result until all qualifying ranges are verified

**TEST-3EEA8A2A7BF92BFB9B34-R153-02 (NotRun; verifies REQ-3EEA8A2A7BF92BFB9B34-R153-02).** NotRun: Provide two of three required range completions; assert no ordinary completed result and no hidden-range details exposed.

### Applicability and remaining decisions

Optional distributed profile only; no shard ownership, topology activation or cross-source write authority.

**Open before D4:** Fragment completeness/provenance integration remains unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Track expected source fragment identities/ranges for one attempt and cut; reject gaps, overlaps or duplicate evidence unless exact protocol retry resolution. Merge only complete authoritative coverage under current policy. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [49-audit-work-packages.md](../../../../docs/implementation/49-audit-work-packages.md) · [F77.md](../../../../docs/implementation/features/F77.md) · [RUST-CONTRACT-INDEX.md](../../../../docs/implementation/RUST-CONTRACT-INDEX.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-3EEA8A2A7BF92BFB9B34-R193-01.** Track expected source fragment identities/ranges for one attempt and cut; reject gaps, overlaps or duplicate evidence unless exact protocol retry resolution; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-3EEA8A2A7BF92BFB9B34-R193-01 (NotRun; verifies REQ-3EEA8A2A7BF92BFB9B34-R193-01).** Receive both fragments from source A and none from B; result stays incomplete even when total row count matches expected estimate.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Qualified distributed fragment/cut protocol and merge proof.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

QUERY-DIST1-fragment-merge-fixture: Validate exact frozen synthetic shard role map and independently expected unique keys/span/comparator/descriptor, accept each complete immutable fragment once by strict typed context and equality and append sorted disjoint spans into one charged result. Distinct completeness from row count and absence; no live dispatch or global commitment.

This narrow positive role is a real deterministic private typed operation on an admitted complete synthetic fixture; not mocked EnginePort, actual network, history archive, live source, provider proof, policy grant, clock, receipt or publicly authorized database result. Fixture authority freezes expected identity/type/use context independently of arrived material. Hold original input immutable until complete semantic result or refusal; use original admitted Resource-owned grant, RetainedTicket and ChargedBuffer for exact logical backing, checked host conversions only after extent admission, measured fallible allocation, prepay output/copy/scratch and exact comparison/numeric limb work. No implicit fallback, partial success, provider activation, I/O or secret disclosure. Candidate/result remains fixture-owned and local. Actual implementation, selected build graph and runtime NotRun; live authority independently held.

Controlling exact interface and algorithm is the governing profile above; existing broader runtime gates unchanged.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [42-elastic-sharding-and-distributed-query.md](../../../../docs/implementation/42-elastic-sharding-and-distributed-query.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [query.contract.md](../../../samueldb-distributed/src/query.contract.md) · [358-r053-model-depth-contract.md](../../../../docs/implementation/358-r053-model-depth-contract.md) · [382-r057-cross-shard-transaction-contract.md](../../../../docs/implementation/382-r057-cross-shard-transaction-contract.md).

**REQ-3EEA8A2A7BF92BFB9B34-R197-01.** This execution/distributed MUST produce the exact complete private typed operation result only after independent expected context/input coverage and ownership check.

**TEST-3EEA8A2A7BF92BFB9B34-R197-01 (NotRun; verifies REQ-3EEA8A2A7BF92BFB9B34-R197-01).** Input A [0,10) keys1,8 and B [10,20) key11 in B,A order produces 1,8,11; exact A replay not double counted, missing B yields incomplete, stale B fails. Valid expected empty B must provide complete/drained marker. No source/backend call. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive exact narrowly scoped private design candidate, not live authority or build evidence.

**Remaining gate:** Owner approval of exact QUERY-DIST1-fragment-merge-fixture private positive typed fixture role; Actual participant cut authority, transport/fanout, verified real fragment coverage and synchronized policy/result publication remain separately held; DIST-CUT0 fixture cannot certify them. Actual source/build/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion crates/samueldb-query/src/execution/distributed.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): QUERY-DIST1-fragment-merge-fixture. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-3EEA8A2A7BF92BFB9B34-R198-01.** Preserve exact approved role crates/samueldb-query/src/execution/distributed.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-3EEA8A2A7BF92BFB9B34-R198-01 (NotRun; verifies REQ-3EEA8A2A7BF92BFB9B34-R198-01).** RV198-APPROVAL: compare exact crates/samueldb-query/src/execution/distributed.contract.md membership and scope QUERY-DIST1-fragment-merge-fixture with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev236 — exact selected fixture source

**REQ-3EEA8A2A7BF92BFB9B34-R236-01.** Full exact independently expected fragment role/keys and disjoint touching spans, same original attempt/cut/descriptor, exact typed duplicate replay and all-role complete/drained gate; private copied ordered projection. Existing actual provider, authorization and release scopes held independently.

**TEST-3EEA8A2A7BF92BFB9B34-R236-01 (NotRun in design; verifies REQ-3EEA8A2A7BF92BFB9B34-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.
