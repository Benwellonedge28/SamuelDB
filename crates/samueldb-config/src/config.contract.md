---
document_id: "SDB-DOC-E3D3D493629951F35009"
title: "Rust contract: crates/samueldb-config/src/config.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-config/src/config.rs"
contract_level: 4
design_path: "crates/samueldb-config/src/config.contract.md"
implementation_path: "crates/samueldb-config/src/config.rs"
parent_contract: "docs/implementation/crates/config.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E3D3D493629951F35009-813FFB0E44","REQ-E3D3D493629951F35009-6D2BA34116","REQ-E3D3D493629951F35009-R153-01","REQ-E3D3D493629951F35009-R153-02","REQ-E3D3D493629951F35009-R193-01","REQ-E3D3D493629951F35009-R194-01","REQ-E3D3D493629951F35009-R195-01","REQ-E3D3D493629951F35009-R195-02"]
test_ids: ["TEST-E3D3D493629951F35009-A2E94225D0","TEST-E3D3D493629951F35009-BD8C88C062","TEST-E3D3D493629951F35009-3C46EDE415","TEST-E3D3D493629951F35009-R153-01","TEST-E3D3D493629951F35009-R153-02","TEST-E3D3D493629951F35009-R193-01","TEST-E3D3D493629951F35009-R194-01","TEST-E3D3D493629951F35009-R195-01","TEST-E3D3D493629951F35009-R195-02"]
referenced_requirement_ids: ["F02"]
prior_document_sha256: "0e68189485cf03aa90ad80e3df09f6b493f59d8f44def7c93f885177d8debd61"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "071701510abae826b81155c87ebe06b7c4751660f77f08f494e179fd9e79af75"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E3D3D493629951F35009-813FFB0E44","REQ-E3D3D493629951F35009-6D2BA34116"],"dependency":["TEST-E3D3D493629951F35009-3C46EDE415"],"verification":["TEST-E3D3D493629951F35009-3C46EDE415"]}}
paired_requirement_tests: [{"requirement":"REQ-E3D3D493629951F35009-R153-01","test":"TEST-E3D3D493629951F35009-R153-01","status":"NotRun"},{"requirement":"REQ-E3D3D493629951F35009-R153-02","test":"TEST-E3D3D493629951F35009-R153-02","status":"NotRun"},{"requirement":"REQ-E3D3D493629951F35009-R193-01","test":"TEST-E3D3D493629951F35009-R193-01","status":"NotRun"},{"requirement":"REQ-E3D3D493629951F35009-R194-01","test":"TEST-E3D3D493629951F35009-R194-01","status":"NotRun"},{"requirement":"REQ-E3D3D493629951F35009-R195-01","test":"TEST-E3D3D493629951F35009-R195-01","status":"NotRun"},{"requirement":"REQ-E3D3D493629951F35009-R195-02","test":"TEST-E3D3D493629951F35009-R195-02","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact field types, approved layer precedence and canonical configuration identity."}
r194_review: {"disposition":"CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun","remaining_gate":"Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun."}
r195_review: {"disposition":"CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["CFG0-BUDGET-INSPECT: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-config/src/config.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-config/src/config.rs` · **Owner:** [config authority](../../../docs/implementation/crates/config.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../../docs/implementation/features/F02.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Profile and explicit typed overrides → effective configuration epoch

This file operates inside the config boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Resolve named precedence and validate safety before applying future admission; do not silently mutate live semantics

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidConfig or UnsafeProfile, keep prior approved state

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reload with unknown required entry does not change active provider
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Effective configuration and governed telemetry (R080)

Resolve supported defaults, approved deployment, session narrowing and operation narrowing with per-field provenance in an immutable validated epoch. Refuse a requested operation right outside its session bound even if the deployment permits that right for someone else.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ComposeEffectiveConfig(profile seed, approved overrides, narrower use restrictions) → immutable candidate or refusal.** Validate allowed precedence and preserve per-field source before passing to validator. Valid memory restriction narrows quota; later request for excess privilege does not override deployment denial. No mutation or activation at composition and temporary input buffers stay private.

## Paired interface R090 · D02

[Integration rule D02](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d02) · [Counterpart](../../../crates/samueldb-config/src/loader.contract.md).

**D02 consumer ← Config Loader (crates/samueldb-config/src/loader.rs).** Verify loader provenance belongs to approved deployment input, parse entire candidate, then resolve base/approval/narrowing precedence over typed fields. Duplicate fields or unapproved source refuses before activating and frees private inputs; valid source yields an inert effective candidate, not an admitted epoch.

## Implementation acceptance R094-OPS-01

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**CFG-A01.** Given development data quota 64 units, approved deployment quota 48 and session ceiling 32, operation request 24 admits 24 with all contributing origins recorded. Under the same fixture, operation request 40 is refused rather than widened or silently truncated. Effective config owner must show one immutable snapshot only; no connection or provider activation during candidate calculation.

## End-to-end schedule R098-O01-1

[Implementation schedule O01](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o01) · [Step 2](../../../crates/samueldb-config/src/validation.contract.md#end-to-end-schedule-r098-o01-2) · [Step 3](../../../crates/samueldb-config/src/reload.contract.md#end-to-end-schedule-r098-o01-3). Documentary acceptance only; not executed.

**O01 · Compose.** On a qualified direct G1-V fixture and active generation 5, compose A and B using the same approved defaults and host-evidence cut; carry explicit base-generation and candidate identities. A and B are inert and open nothing. Interrupt A after compose: no epoch change, and release the unused candidate budget.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Pure composition sign-off.** Record source precedence and immutable candidate identity from real typed config composition, and separately observe active generation and provider-open counters. Discard candidate A after composition before validation/publication and verify unchanged epoch, zero open/use calls and freed staging; output hash of the proposed config alone is not publication proof.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Bind registry qualification and bounded host limits before deriving the immutable EffectiveProfile and ConfigEpoch. Give scoped consumers only the admitted profile and redacted provenance required for their role; a readable override source is not proof of approval. Missing required provider stays unsupported, never remapped to development defaults or activated by composition alone.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Refuse an operation override that exceeds its admitted parent envelope before giving config proof to any owner; do not silently merge greater authority. Discard composed candidate on interrupt or unsupported field without advancing ConfigEpoch. Later retry must resolve exact approved precedence against current seed and limits, not preserve previously rejected increases.

## Master clause reconciliation R119 M25-003

[Pinned master clause M25-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1163-L1163) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m25-003). Reviewed-partial; design only, runtime NotRun.

Administration configuration shall preserve field origin and effective profile/epoch separately, so intent and resolved limits remain distinguishable. Runtime narrowing cannot broaden operation rights via deployment defaults. A successful inspect or merge preview is not approval to apply. Config requiring new security/storage assumptions shall be classified as a qualified lifecycle transition or refused, not live-mutated.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Required typed effective profile and resource proof for direct G1-V open, separate from provisioning/configuring hosted W1 and durable storage. Inspect actual admitted generation, negative attempts to demand durable/network capabilities from local profile, and real owner factory counters. Unknown primitive or host authorization leaves that profile unsupported, not development downgrade.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Derive EffectiveProfile and ConfigEpoch with existing registry/core/resource/error abstractions. Do not import concrete server, platform or storage engines to make missing provider qualifications appear during profile merge. An unsupported requirement stays invalid/disabled, and composing inert config cannot publish readiness or allocate listener/writer grants.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Construct explicit volatile profile with restricted configuration and one denied durable/network candidate. Independently inspect effective feature snapshot and actual provider/open counters; check ceiling narrowing and no ambient endpoint or old config fallback. Review artifact records pinned EffectiveProfile and rejected requests, distinguishes published config from unvalidated draft and makes no hosted readiness claim.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L53: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R122 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E3D3D493629951F35009-813FFB0E44 | 12 | requirement_group |
| REQ-E3D3D493629951F35009-6D2BA34116 | 17 | requirement_group |
| TEST-E3D3D493629951F35009-A2E94225D0 | 22 | evidence_group |
| TEST-E3D3D493629951F35009-BD8C88C062 | 55 | evidence_group |
| TEST-E3D3D493629951F35009-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/config.md](../../../docs/implementation/crates/config.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: **ComposeEffectiveConfig(profile seed, approved overrides, narrower use restrictions) → immutable candidate or refusal.** Validate allowed precedence and preserve per-field source before passing to validator. Valid memory restriction narrows quota; later request for excess privilege does not override deployment denial. No mutation or activation at composition and temporary input buffers stay private. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Resolve named precedence and validate safety before applying future admission; do not silently mutate live semantics; existing IDs REQ-E3D3D493629951F35009-813FFB0E44, REQ-E3D3D493629951F35009-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: **Dependency guard:** Derive EffectiveProfile and ConfigEpoch with existing registry/core/resource/error abstractions. Do not import concrete server, platform or storage engines to make missing provider qualifications appear during profile merge. An unsupported requirement stays invalid/disabled, and composing inert config cannot publish readiness or allocate listener/writer grants.; existing IDs TEST-E3D3D493629951F35009-3C46EDE415 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: **Failure decisions:** Refuse an operation override that exceeds its admitted parent envelope before giving config proof to any owner; do not silently merge greater authority. Discard composed candidate on interrupt or unsupported field without advancing ConfigEpoch. Later retry must resolve exact approved precedence against current seed and limits, not preserve previously rejected increases. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R131; L96: **First-build evidence:** Construct explicit volatile profile with restricted configuration and one denied durable/network candidate. Independently inspect effective feature snapshot and actual provider/open counters; check ceiling narrowing and no ambient endpoint or old config fallback. Review artifact records pinned EffectiveProfile and rejected requests, distinguishes published config from unvalidated draft and makes no hosted readiness claim.; existing IDs TEST-E3D3D493629951F35009-3C46EDE415 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E3D3D493629951F35009-813FFB0E44, REQ-E3D3D493629951F35009-6D2BA34116 and existing verification identifiers TEST-E3D3D493629951F35009-3C46EDE415 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Named profile seed, approved typed overrides and narrower constraints -> immutable candidate effective configuration preserving precedence and provenance.

Controlling and related design paths: [config.md](../../../docs/implementation/crates/config.md) · [defaults.contract.md](defaults.contract.md) · [validation.contract.md](validation.contract.md).

### Normative behaviour and paired acceptance

**REQ-E3D3D493629951F35009-R153-01.** Effective configuration MUST distinguish explicit configured zero from an absent field invoking a default.

**TEST-E3D3D493629951F35009-R153-01 (NotRun; verifies REQ-E3D3D493629951F35009-R153-01).** NotRun: Resolve a typed zero budget field versus omitted budget under the same profile; verify different source provenance and no default silently replaces zero.

**REQ-E3D3D493629951F35009-R153-02.** Effective configuration MUST reject a conflicting stronger override when authority only permits narrowing.

**TEST-E3D3D493629951F35009-R153-02 (NotRun; verifies REQ-E3D3D493629951F35009-R153-02).** NotRun: Set approved maximum budget to 100 and environment proposal to 200; refuse widened candidate instead of normalizing it silently.

### Applicability and remaining decisions

Config composes values, not activation, raw provider selection or durable semantics.

**Open before D4:** Field schema and precedence table runtime conformance remain pending.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Store effective fields as a resolved value plus provenance of the admitted source layer, distinguishing missing, explicitly set and rejected candidates. Keep normalized candidate identity immutable through proof handoff; do not expose secret provenance detail through public diagnostics.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [defaults.contract.md](defaults.contract.md) · [validation.contract.md](validation.contract.md).

**REQ-E3D3D493629951F35009-R193-01.** Equal resolved field values from different candidate histories cannot reuse a validation proof unless admitted identity matches exactly.

**TEST-E3D3D493629951F35009-R193-01 (NotRun; verifies REQ-E3D3D493629951F35009-R193-01).** Default grant value equals explicit value in another candidate; proof for candidate 1 cannot publish candidate 2 merely because resolved number matches.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact field types, approved layer precedence and canonical configuration identity..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

### CFG0 private fixed-shape composition

Own typed field pair DataMemoryBytes then ActiveOperationMemoryBytes, u64 bytes. Consume shape-checked canonical [Option<u64>;2] maps for deployment, session, operation and both host caps; None inherits, Some(0) explicit. Seed from defaults. Apply deployment against seed, then min(host), then session, operation, with exact failure order in Doc367. Every explicit setting <= previous field amount, data check first then operation; relation op<=data after both, including after host reduction. Strict host-lowering captured independently, latest explicit source unchanged by min; host cap/flag held through later restriction as historical observation. Explicit equal changes source label. No fallback, unit conversion, cap enlargement, clamping invalid explicit request, implicit paired correction, or borrow from another field. Failure returns no staged facts. Comparisons/assignment, no runtime arithmetic overflow; fixed slots/return shape, no allocations or owner handles. Inert facts not live EffectiveProfile. Projection belongs to façade after complete success.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [367-r054-config-and-readiness-contract.md](../../../docs/implementation/367-r054-config-and-readiness-contract.md) · [defaults.contract.md](defaults.contract.md) · [validation.contract.md](validation.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-E3D3D493629951F35009-R194-01.** Composition MUST preserve exact phase order, latest explicit source, host cap and host-phase reduction; no partial facts on refusal.

**TEST-E3D3D493629951F35009-R194-01 (NotRun; verifies REQ-E3D3D493629951F35009-R194-01).** CFG0-C01 (proposed): deployment data32MiB op8MiB; caps data24MiB op8MiB; session data16MiB op8MiB explicitly equal; operation data0/op0 yields both zero Operation source, caps preserved, historical host flag true only for data. Absent op layer instead inherits session data16/op8. Session data25MiB > host24 refuses WideningRejected. Host data4MiB/op8MiB refuses RelationRejected not secretly changing op.

**Design handoff disposition:** CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun.

**Remaining gate:** Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion crates/samueldb-config/src/config.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): CFG0-BUDGET-INSPECT. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E3D3D493629951F35009-R195-01.** Preserve the approved role boundary for CFG0-BUDGET-INSPECT; do not use its documented handoff to widen the component or assert execution.

**TEST-E3D3D493629951F35009-R195-01 (NotRun; verifies REQ-E3D3D493629951F35009-R195-01).** RV195-APPROVAL-config.contract.md: verify this exact role against Rev194 scope membership CFG0-BUDGET-INSPECT; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 195 — Candidate design closure

CFG1 loader hands complete normalized deployment slots to CFG0 scalar composer. Its private verified Both fact can enter sterile plan only under exact fixture state marker; no live EffectiveProfile by copying output. Existing numeric staging and provenance unchanged for both separate profiles.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [loader.contract.md](loader.contract.md) · [reload.contract.md](reload.contract.md).

**REQ-E3D3D493629951F35009-R195-02.** CFG1 composer MUST preserve original typed input precedence for text-derived overrides and never manufacture live snapshot.

**TEST-E3D3D493629951F35009-R195-02 (NotRun; verifies REQ-E3D3D493629951F35009-R195-02).** Text deployment data=33554432 then caps 25165824/op16777216 and session data16777216 yields exact 16777216 with Session origin and host flag, matching CFG0 typed fixture.

**Design handoff disposition:** CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 233 — Fixed typed composition

**REQ-E3D3D493629951F35009-R233-CFG-01.** The seed, deployment, independent host caps, session and operation phases preserve exact latest explicit provenance and host-phase strict reduction, compare data before operation, then independently enforce operation <= data after each phase. Refuse wider explicit requests, never clamp or salvage; fixed return pair only after all checks. CFG1 feeds canonical complete deployment entries into unchanged CFG0 composer. Scope remains the previously approved CFG0-BUDGET-INSPECT and/or CFG1-FIXTURE-TRANSITION exact local candidate only. No actual repository Cargo activation or deployment qualification.

**TEST-E3D3D493629951F35009-R233-CFG-01 (NotRun in design; verifies REQ-E3D3D493629951F35009-R233-CFG-01).** Exact data32/op8, cap24/op8, session16/op8, explicit zeros preserve cap/flag; widening >host and invalid intermediate relation refuse without partial facts. Standalone isolated exact source and feature build evidence recorded separately from this design.
