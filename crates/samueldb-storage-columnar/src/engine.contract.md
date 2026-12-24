---
document_id: "SDB-DOC-4D215FCEB7886FED03A5"
title: "Rust contract: crates/samueldb-storage-columnar/src/engine.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-columnar/src/engine.rs"
contract_level: 4
design_path: "crates/samueldb-storage-columnar/src/engine.contract.md"
implementation_path: "crates/samueldb-storage-columnar/src/engine.rs"
parent_contract: "docs/implementation/crates/storage-columnar.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4D215FCEB7886FED03A5-813FFB0E44","REQ-4D215FCEB7886FED03A5-6D2BA34116","REQ-4D215FCEB7886FED03A5-R153-01","REQ-4D215FCEB7886FED03A5-R153-02","REQ-4D215FCEB7886FED03A5-R193-01","REQ-4D215FCEB7886FED03A5-R195-01","REQ-4D215FCEB7886FED03A5-R196-01"]
test_ids: ["TEST-4D215FCEB7886FED03A5-A2E94225D0","TEST-4D215FCEB7886FED03A5-937C5C40E8","TEST-4D215FCEB7886FED03A5-5A1D7819C5","TEST-4D215FCEB7886FED03A5-R153-01","TEST-4D215FCEB7886FED03A5-R153-02","TEST-4D215FCEB7886FED03A5-R193-01","TEST-4D215FCEB7886FED03A5-R195-01","TEST-4D215FCEB7886FED03A5-R196-01"]
referenced_requirement_ids: ["F47"]
prior_document_sha256: "83bf87b00d30ea231dc09456f11b656a4aa6f83b12421bddc1e21eb43ad1622c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f1003e91b41e6f18a5bd5ca63ba911966d7dd13aaa3331ee20d51b2f9b83b1a7"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-4D215FCEB7886FED03A5-813FFB0E44","REQ-4D215FCEB7886FED03A5-6D2BA34116"],"dependency":["TEST-4D215FCEB7886FED03A5-5A1D7819C5"],"verification":["TEST-4D215FCEB7886FED03A5-5A1D7819C5"]}}
paired_requirement_tests: [{"requirement":"REQ-4D215FCEB7886FED03A5-R153-01","test":"TEST-4D215FCEB7886FED03A5-R153-01","status":"NotRun"},{"requirement":"REQ-4D215FCEB7886FED03A5-R153-02","test":"TEST-4D215FCEB7886FED03A5-R153-02","status":"NotRun"},{"requirement":"REQ-4D215FCEB7886FED03A5-R193-01","test":"TEST-4D215FCEB7886FED03A5-R193-01","status":"NotRun"},{"requirement":"REQ-4D215FCEB7886FED03A5-R195-01","test":"TEST-4D215FCEB7886FED03A5-R195-01","status":"NotRun"},{"requirement":"REQ-4D215FCEB7886FED03A5-R196-01","test":"TEST-4D215FCEB7886FED03A5-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate columnar projection profile needs exact registry/layout/codec and row/field identity/visibility provider contract; no logical write authority."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["COL-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-columnar/src/engine.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-columnar/src/engine.rs` · **Owner:** [storage-columnar authority](../../../docs/implementation/crates/storage-columnar.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F47](../../../docs/implementation/features/F47.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved configuration, provider registry and authority evidence → composed ready façade/entry point

This file operates inside the storage-columnar boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate safe capabilities, recover, bind lifecycle and route typed calls to owning authorities

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported or not ready until recovery qualifies; no business decisions in launcher

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Interrupted readiness never accepts writes early
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact-cut materialized view selection (R075)

Staging a higher view frontier does not modify earlier eligible manifests. Expose staged candidate only through authoritative matched predecessor activation. Incomplete stripes or unknown refresh decision cannot change ExactAt results or retire predecessor dependencies.

## Exact physical projection and retirement (R080)

Require same-cut projection and authorization coverage. If a required segment fails after delivery begins, completion fails; never splice a newer projection. Any permitted fallback begins before effect and runs against the exact same cut.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

An exact-cut scan receives an approved projection root and field requirements; validate all coverage and same-cut applicability before exposing the scan, then bind child results to that root for their lifetime. On late member failure close with failure and drain owned pins; do not splice a fallback after exposing output. Fixture missing final required stripe does not yield complete rows despite verified earlier chunks.

## Paired interface R091 · H06

[Integration rule H06](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h06) · [Counterpart](../../../crates/samueldb-storage-columnar/src/segment.contract.md).

H06 consumer of storage-columnar/src/segment: qualify requested cut, projection fields and exact Segment proof before opening, then keep authority scope through complete consumption. Pre-output fallback can only be requested from planner at the same logical cut; post-output failure terminates as failure, not successful EOF or mixed-source graft. Fixture a shuffled stripe with equal count is refused before execution despite readable data.

## Implementation acceptance R096-STORAGE-19

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate CUT-FALLBACK-BEFORE-OUTPUT: inject loss of definitive projection coverage once before first batch and once after validated prefix has been externally delivered. Before output, a same-cut planner fallback may be requested when qualified; after prefix, terminal failure is explicit and no mixed alternate source completes that stream. Retain coherent root pins until failed scanner drains, then release independent work credits.

## End-to-end schedule R099-S06-3

[Implementation schedule S06](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s06) · [Step 1](../../../crates/samueldb-storage-columnar/src/encoding.contract.md#end-to-end-schedule-r099-s06-1) · [Step 2](../../../crates/samueldb-storage-columnar/src/segment.contract.md#end-to-end-schedule-r099-s06-2). Documentary acceptance only; not executed.

S06 query observation, phase 3: planner selects qualified same-cut projection for known requested fields. Inject late required-segment loss after first eligible batch, and early loss before output separately. Late must fail terminally, never splice into later cut or claim EOF; early may request qualified equivalent fallback only if planner can hold same cut. Control computes independent row-wise oracle exactly, then returns projection pins after consumers finish.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: named exact-cut optional projection target traces delivered batches, precise pinned projection and terminal status. Independent fault loses final required segment after first visible batch, contrasted with refusal before any output. Success or spliced same-count newer root in first case is no-go; before output only planner-owned same-cut fallback may be eligible. Cleanup preserves checked prior emitted evidence and drains child borrowers.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: require exact cut and field scope from allowed composing request, plus segment/column verification and bounded storage-api pins, before opening optional projection scan. Send exact eligible projected batches only within that cut; fallback proposal, if independently qualified, goes to planner before output rather than importing planner owner or switching source locally. Late missing coverage ends as failure, not mixed-cut completion.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: complete same-cut projection proof permits qualified scan; refusal before first visible output can propose planner-owned equivalent fallback at exact cut. Loss after any visible prefix is explicit terminal failure, never newer-stripe graft or EOF. Drain current projection borrowers before releasing lease; no duplicate re-execution disguised as remainder without authorized exact scope and existing resume guarantees.

## Master clause reconciliation R119 M12-022

[Pinned master clause M12-022](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L639-L639) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m12-022). Reviewed-partial; design only, runtime NotRun.

For the optional hybrid row/column candidate, certify each planned fragment against one authoritative snapshot and exact requested field/row coordinates before permitting combined execution. Planner may select a qualified same-cut row source to cover a known pre-output gap, but storage cannot graft a live row read onto a previously emitted stripe. Independently verify disjoint/complete result ownership and reject fragmented plans that re-emit the same logical row by physical overlap.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: optional exact-cut ColumnBatch scan first qualifies current authorization and verified projection coverage for every required field at one named cut. If proof fails before output, only planner-approved same-cut fallback can qualify; mid-stream failure closes explicitly rather than mixing roots or EOF. Drain pins and requalify full projection and admitted semantics before a new plan.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Dependency boundary: approved storage-api, types, encoding, resource and error contracts supply exact-cut projected data evidence. A qualified planner may consume verified projection or same-cut refusal; this provider must not import query/catalog authority to choose a fresh snapshot, mutate schema or bypass missing field coverage. No cross-cut fallback once visible output begins; failed coverage remains explicit.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet PROJECTION-FAILURE-BEFORE-AFTER-BATCH, NotRun: request same-cut exact column scan and withdraw last required segment either pre-output or after one proven delivered prefix. Independent row/cut oracle permits only owner-approved same-cut fallback before output; after prefix reports terminal failure rather than successful EOF or mixed equivalent counts. Review assigned roots and borrow drain separately from observed output; control verifies full same-cut typed result.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L69: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R115 | Review section |
| Serialization | L55: literal candidate | Review context |
| Compatibility | L83: Release qualification relevance R125 | Review section |
| Observability | L59: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-4D215FCEB7886FED03A5-813FFB0E44 | 12 | requirement_group |
| REQ-4D215FCEB7886FED03A5-6D2BA34116 | 17 | requirement_group |
| TEST-4D215FCEB7886FED03A5-A2E94225D0 | 22 | evidence_group |
| TEST-4D215FCEB7886FED03A5-937C5C40E8 | 59 | evidence_group |
| TEST-4D215FCEB7886FED03A5-5A1D7819C5 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R087; L40: An exact-cut scan receives an approved projection root and field requirements; validate all coverage and same-cut applicability before exposing the scan, then bind child results to that root for their lifetime. On late member failure close with failure and drain owned pins; do not splice a fallback after exposing output. Fixture missing final required stripe does not yield complete rows despite verified earlier chunks. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate safe capabilities, recover, bind lifecycle and route typed calls to owning authorities; existing IDs REQ-4D215FCEB7886FED03A5-813FFB0E44, REQ-4D215FCEB7886FED03A5-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R126; L94: Dependency boundary: approved storage-api, types, encoding, resource and error contracts supply exact-cut projected data evidence. A qualified planner may consume verified projection or same-cut refusal; this provider must not import query/catalog authority to choose a fresh snapshot, mutate schema or bypass missing field coverage. No cross-cut fallback once visible output begins; failed coverage remains explicit.; existing IDs TEST-4D215FCEB7886FED03A5-5A1D7819C5 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R115; L76: Failure decision: complete same-cut projection proof permits qualified scan; refusal before first visible output can propose planner-owned equivalent fallback at exact cut. Loss after any visible prefix is explicit terminal failure, never newer-stripe graft or EOF. Drain current projection borrowers before releasing lease; no duplicate re-execution disguised as remainder without authorized exact scope and existing resume guarantees. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R134; L100: Worksheet PROJECTION-FAILURE-BEFORE-AFTER-BATCH, NotRun: request same-cut exact column scan and withdraw last required segment either pre-output or after one proven delivered prefix. Independent row/cut oracle permits only owner-approved same-cut fallback before output; after prefix reports terminal failure rather than successful EOF or mixed equivalent counts. Review assigned roots and borrow drain separately from observed output; control verifies full same-cut typed result.; existing IDs TEST-4D215FCEB7886FED03A5-5A1D7819C5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-4D215FCEB7886FED03A5-813FFB0E44, REQ-4D215FCEB7886FED03A5-6D2BA34116 and existing verification identifiers TEST-4D215FCEB7886FED03A5-5A1D7819C5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized coherent projection proof and configured provider evidence to admitted scan.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [segment.contract.md](segment.contract.md) · [chunk.contract.md](chunk.contract.md).

### Normative behaviour and paired acceptance

**REQ-4D215FCEB7886FED03A5-R153-01.** Engine MUST require coherent same-cut complete projection prior to scan.

**TEST-4D215FCEB7886FED03A5-R153-01 (NotRun; verifies REQ-4D215FCEB7886FED03A5-R153-01).** NotRun — At cut 300, projection only covers through 299; no projection claim and planner may choose authorized same-cut fallback.

**REQ-4D215FCEB7886FED03A5-R153-02.** After visible prefix engine MUST report terminal failure rather than graft newer stripe or announce EOF.

**TEST-4D215FCEB7886FED03A5-R153-02 (NotRun; verifies REQ-4D215FCEB7886FED03A5-R153-02).** NotRun — Deliver two chunks at cut 300 then lose next chunk; no data from cut 301 or successful completion.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Projection preparation binds exact source cut, requested field IDs, row incidence and authorized scope across all required stripes before exposing cursor. A later generation stripe cannot repair a missing originally required one. If an existing streaming consumer has seen a prefix before failure, preserve prefix observation but classify terminal noncompletion rather than synthesized successful EOF.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [segment.contract.md](segment.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-4D215FCEB7886FED03A5-R193-01.** Columnar engine MUST NOT combine stripes from different source cuts or claim complete result after a missing required stripe.

**TEST-4D215FCEB7886FED03A5-R193-01 (NotRun; verifies REQ-4D215FCEB7886FED03A5-R193-01).** At cut C1 admit stripes F,G for rows A,B; after A output, G-B source unavailable and C2 version available. Stop with incomplete terminal result and no C2 graft; release exact scan pins after cleanup.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate columnar projection profile needs exact registry/layout/codec and row/field identity/visibility provider contract; no logical write authority..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### COL-V1 read composition
Take exact retained verified segment and immutable expected generation/row and field proof; selected projection list nonempty, unique subset of original admitted field IDs in requested order. Query returns all rows ascending original row-ID order and one Option<i128> scalar per requested field. Resolve selected columns once under bounded linear lookup; only after full segment proof, prehold checked output capacity N*F fixed scalar records plus row-ID/projection metadata, then copy values in row-major order. Separate actual source and output capacity; no hidden dynamic copies/format; all result backing paid. Check grant before each bounded output row/field visit; denial/cancel or pin loss before terminal move yields no partial vector or Success/EOF. Temporary source pins drain before delivering owned independent result; original segment never updated. No filtering/aggregates/Arrow/SQL/row mutation or data-model schema inference in selected scope. Missing field refuses rather than defaulting null.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [segment.contract.md](segment.contract.md) · [column.contract.md](column.contract.md).

**REQ-4D215FCEB7886FED03A5-R195-01.** COL-V1 composition MUST return exact complete same-cut row-major projection only under verified field/row proof and bounded resource custody.

**TEST-4D215FCEB7886FED03A5-R195-01 (NotRun; verifies REQ-4D215FCEB7886FED03A5-R195-01).** CO-05: source rows 10,20, fields [9,2], field9 values [0,null], field2 values [-1,7]; request [2,9] → rows (−1,0),(7,null). Deny output grant after first prepared row, no returned prefix. Unknown field refuses. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-columnar/src/engine.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): COL-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-4D215FCEB7886FED03A5-R196-01.** Preserve exact approved role crates/samueldb-storage-columnar/src/engine.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-4D215FCEB7886FED03A5-R196-01 (NotRun; verifies REQ-4D215FCEB7886FED03A5-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-columnar/src/engine.contract.md membership and scope COL-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-4D215FCEB7886FED03A5-R234-01.** Complete row-major projection with checked charged selected field/cursor/output backing and original generation and ledger. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-4D215FCEB7886FED03A5-R234-01 (NotRun in design; verifies REQ-4D215FCEB7886FED03A5-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
