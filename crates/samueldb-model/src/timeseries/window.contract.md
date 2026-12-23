---
document_id: "SDB-DOC-C5606216419EA084A420"
title: "Rust contract: crates/samueldb-model/src/timeseries/window.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/timeseries/window.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/timeseries/window.contract.md"
implementation_path: "crates/samueldb-model/src/timeseries/window.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C5606216419EA084A420-C6867AC191","REQ-C5606216419EA084A420-7DB322AFFE","REQ-C5606216419EA084A420-R153-01","REQ-C5606216419EA084A420-R153-02","REQ-C5606216419EA084A420-R165-01","REQ-C5606216419EA084A420-R193-01","REQ-C5606216419EA084A420-R195-01","REQ-C5606216419EA084A420-R196-01"]
test_ids: ["TEST-C5606216419EA084A420-1190F25CA0","TEST-C5606216419EA084A420-9F652EF53E","TEST-C5606216419EA084A420-C62C5C0C20","TEST-C5606216419EA084A420-R153-01","TEST-C5606216419EA084A420-R153-02","TEST-C5606216419EA084A420-R165-01","TEST-C5606216419EA084A420-R193-01","TEST-C5606216419EA084A420-R195-01","TEST-C5606216419EA084A420-R196-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P037","P099"]
prior_document_sha256: "20964051429f975f10949f69d9103ce96f407b3756ecbf1fc314e51ffe38836d"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4881e0ce3ac5175b61c71351f0e738f9093a4fc5179ce0e4c55d1acedb1a25b5"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C5606216419EA084A420-C6867AC191","REQ-C5606216419EA084A420-7DB322AFFE"],"dependency":["TEST-C5606216419EA084A420-C62C5C0C20"],"verification":["TEST-C5606216419EA084A420-C62C5C0C20"]}}
paired_requirement_tests: [{"requirement":"REQ-C5606216419EA084A420-R153-01","test":"TEST-C5606216419EA084A420-R153-01","status":"NotRun"},{"requirement":"REQ-C5606216419EA084A420-R153-02","test":"TEST-C5606216419EA084A420-R153-02","status":"NotRun"},{"requirement":"REQ-C5606216419EA084A420-R165-01","test":"TEST-C5606216419EA084A420-R165-01","status":"NotRun"},{"requirement":"REQ-C5606216419EA084A420-R193-01","test":"TEST-C5606216419EA084A420-R193-01","status":"NotRun"},{"requirement":"REQ-C5606216419EA084A420-R195-01","test":"TEST-C5606216419EA084A420-R195-01","status":"NotRun"},{"requirement":"REQ-C5606216419EA084A420-R196-01","test":"TEST-C5606216419EA084A420-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Qualified time-axis and completeness evidence"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
approved_design_scopes: ["MODEL-TS1-window-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/timeseries/window.rs

**Revision 043 P037:** [Candidate refinement](../../../../docs/implementation/237-p037-event-time-window-corrections.md). Existing authority remains controlling.

**SDL-TS1 seam:** SDL-TS1 uses stable declared ticks, checked floor division and half-open endpoints. Descriptor does not choose a civil timezone or an event-time stream watermark. [Qualification](../../../../docs/implementation/144-sdl-ts1-fixtures-and-paths.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/timeseries/window.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Recorded snapshot, valid-time bounds and qualified timestamp context → window membership and exact typed observation references.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use declared half-open intervals and preserve effective time, recorded position and versioned time-zone semantics independently.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject incompatible time precision or a retention gap without inventing history or extrapolating a latest position.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Events at 10 and 20 produce only the first in [10,20), and historical replay differs only when the recorded correction is visible.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Atomic time-series correction across buckets (R075)

Derive distinct affected buckets from old and new ticks. Validate correction policy and retained eligible coverage for every affected bucket at one staged cut. Withdraw old contribution, add new using exact authorized recomputation, and publish all affected revisions and frontier together. A same-bucket correction recomputes once; missing old coverage refuses entire qualified correction.

## Scoped graph, spatial incidence and temporal identity (R081)

Compute membership with exact start≤t<end and one pinned time basis; use consecutive windows without double counting their common boundary. With [−2,0) and [0,2), tick 0 belongs only to the second. Known empty, not observed and unavailable coverage remain different states independently of effective and recorded time.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M08-014](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-014), [M08-034](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-034).

Check elapsed widths using the declared exact time unit; reject calendar spans offered to fixed-tick windows. Use half-open bounds and pin a coverage proof independently of actual samples, so verified empty windows differ from unobserved intervals. Fixture width 5 assigns tick -1 to [-5,0), tick 0 to [0,5), and an unknown coverage bucket cannot report zero.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AdmitExactWindow takes authoritative coverage witness, fixed-width axis/origin and [lo,hi). Bind dimension and positive width, check order, then derive floor bucket index despite negative ticks and clip before scans. Fixture origin 0, width 5 and window [-1,1) intersects [-5,0) and [0,5); interval end 1 is excluded and a missing proof does not publish a zero-valued bucket.

## Paired interface R090 · A08

[Integration rule A08](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a08) · [Counterpart](../../../../crates/samueldb-model/src/timeseries/sample.contract.md).

A08 ← crates/samueldb-model/src/timeseries/sample.contract.md. SealWindowReduction takes scoped sample contributions and authoritative region completeness at a pinned cut, verifies unique identities, typed comparator and exact interval bounds before returning full reduction. Fixture two distinct IDs at tick 0 both contribute, but duplicated identity replacing another required record refuses despite equal row count; gap is not zero count.

## Implementation acceptance R095-MODEL-23

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under fixed-tick exact SDL-TS1 origin 2, width 4, interval [−3,5), intersecting buckets are [−6,−2),[−2,2),[2,6) clipped to [−3,−2),[−2,2),[2,5). Tick 5 is excluded; with admitted INCLUDE EMPTY, proven empty bucket may emit zero counts and typed Null sum. Unknown input region never produces empty-bucket success and pending output is discarded.

## End-to-end schedule R099-N05-3

[Implementation schedule N05](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n05) · [Step 1](../../../../crates/samueldb-model/src/timeseries/timestamp.contract.md#end-to-end-schedule-r099-n05-1) · [Step 2](../../../../crates/samueldb-model/src/timeseries/sample.contract.md#end-to-end-schedule-r099-n05-2). Documentary acceptance only; not executed.

N05 role 3/3 · For fixed origin 1, width 4, label tick −6 with bucket [−7,−3). When authorized and completely covered, COUNT_ROWS=2, COUNT_VALUES=1 and SUM=3. Remove required coverage or cancel after sample 03: no complete zero, one-row prefix or arithmetic output; any prior ready immutable window stays intact.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R099-N05 retain exact membership/cut evidence and observed [−7,−3) result for tick −6 at origin 1,width 4. Independently floor (−6−1)/4=−2 and reduce complete samples 3 and Null to COUNT_ROWS 2, COUNT_VALUES 1, SUM 3. Remove necessary coverage after first sample: any partial/empty-complete summary or advancing frontier blocks qualification, and old ready immutable result remains unchanged.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require exact authorized event-time axis, immutable source/coverage cut and validated typed samples through the series/owner boundary. Establish positive width, clipped half-open request coverage and comparator/reduction eligibility before producing private buckets; hand exact results to owning release/materialization authority only after complete evidence. Unknown coverage is not emptiness; unsupported rounding, missing source or unbounded expansion must not produce summarized zero.

## Failure decisions R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

A proven complete authorized empty bucket can return zero counts and typed Null SUM; purged or unknown required source interval cannot supply completeness and the separately qualified raw history path may return HistoryUnavailable. Refusal discards private aggregates without replacing retained exact summaries at older cut. A retry must reestablish coverage or use separately admitted summary semantics; no empty-bucket promotion of missing history.

## Master clause reconciliation R117 M09-041

[Pinned master clause M09-041](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L411-L411) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m09-041). Reviewed-partial; design only, runtime NotRun.

For qualified downsampling, keep separate cut-bound raw coverage and exact summary evidence. With retained sum 6 at cut 20 after a required raw interval purge, summary 6 remains readable only as cut-20 qualified summary while the equivalent raw query refuses HistoryUnavailable. A late +2 cannot claim exact revised sum 8 at cut 21 without independently qualified delta or complete rehydrated inputs; no empty bucket substitution for purged raw history.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-TS1 exact fixed-tick candidate: authorized complete source interval, floor bucketing and exact typed reductions are independent of first typed Timestamp/Integer-like operands. Unknown coverage refuses complete output rather than producing empty/zero bucket; no correction authority from read. Exit with signed-origin, half-open boundary, empty versus all-null and coverage/budget controls in [ sdl ts1 buckets and exact aggregates](../../../../docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates.md).

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model binds exact axis, value types and scoped series descriptor using existing allowed edges; owner's typed arithmetic/coverage evidence supports exact logical aggregation. It does not import CDC, resource engine, query executor or numeric as new direct dependencies, and must not publish source watermark by local clock. Missing input-cut/coverage or complete arithmetic proof withholds complete bucket, leaving qualified old authority intact.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-TS1-NEGATIVE: fixed origin −1,width 3, event tick −5 belongs to [−7,−4); tick −4 belongs to [−4,−1). Within requested [−6,0), first bucket clips to [−6,−4). Independently compute mathematical floor and distinguish verified empty (zero counts, typed Null sum) from missing coverage. Inject failure after first contribution and withhold complete response rather than publishing partial bucket/zero.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-TIM-011 · TimeBucketWindow](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-011)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L99: Dependency and authority boundary R127 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R109 | Review section |
| Data model | L5: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L79: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L81: Failure decisions R112 | Review section |
| Serialization | L113: literal candidate | Review context |
| Compatibility | L93: Release qualification relevance R123 | Review section |
| Observability | L69: Implementation sign-off evidence R104 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L39: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C5606216419EA084A420-C6867AC191 | 16 | requirement_group |
| REQ-C5606216419EA084A420-7DB322AFFE | 21 | requirement_group |
| TEST-C5606216419EA084A420-1190F25CA0 | 26 | evidence_group |
| TEST-C5606216419EA084A420-9F652EF53E | 69 | evidence_group |
| TEST-C5606216419EA084A420-C62C5C0C20 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L46–51, Implementation handoff R086; L50: AdmitExactWindow takes authoritative coverage witness, fixed-width axis/origin and [lo,hi). Bind dimension and positive width, check order, then derive floor bucket index despite negative ticks and clip before scans. Fixture origin 0, width 5 and window [-1,1) intersects [-5,0) and [0,5); interval end 1 is excluded and a missing proof does not publish a zero-valued bucket. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Use declared half-open intervals and preserve effective time, recorded position and versioned time-zone semantics independently.; existing IDs REQ-C5606216419EA084A420-C6867AC191, REQ-C5606216419EA084A420-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L100–105, Dependency and authority boundary R127; L104: Model binds exact axis, value types and scoped series descriptor using existing allowed edges; owner's typed arithmetic/coverage evidence supports exact logical aggregation. It does not import CDC, resource engine, query executor or numeric as new direct dependencies, and must not publish source watermark by local clock. Missing input-cut/coverage or complete arithmetic proof withholds complete bucket, leaving qualified old authority intact.; existing IDs TEST-C5606216419EA084A420-C62C5C0C20 | Review applicability and completeness |
| Failure/recovery | L82–87, Failure decisions R112; L86: A proven complete authorized empty bucket can return zero counts and typed Null SUM; purged or unknown required source interval cannot supply completeness and the separately qualified raw history path may return HistoryUnavailable. Refusal discards private aggregates without replacing retained exact summaries at older cut. A retry must reestablish coverage or use separately admitted summary semantics; no empty-bucket promotion of missing history. | Review applicability and completeness |
| Acceptance evidence | L106–111, Implementation evidence packet R132; L110: V132-TS1-NEGATIVE: fixed origin −1,width 3, event tick −5 belongs to [−7,−4); tick −4 belongs to [−4,−1). Within requested [−6,0), first bucket clips to [−6,−4). Independently compute mathematical floor and distinguish verified empty (zero counts, typed Null sum) from missing coverage. Inject failure after first contribution and withhold complete response rather than publishing partial bucket/zero.; existing IDs TEST-C5606216419EA084A420-C62C5C0C20 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C5606216419EA084A420-C6867AC191, REQ-C5606216419EA084A420-7DB322AFFE and existing verification identifiers TEST-C5606216419EA084A420-C62C5C0C20 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized cut, exact fixed-tick bounds and coverage → logical members/reduction. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [142-sdl-ts1-buckets-and-exact-aggregates.md](../../../../docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates.md) · [237-p037-event-time-window-corrections.md](../../../../docs/implementation/237-p037-event-time-window-corrections.md) · [144-sdl-ts1-fixtures-and-paths.md](../../../../docs/implementation/144-sdl-ts1-fixtures-and-paths.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [sample.contract.md](sample.contract.md).

### Normative behaviour and paired acceptance

**REQ-C5606216419EA084A420-R153-01.** MUST apply declared half-open windows with exact signed coordinates

**TEST-C5606216419EA084A420-R153-01 (NotRun; verifies REQ-C5606216419EA084A420-R153-01).** Window [-10,0) includes -10,-1 excludes 0; negative bucket arithmetic must not truncate toward zero. (NotRun).

**REQ-C5606216419EA084A420-R153-02.** MUST distinguish complete empty interval from unavailable coverage and all-null input

**TEST-C5606216419EA084A420-R153-02 (NotRun; verifies REQ-C5606216419EA084A420-R153-02).** Window [10,20) complete no samples differs from two admitted NULL samples; gap [15,17) prevents complete aggregate even when observed count zero. (NotRun).

### Applicability and remaining decisions

Later SDL-TS1. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish authorized cut, exact fixed-tick bounds and coverage under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [141-sdl-ts1-time-series-profile.md](../../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [237-p037-event-time-window-corrections.md](../../../../docs/implementation/237-p037-event-time-window-corrections.md) · [394-r058-ingestion-time-contract.md](../../../../docs/implementation/394-r058-ingestion-time-contract.md).

**REQ-C5606216419EA084A420-R165-01.** Window MUST distinguish exact membership at named recorded cutoff from future completeness; a late arrival or correction only changes subsequent recorded snapshots, and an unavailable required range cannot be reported as no samples.

**TEST-C5606216419EA084A420-R165-01 (NotRun; verifies REQ-C5606216419EA084A420-R165-01).** NotRun: Window [10,20) sees samples 10,19,20 at cut A: 20 excluded; late sample 15 recorded at B appears only at B, unavailable A refuses.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Compute membership by half-open declared tick range; effective membership and recorded visibility both must hold. Do not bridge missing retention coverage by emitting empty windows. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [237-p037-event-time-window-corrections.md](../../../../docs/implementation/237-p037-event-time-window-corrections.md) · [144-sdl-ts1-fixtures-and-paths.md](../../../../docs/implementation/144-sdl-ts1-fixtures-and-paths.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md).

**REQ-C5606216419EA084A420-R193-01.** Compute membership by half-open declared tick range; effective membership and recorded visibility both must hold; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-C5606216419EA084A420-R193-01 (NotRun; verifies REQ-C5606216419EA084A420-R193-01).** Event at start included, exact end excluded, corrected event visible only at current recorded cut; unknown coverage cannot prove empty.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Qualified time-axis and completeness evidence.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compute exact floor((t−o)/w) under positive width and explicit origin; clip half-open bucket to finite range and refuse context mismatch. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [142-sdl-ts1-buckets-and-exact-aggregates.md](../../../../docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [mod.contract.md](mod.contract.md) · [sample.contract.md](sample.contract.md) · [timestamp.contract.md](timestamp.contract.md).

**REQ-C5606216419EA084A420-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim.

**TEST-C5606216419EA084A420-R195-01 (NotRun; verifies REQ-C5606216419EA084A420-R195-01).** Range [-3,8), origin 0 width 5: -1→[-3,0), 0→[0,5), 7→[5,8), 8 outside; width zero refuses. Actual verification NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/timeseries/window.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-TS1-window-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C5606216419EA084A420-R196-01.** Preserve exact approved role crates/samueldb-model/src/timeseries/window.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C5606216419EA084A420-R196-01 (NotRun; verifies REQ-C5606216419EA084A420-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/timeseries/window.contract.md membership and scope MODEL-TS1-window-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Exact floor((t-origin)/width) via owner div-rem and negative remainder correction; positive width; clip half-open bucket to supplied finite bounds. Checked result ownership; no rounding or time conversion.

**REQ-R236-SRC-TIMESERIES-WINDOW-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-TIMESERIES-WINDOW-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.
