---
document_id: "SDB-DOC-4B969B843A12EA41FA44"
title: "Rust contract: crates/samueldb-model/src/timeseries/sample.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/timeseries/sample.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/timeseries/sample.contract.md"
implementation_path: "crates/samueldb-model/src/timeseries/sample.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4B969B843A12EA41FA44-813FFB0E44","REQ-4B969B843A12EA41FA44-6D2BA34116","REQ-4B969B843A12EA41FA44-R153-01","REQ-4B969B843A12EA41FA44-R153-02","REQ-4B969B843A12EA41FA44-R193-01","REQ-4B969B843A12EA41FA44-R195-01","REQ-4B969B843A12EA41FA44-R196-01"]
test_ids: ["TEST-4B969B843A12EA41FA44-A2E94225D0","TEST-4B969B843A12EA41FA44-E3C1872F0A","TEST-4B969B843A12EA41FA44-DC6826F8DE","TEST-4B969B843A12EA41FA44-R153-01","TEST-4B969B843A12EA41FA44-R153-02","TEST-4B969B843A12EA41FA44-R193-01","TEST-4B969B843A12EA41FA44-R195-01","TEST-4B969B843A12EA41FA44-R196-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "a1614218198f04ecd1874a41cd65dce7db2479a0a8780e5856fe2950cd98f436"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b646a8c38fb8e0118a123cf27b4ed77182e1c7f0d79ff170456a63ea1235cde6"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-4B969B843A12EA41FA44-813FFB0E44","REQ-4B969B843A12EA41FA44-6D2BA34116"],"dependency":["TEST-4B969B843A12EA41FA44-DC6826F8DE"],"verification":["TEST-4B969B843A12EA41FA44-DC6826F8DE"]}}
paired_requirement_tests: [{"requirement":"REQ-4B969B843A12EA41FA44-R153-01","test":"TEST-4B969B843A12EA41FA44-R153-01","status":"NotRun"},{"requirement":"REQ-4B969B843A12EA41FA44-R153-02","test":"TEST-4B969B843A12EA41FA44-R153-02","status":"NotRun"},{"requirement":"REQ-4B969B843A12EA41FA44-R193-01","test":"TEST-4B969B843A12EA41FA44-R193-01","status":"NotRun"},{"requirement":"REQ-4B969B843A12EA41FA44-R195-01","test":"TEST-4B969B843A12EA41FA44-R195-01","status":"NotRun"},{"requirement":"REQ-4B969B843A12EA41FA44-R196-01","test":"TEST-4B969B843A12EA41FA44-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Sample identity and correction/transaction authority profile"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
approved_design_scopes: ["MODEL-TS1-window-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/timeseries/sample.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/timeseries/sample.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped series descriptor, sample identity and typed observation → validated modeled sample and revision evidence.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Preserve exact sample identity, qualified observed time and authoritative recorded cut; stage changes under the shared transaction authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject type or scope mismatch and divergent reuse of authoritative identity; do not confuse a missing sample with a NULL value.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Same timestamp can carry distinct admitted sample identities, but replay of one committed identity does not add a sample.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Atomic time-series correction across buckets (R075)

TS-MOVE1 is an explicit correction of a stable scoped event ID, with expected prior event revision, original correction operation identity and full replacement observation. Append revision/tombstone lineage in one decision, never reuse ingestion identity with a divergent digest. Stale expected revision fails before effects; exact replay resolves original receipt.

## Scoped graph, spatial incidence and temporal identity (R081)

A sample is authoritative typed scoped series data, not a synthetic testkit generator. Preserve sample identity, exact effective timestamp, recorded cut and declared value state separately. Distinct sample identities at one timestamp stay distinct when permitted by the series descriptor, while repeating a delivery for one committed identity is not a new observation. NULL values and numeric zero retain different reducer behavior.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M08-034](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-034).

Bind one stable sample identity to the typed series/axis, immutable event tick and current version; intentional equal tick among distinct samples is not a duplicate. Fixture two different IDs at tick 0 both contribute and a duplicate identity in a required authoritative scan refuses instead of arbitrary deduplication.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

CheckSampleAtCut takes immutable series and logical sample ID, pinned revision, declared tick axis and typed value. Preserve exact identity distinct from order key; authorize before using timestamp or class. Fixture two samples at tick 7 order by stable sample ID and count twice; replay of a conflicting revision at the same pinned cut is invalid, not a second sample or last-writer selection.

## Paired interface R090 · A08

[Integration rule A08](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a08) · [Counterpart](../../../../crates/samueldb-model/src/timeseries/window.contract.md).

A08 → crates/samueldb-model/src/timeseries/window.contract.md. ProjectWindowSample takes pinned exact event tick/axis, stable sample ID, scoped value and authority evidence. Emit typed contribution only after presence and exact context checks; keep arrival timestamp out of grouping. Fixture two distinct authorized samples at tick 0 contribute separately, while replay of the same required sample identity cannot supply two contributions.

## Implementation acceptance R096-MODEL-20

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

Within one pinned qualified series, sample IDs 02 then 01 supplied at identical exact event tick −2 sort [01,02] and both contribute if authorized. A required scan emitting ID 02 twice under the same scope cannot meet complete unique input coverage; do not mask as a legitimate same-tick sample. Release assembled private rows on duplicate and preserve unchanged source versions.

## End-to-end schedule R099-N05-2

[Implementation schedule N05](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n05) · [Step 1](../../../../crates/samueldb-model/src/timeseries/timestamp.contract.md#end-to-end-schedule-r099-n05-1) · [Step 3](../../../../crates/samueldb-model/src/timeseries/window.contract.md#end-to-end-schedule-r099-n05-3). Documentary acceptance only; not executed.

N05 role 2/3 · At pinned target series/cut, record authorized sample IDs 03 and 04 with the same event tick −6, values exact Integer 3 and Null. Verify both scope and identity, then stage two typed contributions. Duplicate delivery 03 for a required proved-complete input is not a third contribution and cannot replace missing 04; reject inconsistent enumeration and release temporary rows.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

In R099-N05 compute expected authorized contributions independently from stable IDs 03 and 04 at tick −6: one exact Integer 3 and one typed Null. Record exactly two distinct accepted sample identities, and run same tick with duplicate 03 substituted for 04. Matching count alone is insufficient; synthesized Null, doubled numeric contribution or retained unchecked candidate after refusal blocks sample qualification.

## Build prerequisites and handoff R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Consume exact registered series type, stable scoped sample identity/version and qualified event tick plus separate observed/recorded evidence. Validate source, domain and dedupe identity before handing typed contribution or logical correction proposal to window/transaction owner. Same tick is not same sample; missing identity/version or incompatible clock domain prevents valid contribution, not adjustment to arrival order or approximate timestamp.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Distinct authorized sample IDs may share the same tick and each contribute. A conflicting digest for the same required sample identity or duplicate identity standing in for omitted authoritative input blocks completeness, not arbitrary last-value/dedup behavior. Release staged contributions without advancing an observation cut; recover original identity on a replay or restart with a verified exact source when coverage is absent.

## Master clause reconciliation R119 M09-036

[Pinned master clause M09-036](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L406-L406) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-036). Reviewed-partial; design only, runtime NotRun.

Bind each timestamped observation to stable sample identity, admitted event-axis precision and typed value before it can enter ordered source. Equal event tick with different sample IDs contributes two distinct observations; later arrival is not a new event time and replay of same ID with a conflicting value requires explicit owner refusal/correction, not sorting it as a second sample. Preserve original timestamp precision in lineage even when an exact mapping yields common ticks.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-TS1 and separately qualified time correction: immutable same-context sample identity/tick and complete eligible source evidence precede exact bucket contributions. Same tick is not duplicate; conflicting reuse or missing sample proof cannot produce zero, invented correction or exact result. Exit after equal-tick distinct identity, ordered source and scoped correction/refusal controls in [142 sdl ts1 buckets and exact aggregates](../../../../docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates.md) and [237 p037 event time window corrections](../../../../docs/implementation/237-p037-event-time-window-corrections.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Consume validated series descriptor, exact event tick and immutable scoped sample identity/version from owning ports using types/schema/catalog/core/error. Model yields typed contribution or staged correction intent and never invokes a second log, clock runtime or commit manager. Unverified unique identity or exact tick prevents exposing verified contribution; equal ticks are not proof of duplicates or coverage.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-SAMPLE-TIE: two admitted observations ID10 and ID20 share tick 3, carrying exact Integer 6 and Null. Independent order yields [10,20] and both count as rows while only one counts as value. Same ID10 supplied twice in required complete scan cannot replace ID20; retain identity/clock oracle and no qualified duplicate contribution.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-EXT-015 · TimeSeriesSample](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-015)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R116 | Review section |
| Serialization | L109: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R125 | Review section |
| Observability | L65: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-4B969B843A12EA41FA44-813FFB0E44 | 12 | requirement_group |
| REQ-4B969B843A12EA41FA44-6D2BA34116 | 17 | requirement_group |
| TEST-4B969B843A12EA41FA44-A2E94225D0 | 22 | evidence_group |
| TEST-4B969B843A12EA41FA44-E3C1872F0A | 65 | evidence_group |
| TEST-4B969B843A12EA41FA44-DC6826F8DE | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: CheckSampleAtCut takes immutable series and logical sample ID, pinned revision, declared tick axis and typed value. Preserve exact identity distinct from order key; authorize before using timestamp or class. Fixture two samples at tick 7 order by stable sample ID and count twice; replay of a conflicting revision at the same pinned cut is invalid, not a second sample or last-writer selection. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Preserve exact sample identity, qualified observed time and authoritative recorded cut; stage changes under the shared transaction authority.; existing IDs REQ-4B969B843A12EA41FA44-813FFB0E44, REQ-4B969B843A12EA41FA44-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R130; L100: Consume validated series descriptor, exact event tick and immutable scoped sample identity/version from owning ports using types/schema/catalog/core/error. Model yields typed contribution or staged correction intent and never invokes a second log, clock runtime or commit manager. Unverified unique identity or exact tick prevents exposing verified contribution; equal ticks are not proof of duplicates or coverage.; existing IDs TEST-4B969B843A12EA41FA44-DC6826F8DE | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R116; L82: Distinct authorized sample IDs may share the same tick and each contribute. A conflicting digest for the same required sample identity or duplicate identity standing in for omitted authoritative input blocks completeness, not arbitrary last-value/dedup behavior. Release staged contributions without advancing an observation cut; recover original identity on a replay or restart with a verified exact source when coverage is absent. | Review applicability and completeness |
| Acceptance evidence | L102–107, Implementation evidence packet R134; L106: V134-SAMPLE-TIE: two admitted observations ID10 and ID20 share tick 3, carrying exact Integer 6 and Null. Independent order yields [10,20] and both count as rows while only one counts as value. Same ID10 supplied twice in required complete scan cannot replace ID20; retain identity/clock oracle and no qualified duplicate contribution.; existing IDs TEST-4B969B843A12EA41FA44-DC6826F8DE | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-4B969B843A12EA41FA44-813FFB0E44, REQ-4B969B843A12EA41FA44-6D2BA34116 and existing verification identifiers TEST-4B969B843A12EA41FA44-DC6826F8DE are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped sample ID, exact event tick and recorded cut → typed observation. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [142-sdl-ts1-buckets-and-exact-aggregates.md](../../../../docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates.md) · [237-p037-event-time-window-corrections.md](../../../../docs/implementation/237-p037-event-time-window-corrections.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [window.contract.md](window.contract.md).

### Normative behaviour and paired acceptance

**REQ-4B969B843A12EA41FA44-R153-01.** MUST distinguish same-tick distinct samples from replay

**TEST-4B969B843A12EA41FA44-R153-01 (NotRun; verifies REQ-4B969B843A12EA41FA44-R153-01).** At tick 7 samples id1=2,id2=3 each contribute; retry id1 unchanged adds no sample. (NotRun).

**REQ-4B969B843A12EA41FA44-R153-02.** MUST refuse divergent reuse and preserve NULL versus absent

**TEST-4B969B843A12EA41FA44-R153-02 (NotRun; verifies REQ-4B969B843A12EA41FA44-R153-02).** Retry id1 with value 4 conflicts; authorized sample id3=NULL differs from no id3, no manufactured sample correction. (NotRun).

### Applicability and remaining decisions

Later SDL-TS1 and separately admitted correction. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish scoped sample id, exact event tick and recorded cut under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use exact sample identity plus series scope/descriptor, not observed timestamp alone. A new sample at same tick is allowed only if admitted distinct identity; old identity replay resolves original receipt. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md) · [F38.md](../../../../docs/implementation/features/F38.md) · [F39.md](../../../../docs/implementation/features/F39.md).

**REQ-4B969B843A12EA41FA44-R193-01.** Use exact sample identity plus series scope/descriptor, not observed timestamp alone; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-4B969B843A12EA41FA44-R193-01 (NotRun; verifies REQ-4B969B843A12EA41FA44-R193-01).** Two distinct sample IDs at same tick both persist; replay one with changed value conflicts instead of overwriting.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Sample identity and correction/transaction authority profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate supplied immutable sample identity, scope and exact typed tick context; retain inert recorded evidence supplied by caller, never synthesize committed position. The exact selected pure family scope, grant and no-provider constraints remain in the controlling governing document and manifest. No database runtime or source authority follows.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [142-sdl-ts1-buckets-and-exact-aggregates.md](../../../../docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [mod.contract.md](mod.contract.md) · [timestamp.contract.md](timestamp.contract.md) · [window.contract.md](window.contract.md).

**REQ-4B969B843A12EA41FA44-R195-01.** This role MUST preserve the stated positive exact typed helper semantics and owner boundary, returning no partial semantic result or unqualified provider claim.

**TEST-4B969B843A12EA41FA44-R195-01 (NotRun; verifies REQ-4B969B843A12EA41FA44-R195-01).** Two distinct sample IDs at tick 0 retain both identities; exact same ID divergent payload invalid; helper does not append events. Actual verification NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/timeseries/sample.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-TS1-window-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-4B969B843A12EA41FA44-R196-01.** Preserve exact approved role crates/samueldb-model/src/timeseries/sample.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-4B969B843A12EA41FA44-R196-01 (NotRun; verifies REQ-4B969B843A12EA41FA44-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/timeseries/sample.contract.md membership and scope MODEL-TS1-window-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Retain inert supplied sample identity, exact series/value type, axis and recorded evidence; no committed position.

**REQ-R236-SRC-TIMESERIES-SAMPLE-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-TIMESERIES-SAMPLE-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.
