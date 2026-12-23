---
document_id: "SDB-DOC-6B7C443171A7A9436FE4"
title: "Rust contract: crates/samueldb-model/src/timeseries/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/timeseries/mod.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/timeseries/mod.contract.md"
implementation_path: "crates/samueldb-model/src/timeseries/mod.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6B7C443171A7A9436FE4-813FFB0E44","REQ-6B7C443171A7A9436FE4-6D2BA34116","REQ-6B7C443171A7A9436FE4-R153-01","REQ-6B7C443171A7A9436FE4-R153-02","REQ-6B7C443171A7A9436FE4-R193-01","REQ-6B7C443171A7A9436FE4-R195-01","REQ-6B7C443171A7A9436FE4-R196-01"]
test_ids: ["TEST-6B7C443171A7A9436FE4-A2E94225D0","TEST-6B7C443171A7A9436FE4-55116AEEF9","TEST-6B7C443171A7A9436FE4-83E15902D6","TEST-6B7C443171A7A9436FE4-R153-01","TEST-6B7C443171A7A9436FE4-R153-02","TEST-6B7C443171A7A9436FE4-R193-01","TEST-6B7C443171A7A9436FE4-R195-01","TEST-6B7C443171A7A9436FE4-R196-01"]
referenced_requirement_ids: ["F15","F16","F38","F39"]
prior_document_sha256: "9967d871261e7e801f5d1b34fedd908bd303684d5c9b07214c14162bd040b586"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "232076548385cb98fff7fe847e0c4327076b2704411ca901504e4fa2db7910de"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-6B7C443171A7A9436FE4-813FFB0E44","REQ-6B7C443171A7A9436FE4-6D2BA34116"],"dependency":["TEST-6B7C443171A7A9436FE4-83E15902D6"],"verification":["TEST-6B7C443171A7A9436FE4-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-6B7C443171A7A9436FE4-R153-01","test":"TEST-6B7C443171A7A9436FE4-R153-01","status":"NotRun"},{"requirement":"REQ-6B7C443171A7A9436FE4-R153-02","test":"TEST-6B7C443171A7A9436FE4-R153-02","status":"NotRun"},{"requirement":"REQ-6B7C443171A7A9436FE4-R193-01","test":"TEST-6B7C443171A7A9436FE4-R193-01","status":"NotRun"},{"requirement":"REQ-6B7C443171A7A9436FE4-R195-01","test":"TEST-6B7C443171A7A9436FE4-R195-01","status":"NotRun"},{"requirement":"REQ-6B7C443171A7A9436FE4-R196-01","test":"TEST-6B7C443171A7A9436FE4-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Selected TS model graph and owner history provider"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
approved_design_scopes: ["MODEL-TS1-window-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/timeseries/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/timeseries/mod.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for model; bind declared sibling modules (sample, timestamp, window), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

Expose explicit observation metadata and qualified read/range/bucket operations, not an ambient clock or an inferred civil-time converter. Opening the module does not generate samples. A limited point-read provider cannot advertise complete bucket totals without authoritative range cover and the registered exact reducer context.

## Implementation handoff R088

[Build order and qualification evidence](../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AdmitSeriesUse takes a named read, aggregation or correction profile, authorized series descriptor and declared time axis. Attach only the operation class's bounded port after identity/context checks; a read snapshot or late-sample observation does not grant mutation. Fixture SDL-TS1 accepts a qualified exact bucket read but does not offer a cross-bucket correction port without separate writer authority and expected old sample identity.

## Paired interface R093 · N03

[Integration rule N03](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n03) · [Counterpart](../../../../crates/samueldb-model/src/lib.contract.md).

N03 ← crates/samueldb-model/src/lib.contract.md. OpenQualifiedSeriesUse checks the selected port's descriptor and authorized cut before binding axis and requested read/correction class; retain profile/version through execution. Fixture present event ticks cannot make a relational base table a timeseries object, and a series read binding cannot be reused to acquire correction writer or mutate across buckets.

## Implementation acceptance R097-MODEL-16

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under qualified SDL-TS1 fixed ticks with origin 1 and width 3, event tick −3 belongs to nominal [−5,−2); a fully authorized matching read can expose that label. Attempt rewriting the event tick using the same read port or passing a calendar month as width: refuse before correction writer; clear temporary result and leave all samples/frontiers unchanged.

## End-to-end schedule R102-N04-1

[Implementation schedule N04](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n04) · [Step 2](../../../../crates/samueldb-model/src/relational/view.contract.md#end-to-end-schedule-r102-n04-2) · [Step 3](../../../../crates/samueldb-model/src/relational/mod.contract.md#end-to-end-schedule-r102-n04-3). Documentary acceptance only; not executed.

N04 role 1/3 · Supply a qualified exact time-series source when separately enabled and authorized, pinned cut C, interval [0,4), origin 0 and width 4. Two visible exact Integer samples (tick1=2,tick3=5) produce SUM 7 only with authoritative complete coverage and admitted aggregate. Cancel or lose one required shard/sample witness: no complete source contribution or zero substitution and release private bucket buffers.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R102-N04 retain exact fixed-tick profile, authorized source cut C, origin 0, width 4 and independent integral sample oracle 2 at tick 1 and 5 at tick 3 → covered [0,4) SUM 7. Remove mandatory source witness/cancel before publish and verify zero complete summary; no private bucket buffers retained past drain. Qualified time-series read cannot become correction writer authority.

## Build prerequisites and handoff R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Bind a named qualified series read, exact aggregate or explicitly authorized correction scope to immutable series identity and time-axis edition before dispatch. Return scoped logical operation to series/window/transaction owners with original cut retained. Unqualified correction or calendar width cannot inherit fixed-tick read capability; missing effective authorized coverage blocks complete aggregation rather than manufacturing zero.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

An admitted fixed-tick exact read uses series scope and qualified cut; cross-bucket correction requires separately authorized writer and original sample/version evidence. Unsupported profile, invalid time axis or unauthorized correction cannot become a read default or implicit mutation. Dispose pending outputs/intent; retry with eligible read or fresh explicit correction scope rather than borrowing permission from a visible bucket.

## Master clause reconciliation R121 M09-040

[Pinned master clause M09-040](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L410-L410) · [Reconciliation register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m09-040). Reviewed-partial; design only, runtime NotRun.

A qualified exact time-series reducer receives already admitted same-axis samples, explicit interval and required coverage before returning Count/Sum/Min/Max as allowed. Complete empty and observed all-null windows have distinct row/non-null counts and typed Null SUM; incomplete source is neither. A query SUM cannot rebind a read route into an update or borrow a retained summary's cut as proof of newer complete raw inputs.

## Release qualification relevance R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later SDL-TS1 exact fixed-tick series read, not separately qualified correction: authorize exact series/axis/cut and all required regions before dispatch. Missing coverage or unsupported calendar span refuses that result, and read capability never opens writer. Exit after exact typed valid series scope and negative wrong-axis, unavailable coverage, correction-route controls under [141 sdl ts1 time series profile](../../../../docs/implementation/141-sdl-ts1-time-series-profile.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use model's allowed dependencies to bind typed series role and admitted fixed-tick/query or independently scoped correction intent, leaving cursor/work scheduling/decisions with owning caller. No model→query/CDC/transaction or storage fallback. If axis, source coverage or writer qualification is missing, refuse requested route without promoting qualified read to correction.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-SERIES-ROUTE: admitted SDL-TS1 fixed width 5, origin 0 and authorized exact samples at ticks 1 and 4 with values 5 and −2, complete SUM 3 in [0,5). Submit calendar-month width or correction using same read grant and require no bucket/update result. Preserve independent exact sum, coverage and role dispatch proof.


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
| Scalability | L35: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6B7C443171A7A9436FE4-813FFB0E44 | 12 | requirement_group |
| REQ-6B7C443171A7A9436FE4-6D2BA34116 | 17 | requirement_group |
| TEST-6B7C443171A7A9436FE4-A2E94225D0 | 22 | evidence_group |
| TEST-6B7C443171A7A9436FE4-55116AEEF9 | 55 | evidence_group |
| TEST-6B7C443171A7A9436FE4-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: AdmitSeriesUse takes a named read, aggregation or correction profile, authorized series descriptor and declared time axis. Attach only the operation class's bounded port after identity/context checks; a read snapshot or late-sample observation does not grant mutation. Fixture SDL-TS1 accepts a qualified exact bucket read but does not offer a cross-bucket correction port without separate writer authority and expected old sample identity. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for model; bind declared sibling modules (sample, timestamp, window), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-6B7C443171A7A9436FE4-813FFB0E44, REQ-6B7C443171A7A9436FE4-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Use model's allowed dependencies to bind typed series role and admitted fixed-tick/query or independently scoped correction intent, leaving cursor/work scheduling/decisions with owning caller. No model→query/CDC/transaction or storage fallback. If axis, source coverage or writer qualification is missing, refuse requested route without promoting qualified read to correction.; existing IDs TEST-6B7C443171A7A9436FE4-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: An admitted fixed-tick exact read uses series scope and qualified cut; cross-bucket correction requires separately authorized writer and original sample/version evidence. Unsupported profile, invalid time axis or unauthorized correction cannot become a read default or implicit mutation. Dispose pending outputs/intent; retry with eligible read or fresh explicit correction scope rather than borrowing permission from a visible bucket. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: V134-SERIES-ROUTE: admitted SDL-TS1 fixed width 5, origin 0 and authorized exact samples at ticks 1 and 4 with values 5 and −2, complete SUM 3 in [0,5). Submit calendar-month width or correction using same read grant and require no bucket/update result. Preserve independent exact sum, coverage and role dispatch proof.; existing IDs TEST-6B7C443171A7A9436FE4-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-6B7C443171A7A9436FE4-813FFB0E44, REQ-6B7C443171A7A9436FE4-6D2BA34116 and existing verification identifiers TEST-6B7C443171A7A9436FE4-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Series/axis-bound fixed-tick read facade with independent correction route. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [457-r126-complete-release-index-and-dependency-boundaries.md](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md) · [141-sdl-ts1-time-series-profile.md](../../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [461-r130-complete-dependency-and-authority-register.md](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md) · [lib.contract.md](../lib.contract.md) · [view.contract.md](../relational/view.contract.md).

### Normative behaviour and paired acceptance

**REQ-6B7C443171A7A9436FE4-R153-01.** MUST distinguish read qualification from correction intent

**TEST-6B7C443171A7A9436FE4-R153-01 (NotRun; verifies REQ-6B7C443171A7A9436FE4-R153-01).** Admitted series S interval [0,10) returns results; correction attempt without writer qualification has no stage effect. (NotRun).

**REQ-6B7C443171A7A9436FE4-R153-02.** MUST refuse unsupported calendar/time axis without fallback

**TEST-6B7C443171A7A9436FE4-R153-02 (NotRun; verifies REQ-6B7C443171A7A9436FE4-R153-02).** SDL-TS1 fixed-tick profile receives calendar month window or wrong axis A2; no guessed milliseconds or provider switch. (NotRun).

### Applicability and remaining decisions

Later SDL-TS1. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish series/axis-bound fixed-tick read facade with independent correction route under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Expose sample identity, timestamp context and window calculation without acquiring history. Timestamp helper cannot mint recorded position; window helper cannot declare source completeness. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-6B7C443171A7A9436FE4-R193-01.** Expose sample identity, timestamp context and window calculation without acquiring history; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-6B7C443171A7A9436FE4-R193-01 (NotRun; verifies REQ-6B7C443171A7A9436FE4-R193-01).** Import sample/window descriptors with no time-series provider; no coverage or watermark created.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Selected TS model graph and owner history provider.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose immutable sample/tick/window helper selection only; no aggregation publication, watermark, clock provider or history acquisition. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [142-sdl-ts1-buckets-and-exact-aggregates.md](../../../../docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [sample.contract.md](sample.contract.md) · [timestamp.contract.md](timestamp.contract.md) · [window.contract.md](window.contract.md).

**REQ-6B7C443171A7A9436FE4-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim.

**TEST-6B7C443171A7A9436FE4-R195-01 (NotRun; verifies REQ-6B7C443171A7A9436FE4-R195-01).** Positive synthetic tick creates clipped bucket witness through facade, no recorded time or subscription cursor inferred. Actual verification NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/timeseries/mod.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-TS1-window-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6B7C443171A7A9436FE4-R196-01.** Preserve exact approved role crates/samueldb-model/src/timeseries/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-6B7C443171A7A9436FE4-R196-01 (NotRun; verifies REQ-6B7C443171A7A9436FE4-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/timeseries/mod.contract.md membership and scope MODEL-TS1-window-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Expose pure typed time axis, sample and exact floor-window fixture, no clock or storage.

**REQ-R236-SRC-TIMESERIES-MOD-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-TIMESERIES-MOD-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.
