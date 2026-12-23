---
document_id: "SDB-DOC-DF4F749DC6BFBA35352B"
title: "Rust contract: crates/samueldb-adaptive/src/partition_advisor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/partition_advisor.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/partition_advisor.contract.md"
implementation_path: "crates/samueldb-adaptive/src/partition_advisor.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DF4F749DC6BFBA35352B-9E73E878F3","REQ-DF4F749DC6BFBA35352B-53D0C7ED15","REQ-DF4F749DC6BFBA35352B-R154-01","REQ-DF4F749DC6BFBA35352B-R154-02","REQ-DF4F749DC6BFBA35352B-R193-01","REQ-DF4F749DC6BFBA35352B-R195-01","REQ-DF4F749DC6BFBA35352B-R196-01","REQ-DF4F749DC6BFBA35352B-R233-01"]
test_ids: ["TEST-DF4F749DC6BFBA35352B-2B1D6194EB","TEST-DF4F749DC6BFBA35352B-82B97136A0","TEST-DF4F749DC6BFBA35352B-CC7556B990","TEST-DF4F749DC6BFBA35352B-R154-01","TEST-DF4F749DC6BFBA35352B-R154-02","TEST-DF4F749DC6BFBA35352B-R193-01","TEST-DF4F749DC6BFBA35352B-R195-01","TEST-DF4F749DC6BFBA35352B-R196-01","TEST-DF4F749DC6BFBA35352B-R233-01"]
referenced_requirement_ids: ["F52","F74","P075","P099"]
prior_document_sha256: "dff245b26114086d89310fb7684db25a80ad655de9dcbc43ac72f7ed442f4afc"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "12bef0c4f352b20c914a0e10a265b87f545f1302e3660bf0fcbf5848dff027ac"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-DF4F749DC6BFBA35352B-9E73E878F3","REQ-DF4F749DC6BFBA35352B-53D0C7ED15"],"dependency":["TEST-DF4F749DC6BFBA35352B-CC7556B990"],"verification":["TEST-DF4F749DC6BFBA35352B-CC7556B990"]}}
paired_requirement_tests: [{"requirement":"REQ-DF4F749DC6BFBA35352B-R154-01","test":"TEST-DF4F749DC6BFBA35352B-R154-01","status":"NotRun"},{"requirement":"REQ-DF4F749DC6BFBA35352B-R154-02","test":"TEST-DF4F749DC6BFBA35352B-R154-02","status":"NotRun"},{"requirement":"REQ-DF4F749DC6BFBA35352B-R193-01","test":"TEST-DF4F749DC6BFBA35352B-R193-01","status":"NotRun"},{"requirement":"REQ-DF4F749DC6BFBA35352B-R195-01","test":"TEST-DF4F749DC6BFBA35352B-R195-01","status":"NotRun"},{"requirement":"REQ-DF4F749DC6BFBA35352B-R196-01","test":"TEST-DF4F749DC6BFBA35352B-R196-01","status":"NotRun"},{"requirement":"REQ-DF4F749DC6BFBA35352B-R233-01","test":"TEST-DF4F749DC6BFBA35352B-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Need qualified comparator/range descriptor and owner-controlled placement/concurrency contract."}
r195_review: {"disposition":"D4 candidate bounded read-only advisory-local scope; owner approval pending","remaining_gate":"Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["ADVISORY-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-adaptive/src/partition_advisor.rs

**Revision 043 P075:** [Candidate refinement](../../../docs/implementation/242-p075-adaptive-repartitioning.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/partition_advisor.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Redacted metrics/window and active profile → evidence-qualified reversible proposal

This file operates inside the adaptive boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Explain expected model, named thresholds, alternative and rollback; does not itself execute

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InsufficientEvidence or PolicyDenied; preserve prior runtime

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Input trend with uncertain samples cannot rewrite storage/permission policy
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Comparable adaptive trials and bounded decisions (R079)

Compare proposed partition locality only under matched coverage, admission, residency and failover classes. Evaluate boundary-spanning workload explicitly; a workload sample cannot qualify missing source ranges. Mapping change creates a different cohort unless independent comparison proof exists.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M17-015](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-015).

Bind observed skew and proposed contiguous range split to exact routing incarnation, replica/placement policy and cost basis. A lower estimated cost cannot promote a placement-ineligible target or a split with overlap. The recommendation never changes routing fences.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input FrozenRoutingSnapshot, comparable load and proposed boundary; output non-authorizing placement advice with cut/owner dependencies. Verify boundary yields two nonoverlapping full covers under registered comparator and target placement policy, then compute cost; no routing changes on incomplete evidence. Fixture: split [a,z) at m yields [a,m),[m,z); proposed cross-residency destination disqualifies it despite lower estimated load.

## Paired interface R093 · Q09

[Integration rule Q09](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q09) · [Counterpart](../../../crates/samueldb-adaptive/src/policy.contract.md).

Q09 producer for adaptive policy stage control. Carry immutable split, exact original coverage and scoped placement facts with proposal, not route update. Fixture: verified contiguous split around m can be proposed; disallowed replica region or overlap refuses candidate eligibility even if its balance score improves.

## Implementation acceptance R094-QUERY-24

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A24 exact split, stricter placement. With authorized comparator and original span [a,z), proposal [a,m),[m,z) gives scoped advice when selected targets meet existing placement rules. Flip only residency eligibility for second target, require proposal ineligible with same skew evidence and no routing mutation. Keep immutable proposal basis and owner generation; no trial or privilege inferred.

## End-to-end schedule R101-Q07-3

[Implementation schedule Q07](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q07) · [Step 1](../../../crates/samueldb-adaptive/src/anomaly.contract.md#end-to-end-schedule-r101-q07-1) · [Step 2](../../../crates/samueldb-adaptive/src/intelligence.contract.md#end-to-end-schedule-r101-q07-2). Documentary acceptance only; not executed.

Q07 role 3. Candidate split [a,m),[m,z) under qualified exact comparator and approved placement gives scoped suggestion only. Control proposal crosses prohibited residency or routing authority scope; decline actionable status with unchanged owner map. Keep frozen evidence, proposed cut and expected owner generation distinct from any separately authorized activation.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Record source range/comparator, predicted boundary, coverage/no-overlap proof, residency target basis and routing mutation count. Independent exact interval oracle checks [a,m) plus [m,z) covers [a,z) once and qualified destinations satisfy current rules. Faster skew improvement cannot rescue illegal cross-residency target, unproved coverage or actual route mutation; any is a blocker.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Use authorized scoped routing/placement evidence provided through existing owner/advisory seam and measured workload through approved observability inputs. Prepare private contiguous-range/cost analysis, route only version-qualified non-authorizing proposal through governance; placement/routing owner retains changes. Missing authoritative span policy or target qualification stops proposal, not federation, network rediscovery or optimistic split under stale map.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Current exact comparator/map and admissible complete contiguous split can yield scoped advice, never route switch. Overlap, missing retained cover or residency denial makes candidate ineligible; leave writer/routing generation and reservations unchanged, retire advisory scratch. Retry only refreshed qualified owner map/current placements and separate authorized adoption; never reconcile by carving ranges speculatively around denied extent.

## Master clause reconciliation R118 M17-015

[Pinned master clause M17-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L925-L925) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m17-015). Reviewed-partial; design only, runtime NotRun.

Freeze boundary proposal in the exact current route comparator and qualified placement roles before costing skew; support split only if candidate covers reconcile with the same complete original extent and no overlapping owner admission. Moving a boundary proposal to another map generation requires independent review of old/source readers and current residency rules, not carrying forward placement consent inferred from measured distribution.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later partition advice over separately qualified elastic-routing owner; G1-V single coherent local root does not qualify sharding. Require exact old/new bounded cover parity, placement/residency authorization and no routing mutation from suggestion. Recheck generation and approved targets under future actuation. While gated no synthetic routing authority or scope expansion to chase skew estimates.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use approved workload telemetry and scoped placement/coverage evidence delivered through allowed owner-facing governance/storage-api/query boundaries, not a direct shard/router/consensus edge. Emit proposed typed boundary and expected generation, with placement and active owner decisions separate. Wrong coverage, stale map or residency refusal leaves routing immutable, never inventing missing facts by auto-discovery.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Synthetic eligible route [a,z) split suggestion at m; independently verify exact comparator yields [a,m) and [m,z) with each key covered once and qualified placement metadata. Change one proposed target to denied region or insufficient cover, even with same measured skew: no admissible recommendation for adoption. Retain exact expected map generation, role/span/placement witness and unchanged routing state.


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
| Dependencies | L69: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R088 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L31: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R125 | Review section |
| Observability | L63: Implementation sign-off evidence R105 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-DF4F749DC6BFBA35352B-9E73E878F3 | 14 | requirement_group |
| REQ-DF4F749DC6BFBA35352B-53D0C7ED15 | 19 | requirement_group |
| TEST-DF4F749DC6BFBA35352B-2B1D6194EB | 24 | evidence_group |
| TEST-DF4F749DC6BFBA35352B-82B97136A0 | 63 | evidence_group |
| TEST-DF4F749DC6BFBA35352B-CC7556B990 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R088; L44: Input FrozenRoutingSnapshot, comparable load and proposed boundary; output non-authorizing placement advice with cut/owner dependencies. Verify boundary yields two nonoverlapping full covers under registered comparator and target placement policy, then compute cost; no routing changes on incomplete evidence. Fixture: split [a,z) at m yields [a,m),[m,z); proposed cross-residency destination disqualifies it despite lower estimated load. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Explain expected model, named thresholds, alternative and rollback; does not itself execute; existing IDs REQ-DF4F749DC6BFBA35352B-9E73E878F3, REQ-DF4F749DC6BFBA35352B-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R129; L98: Use approved workload telemetry and scoped placement/coverage evidence delivered through allowed owner-facing governance/storage-api/query boundaries, not a direct shard/router/consensus edge. Emit proposed typed boundary and expected generation, with placement and active owner decisions separate. Wrong coverage, stale map or residency refusal leaves routing immutable, never inventing missing facts by auto-discovery.; existing IDs TEST-DF4F749DC6BFBA35352B-CC7556B990 | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R114; L80: Current exact comparator/map and admissible complete contiguous split can yield scoped advice, never route switch. Overlap, missing retained cover or residency denial makes candidate ineligible; leave writer/routing generation and reservations unchanged, retire advisory scratch. Retry only refreshed qualified owner map/current placements and separate authorized adoption; never reconcile by carving ranges speculatively around denied extent. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R135; L104: Synthetic eligible route [a,z) split suggestion at m; independently verify exact comparator yields [a,m) and [m,z) with each key covered once and qualified placement metadata. Change one proposed target to denied region or insufficient cover, even with same measured skew: no admissible recommendation for adoption. Retain exact expected map generation, role/span/placement witness and unchanged routing state.; existing IDs TEST-DF4F749DC6BFBA35352B-CC7556B990 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-DF4F749DC6BFBA35352B-9E73E878F3, REQ-DF4F749DC6BFBA35352B-53D0C7ED15 and existing verification identifiers TEST-DF4F749DC6BFBA35352B-CC7556B990 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Measured workload, exact partition candidate bounds and owner placement context → inert recommendation. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [242-p075-adaptive-repartitioning.md](../../../docs/implementation/242-p075-adaptive-repartitioning.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md).

### Normative behaviour and paired acceptance

**REQ-DF4F749DC6BFBA35352B-R154-01.** MUST require complete old/new logical cover and current placement authority before a qualified proposal

**TEST-DF4F749DC6BFBA35352B-R154-01 (NotRun; verifies REQ-DF4F749DC6BFBA35352B-R154-01).** Old [0,100), proposed [0,40),[41,100) leaves key 40 gap; refuse despite even load. (NotRun).

**REQ-DF4F749DC6BFBA35352B-R154-02.** MUST not activate routes or bypass residency constraints

**TEST-DF4F749DC6BFBA35352B-R154-02 (NotRun; verifies REQ-DF4F749DC6BFBA35352B-R154-02).** Proposed move region R2 denied by residency grant; no router/consensus call, old owner remains qualified or refuses according to existing rules. (NotRun).

### Applicability and remaining decisions

Later elastic-routing owner qualified. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Assess proposals on complete half-open key coverage using the same qualified comparator and placement generation. Sort interval endpoints by that comparator and check first/last bounds and adjacent continuity. A move candidate includes source/target residency and temporary coexistence footprint, with old route and reader pin evidence retained. Advice does not publish routes or choose a consensus epoch.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [242-p075-adaptive-repartitioning.md](../../../docs/implementation/242-p075-adaptive-repartitioning.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md).

**REQ-DF4F749DC6BFBA35352B-R193-01.** Each range split/merge recommendation MUST demonstrate no overlap or gap and residency feasibility in the proposed generation.

**TEST-DF4F749DC6BFBA35352B-R193-01 (NotRun; verifies REQ-DF4F749DC6BFBA35352B-R193-01).** Proposed [0,4),[4,8),[7,10) overlaps at [7,8); reject even with even measured load. Valid [0,4),[4,10) with target residency denied remains ineligible. Router unchanged.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Need qualified comparator/range descriptor and owner-controlled placement/concurrency contract..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

AdvisePartition(scope,oldCoverage,newCoverage,placementWitness,grant)→Advisory. Local synthetic partition key coordinate domain is checked u64 physical fixture ordinal, not actual universal key comparator. Ranges half-open [start,end), require start<end and complete sorted new ranges across exact declared old contiguous extent; ascending start order, first start old.lower, each next.start=prev.end, final end old.upper. Reject overlap/gap or out-of-order extent, exact same comparator edition. Require admitted residency/durability placement proof per proposed owner and separately sufficient staging capacity while old reader pins persist; no new route/epoch publication. Advice retains original generation and explicit old no-change layout.

**ADVISORY-LOCAL1** — first bounded read-only synthetic cohort advisory, proposed default-off selector adaptive-local1. Inputs are complete immutable synthetic evidence fixtures supplied through admitted local caller, not live telemetry, query, storage, governance, registry or authorization provider jobs. Exact scope witness = (fixture source identity, tenant/purpose, metric and unit identities, profile, catalog/policy/topology/meter epochs, window/owner generation); use full identity equality, not display names. Fixture proof is non-authorizing and never substitutes for actual live owner authority. All decision inputs include original current RequestGrant, admitted purpose/current policy snapshot and immutable expected evidence set. Authority/scope/profile/current grant and stop before private inspection, no authority lookup by identifier. Input IDs fixed 16-byte opaque fixture coordinates, generation/window ordinals checked u64 in this synthetic source (exhaustion refuses, no wrap or production identity assignment). Observed count/byte/time metric values u64 only in this local typed meter representation, no imposed business or logical data size cap; source can refuse if actual measurement exceeds representation. Aggregate counts and metric sums checked u128; for this x86_64 target finite input extent is native usize, convert to u64 after proof; product of two u64 fits u128. Signed differences use i128 when both u64; aggregate signed differences only when checked. For exact ratios use (u64 numerator,u64 positive denominator), compare cross products in u128; if terms require larger representation in this cell, return ResourceExhausted or unqualified measurement, never float/truncate. No Numeric edge. Intermediate work/allocations separately charged before use; immutable borrowed inputs, explicit fallible owned copies measured backing with original RetainedTicket and ChargedBuffer; no infallible allocating Clone. Deterministic serial order by predeclared ordinal or exact fixture identity comparison. Retire partial state and settle tickets before refund; final whole advisory result rechecks granted scope/stop, no hidden callback/effect. Private output disposition classes: incomplete evidence (not false), scoped denied/unsupported via existing G1vError semantics, qualified recommendation/measurement/eligibility, never activation. Public registry, persistence, durable episodes, signed receipt, actual trial execution or rollback outside. No external wire format or private data disclosure. Synthetic fixture only.

Exact selected software graph: existing Adaptive lib.rs + all 14 listed existing source roles anomaly, cache_advisor, compression_advisor, controllers, index_advisor, intelligence, observation, partition_advisor, policy, prediction, recommendation, rollback, storage_advisor, workload. Adaptive direct normal edges Resource and Error (both g1-v defaults off); Resource→Error; Error→none. No other allowed ceiling edge selected, dev/build/proc-macro/external none. Existing native x86_64-unknown-linux-gnu edition2021 lib target, private same-module unit fixtures, no new source path or actual manifest. Resource g1-v roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error g1-v roles diagnostic, error, error_category, error_code, error_context, lib, result; 15+8+7=30 exact roles. No live adapter, owner-action dispatch or consumer needed by this local design.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [242-p075-adaptive-repartitioning.md](../../../docs/implementation/242-p075-adaptive-repartitioning.md).

**REQ-DF4F749DC6BFBA35352B-R195-01.** Partition advice MUST prove exact gap-free, nonoverlapping coverage and placement/peak eligibility before favorable proposal.

**TEST-DF4F749DC6BFBA35352B-R195-01 (NotRun; verifies REQ-DF4F749DC6BFBA35352B-R195-01).** AL11 old [0,10), new [0,4),[4,10) qualifies under complete proof; [0,4),[5,10) gap or [0,5),[4,10) overlap refuses. Residency denial veto, no route update. Rust NotRun.

**Design handoff disposition:** D4 candidate bounded read-only advisory-local scope; owner approval pending.

**Remaining gate:** Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-adaptive/src/partition_advisor.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): ADVISORY-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-DF4F749DC6BFBA35352B-R196-01.** Preserve exact approved role crates/samueldb-adaptive/src/partition_advisor.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-DF4F749DC6BFBA35352B-R196-01 (NotRun; verifies REQ-DF4F749DC6BFBA35352B-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-adaptive/src/partition_advisor.contract.md membership and scope ADVISORY-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R233 exact private ADVISORY-LOCAL1 implementation candidate

**REQ-DF4F749DC6BFBA35352B-R233-01.** Complete ordered half-open synthetic ordinal extent coverage, exact comparator and owner evidence, placement constraints and checked total peak while original layout stays private. All applicable operations remain original-scope synthetic evidence only, with admitted resource work/backing and cancellation/refusal, no live provider authority or physical outcome. Earlier design text and profile exclusions are preserved.

**TEST-DF4F749DC6BFBA35352B-R233-01 (NotRun in this documentary register; separate local execution evidence).** AL11 [0,10) complete [0,4),[4,10) eligible; gap, overlap and residency denial veto. Verify selected actual source and default-off graph separately, no production qualification.
