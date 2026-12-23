---
document_id: "SDB-DOC-7D2D8EF21E24A8B8EA29"
title: "Rust contract: crates/samueldb-platform/src/accelerator.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-platform/src/accelerator.rs"
contract_level: 4
design_path: "crates/samueldb-platform/src/accelerator.contract.md"
implementation_path: "crates/samueldb-platform/src/accelerator.rs"
parent_contract: "docs/implementation/crates/platform.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7D2D8EF21E24A8B8EA29-9E73E878F3","REQ-7D2D8EF21E24A8B8EA29-53D0C7ED15","REQ-7D2D8EF21E24A8B8EA29-R153-01","REQ-7D2D8EF21E24A8B8EA29-R153-02","REQ-7D2D8EF21E24A8B8EA29-R193-01","REQ-7D2D8EF21E24A8B8EA29-R196-01","REQ-7D2D8EF21E24A8B8EA29-R197-01"]
test_ids: ["TEST-7D2D8EF21E24A8B8EA29-2B1D6194EB","TEST-7D2D8EF21E24A8B8EA29-08540E713A","TEST-7D2D8EF21E24A8B8EA29-F61641013B","TEST-7D2D8EF21E24A8B8EA29-R153-01","TEST-7D2D8EF21E24A8B8EA29-R153-02","TEST-7D2D8EF21E24A8B8EA29-R193-01","TEST-7D2D8EF21E24A8B8EA29-R196-01","TEST-7D2D8EF21E24A8B8EA29-R197-01"]
referenced_requirement_ids: ["F03","F20","F50","F79","P010","P099"]
prior_document_sha256: "086dc4783ee87d77f19f12db5300779ebf0c93578d8eaad5ddb3f4111ab7bcaf"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c0be6b9dbaf4b111ae3c9a9a8d8e08dad15fee746e0b1b22a1ce3f33370e0a73"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-7D2D8EF21E24A8B8EA29-9E73E878F3","REQ-7D2D8EF21E24A8B8EA29-53D0C7ED15"],"dependency":["TEST-7D2D8EF21E24A8B8EA29-F61641013B"],"verification":["TEST-7D2D8EF21E24A8B8EA29-F61641013B"]}}
paired_requirement_tests: [{"requirement":"REQ-7D2D8EF21E24A8B8EA29-R153-01","test":"TEST-7D2D8EF21E24A8B8EA29-R153-01","status":"NotRun"},{"requirement":"REQ-7D2D8EF21E24A8B8EA29-R153-02","test":"TEST-7D2D8EF21E24A8B8EA29-R153-02","status":"NotRun"},{"requirement":"REQ-7D2D8EF21E24A8B8EA29-R193-01","test":"TEST-7D2D8EF21E24A8B8EA29-R193-01","status":"NotRun"},{"requirement":"REQ-7D2D8EF21E24A8B8EA29-R196-01","test":"TEST-7D2D8EF21E24A8B8EA29-R196-01","status":"NotRun"},{"requirement":"REQ-7D2D8EF21E24A8B8EA29-R197-01","test":"TEST-7D2D8EF21E24A8B8EA29-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact device qualification, safe dependency closure and parity witness protocol."}
r196_review: {"disposition":"PLAT0-QUALIFIED-METADATA scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["PLAT0-QUALIFIED-METADATA: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-platform/src/accelerator.rs

**Revision 045 P010:** [Candidate refinement](../../../docs/implementation/268-p010-precision-hardware-parity.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-platform/src/accelerator.rs` · **Owner:** [platform authority](../../../docs/implementation/crates/platform.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F20](../../../docs/implementation/features/F20.md), [F50](../../../docs/implementation/features/F50.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Exact context, shape/operator version, qualified adapter and snapshot-bound typed values → scoped accelerated plan/results or reference-path advice

This file operates inside the platform boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Preflight Safe Rust dependency and capability evidence; reserve transfer/work, validate results and flags against qualified semantics, release scratch on failure. No accelerator is transaction or storage authority; no FFI path or silent approximate fallback.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
UnsupportedAccelerator; ContextMismatch; DeviceUnavailable; Cancelled.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A supported exact integer fixture matches reference bytes; a device reset releases buffers and selects reference only if caller policy and unchanged snapshot permit.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific artifact portability (R079)

Bind exact read-only fixture and qualified device/profile before typed export. Device success alone cannot authorize publication; require independent parity or typed refusal. Lanes that lose X/Z or precision cannot claim exact transplant.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M31-002](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-002), [M31-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-003), [M31-008](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-008), [M31-009](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-009).

Compute-provider qualification is separate from database admission of immutable computation data. Admission of a circuit, tensor or waveform grants no hardware task and cannot infer ability to execute it. For a separately approved accelerator path compare exact results, failure conditions and cleanup against the Safe Rust reference for the frozen profile. Fixture stored artifact remains readable when accelerator unavailable, with no platform callback.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AdmitComputeCandidate accepts declared operation, immutable permitted input role and qualified executor evidence; checks exact semantics and bounded lease before transfer. Device detection or successful opaque data import cannot invoke work. Release scoped input/output grants on cancel only after completion/cleanup; late result from a different generation is discarded. Fixture read a frozen waveform with no accelerator and keep data readable without execution capability.

## Paired interface R092 · R04

[Integration rule R04](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r04) · [Counterpart](../../../crates/samueldb-platform/src/lib.contract.md).

R04 producer for platform/src/lib: disclose exact qualified optional operation set and independent current parity evidence. Hardware presence is diagnostic only; inert supported data does not invoke an accelerator. Firmware/target generation drift invalidates previously measured implementation evidence while not preventing policy-authorized typed data inspection.

## Implementation acceptance R096-ROOT-04

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C04. Select optional exact numeric accelerator only after operation/parity qualification and scoped output lease. Give well-formed source and an independently verified CPU expected value 3/8; optional target without same operation parity remains unsupported before transfer. On qualified target run matching values, then drift device identity after dispatch and discard stale result from release; release scratch only after bounded drain.

## End-to-end schedule R101-T06-3

[Implementation schedule T06](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t06) · [Step 1](../../../crates/samueldb-platform/src/provider.contract.md#end-to-end-schedule-r101-t06-1) · [Step 2](../../../crates/samueldb-platform/src/processor.contract.md#end-to-end-schedule-r101-t06-2). Documentary acceptance only; not executed.

T06 · Step 3 of 3. Run only the separately qualified operator and freeze request, grant and exact snapshot. Negative device unavailability before result validation yields no public result and releases scratch/transfer charges; reference-path advice is not silent fallback. Positive returns exactly 2 with applicable verified flags and no storage effect.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Design sign-off NotRun: qualified alternate execution target must record operator/version, exact numeric context, shape, pinned snapshot, transfer budget and resulting typed values. Independent Safe Rust reference oracle includes adjacent exact values that become equal when rounded and a mismatched device profile. Silent approximation, unqualified foreign path or publishing late cancelled device result blocks acceptance. Drain transfer buffers and preserve owner authority; no device result provides transaction or storage proof.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume an independently qualified exact operator/target from processor selection and the caller's bounded resource grant. Bind array shape, canonical context and snapshot before transferring inputs, stage results and check semantics before returning to the execution owner. Missing parity, unavailable device or failed reservation yields a scoped refusal/advice, not approximate output or silent fallback.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Exact target/operator parity plus a scoped grant, canonical context and matching shape may produce a verified staged result for execution. Missing parity or grant refuses before dispatch; device loss or failed verification before publication discards private results and settles measured work. Rerun only through a separately qualified path under current authority, not an unapproved alternate device or rounded output.

## Master clause reconciliation R119 M30-008

[Pinned master clause M30-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1270-L1270) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m30-008). Reviewed-partial; design only, runtime NotRun.

Admit an optional accelerator only with exact operator-context parity, validated shape and target-specific Safe Rust closure. Stage outputs privately, keep invalid or interrupted results unpublished, and release just that attempt's scratch. Device discovery cannot become a qualification, and a failure must not silently substitute an approximate kernel or expose a partial trustworthy-looking result.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Keep an accelerator outside the first CPU-only G1-V release. Later activation requires owner-witnessed exact operator/context and target parity, bounded transfer/staging and an independently qualified Safe Rust closure. A partial output, shape mismatch or weaker numeric behavior blocks that device route. Leave it unavailable and requalify the precise target/kernel pair, never silently substituting an approximate backend.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Keep the platform accelerator behind the approved error/resource dependency boundary and qualified exact operator evidence supplied by its owning execution/composition side. Do not pull in query, model or numeric kernels to infer semantic parity or fallback. Missing target, shape, operator parity or grant stops dispatch and drains private scratch without releasing an approximate or partial result.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-H01: Compare exact reference output at a pinned snapshot to an adapter claiming the right operator but wrong shape semantics. Use independently enumerated typed inputs and expected rows; the unqualified path cannot publish results. Record an explicitly selected permitted reference route separately from automatic downgrade, with adapter or reference identity.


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
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L43: literal candidate | Review context |
| Determinism | L73: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R124 | Review section |
| Observability | L63: Implementation sign-off evidence R107 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-7D2D8EF21E24A8B8EA29-9E73E878F3 | 14 | requirement_group |
| REQ-7D2D8EF21E24A8B8EA29-53D0C7ED15 | 19 | requirement_group |
| TEST-7D2D8EF21E24A8B8EA29-2B1D6194EB | 24 | evidence_group |
| TEST-7D2D8EF21E24A8B8EA29-08540E713A | 63 | evidence_group |
| TEST-7D2D8EF21E24A8B8EA29-F61641013B | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/platform.md](../../../docs/implementation/crates/platform.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R087; L44: AdmitComputeCandidate accepts declared operation, immutable permitted input role and qualified executor evidence; checks exact semantics and bounded lease before transfer. Device detection or successful opaque data import cannot invoke work. Release scoped input/output grants on cancel only after completion/cleanup; late result from a different generation is discarded. Fixture read a frozen waveform with no accelerator and keep data readable without execution capability. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Preflight Safe Rust dependency and capability evidence; reserve transfer/work, validate results and flags against qualified semantics, release scratch on failure. No accelerator is transaction or storage authority; no FFI path or silent approximate fallback.; existing IDs REQ-7D2D8EF21E24A8B8EA29-9E73E878F3, REQ-7D2D8EF21E24A8B8EA29-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R129; L98: Keep the platform accelerator behind the approved error/resource dependency boundary and qualified exact operator evidence supplied by its owning execution/composition side. Do not pull in query, model or numeric kernels to infer semantic parity or fallback. Missing target, shape, operator parity or grant stops dispatch and drains private scratch without releasing an approximate or partial result.; existing IDs TEST-7D2D8EF21E24A8B8EA29-F61641013B | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R115; L80: Exact target/operator parity plus a scoped grant, canonical context and matching shape may produce a verified staged result for execution. Missing parity or grant refuses before dispatch; device loss or failed verification before publication discards private results and settles measured work. Rerun only through a separately qualified path under current authority, not an unapproved alternate device or rounded output. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R134; L104: R134-H01: Compare exact reference output at a pinned snapshot to an adapter claiming the right operator but wrong shape semantics. Use independently enumerated typed inputs and expected rows; the unqualified path cannot publish results. Record an explicitly selected permitted reference route separately from automatic downgrade, with adapter or reference identity.; existing IDs TEST-7D2D8EF21E24A8B8EA29-F61641013B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-7D2D8EF21E24A8B8EA29-9E73E878F3, REQ-7D2D8EF21E24A8B8EA29-53D0C7ED15 and existing verification identifiers TEST-7D2D8EF21E24A8B8EA29-F61641013B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Exact operator/context and typed snapshot-bound values plus qualified safe device adapter -> accelerated result/plan or explicit refusal/reference advice.

Controlling and related design paths: [platform.md](../../../docs/implementation/crates/platform.md) · [processor.contract.md](processor.contract.md) · [capabilities.contract.md](capabilities.contract.md) · [268-p010-precision-hardware-parity.md](../../../docs/implementation/268-p010-precision-hardware-parity.md).

### Normative behaviour and paired acceptance

**REQ-7D2D8EF21E24A8B8EA29-R153-01.** The accelerator MUST verify parity for the exact admitted context and operator version before transferring values.

**TEST-7D2D8EF21E24A8B8EA29-R153-01 (NotRun; verifies REQ-7D2D8EF21E24A8B8EA29-R153-01).** NotRun: Provide validated parity for operator revision 2 but request revision 3 on same device; device transfer count zero.

**REQ-7D2D8EF21E24A8B8EA29-R153-02.** A device reset MUST discard partial output and return owned transfer/work resources without substituting approximation.

**TEST-7D2D8EF21E24A8B8EA29-R153-02 (NotRun; verifies REQ-7D2D8EF21E24A8B8EA29-R153-02).** NotRun: Inject reset after first output block of exact calculation; require no partial published result and no approximate fallback.

### Applicability and remaining decisions

Acceleration has no storage, commit or export authorization; reference reroute only within original permitted semantics.

**Open before D4:** Actual device dependencies and parity witness protocol remain to be qualified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Acquire hardware work only under qualified exact operator/context/target parity evidence; hold any private result and transfer ownership until accepted completion, with no hidden switch to a different precision. If reset interrupts work, drain only the original admitted resources; reference path is a new separately admitted attempt if permitted.

Controlling design references: [platform.md](../../../docs/implementation/crates/platform.md) · [processor.contract.md](processor.contract.md) · [version.contract.md](../../samueldb-extension-api/src/version.contract.md).

**REQ-7D2D8EF21E24A8B8EA29-R193-01.** Hardware reset cannot release partial result or silently invoke unqualified fallback.

**TEST-7D2D8EF21E24A8B8EA29-R193-01 (NotRun; verifies REQ-7D2D8EF21E24A8B8EA29-R193-01).** Admitted exact operation returns partial private result then device resets. Verify no published result, no fallback call, and original transfer resources drained once.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact device qualification, safe dependency closure and parity witness protocol..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own private parity reducer with independent reference and device expected contexts, same operator semantics and matching observed outcomes. Precheck cancellation, exact scope/context and independent current qualification; then compare typed result discriminant, exact borrowed canonical bytes or stable typed failure codes/args under checked work allowance. Match yields observation only; mismatch yields exact-context quarantine proposal, optional already-computed reference candidate only if request optionally accelerated and current release basis matches; no new kernel call. Unavailable or canceled refuses. No arithmetic implementation or actual provider execution.

Controlling design references: [platform.md](../../../docs/implementation/crates/platform.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [processor.contract.md](processor.contract.md) · [network.contract.md](network.contract.md) · [lib.contract.md](lib.contract.md) · [268-p010-precision-hardware-parity.md](../../../docs/implementation/268-p010-precision-hardware-parity.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md).

**REQ-7D2D8EF21E24A8B8EA29-R196-01.** Accelerator parity MUST compare exact outcomes, separate optional reference from new fallback execution and reject stale/mismatched contexts.

**TEST-7D2D8EF21E24A8B8EA29-R196-01 (NotRun; verifies REQ-7D2D8EF21E24A8B8EA29-R196-01).** PLAT0-A: reference encoded byte value A vs device A ⇒ ParityObserved; device B ⇒ quarantine proposal; Optional + separately current qualified reference ⇒ BaselineCandidate, Required ⇒ no candidate; canceled wins before comparison; error vs success mismatch.

**Design handoff disposition:** PLAT0-QUALIFIED-METADATA scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-platform/src/accelerator.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): PLAT0-QUALIFIED-METADATA. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [platform.md](../../../docs/implementation/crates/platform.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-7D2D8EF21E24A8B8EA29-R197-01.** Preserve exact approved role crates/samueldb-platform/src/accelerator.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-7D2D8EF21E24A8B8EA29-R197-01 (NotRun; verifies REQ-7D2D8EF21E24A8B8EA29-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-platform/src/accelerator.contract.md membership and scope PLAT0-QUALIFIED-METADATA with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Selected isolated implementation candidate

PLAT0 compares independently supplied qualified current outcomes under full original reference/device contexts with shared operator semantics. Exact bytes or stable failure code/typed argument bytes after checked allowance; mismatch yields inert quarantine proposal and only an already-computed candidate when optional and exact current reference release basis matches. Fixed context retained inline without unadmitted allocation, not execution/release. Two selected actual tests and strict Clippy passed.

Actual candidate evidence is recorded separately. All earlier approved roles and full production NotRun status are preserved. The scratch selector and build evidence remain separately recorded, not active workspace or runtime admission.
