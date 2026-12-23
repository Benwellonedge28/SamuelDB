---
document_id: "SDB-DOC-AAA840EDF3507BD66614"
title: "Rust contract: crates/samueldb-observability/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-observability/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-observability/src/lib.contract.md"
implementation_path: "crates/samueldb-observability/src/lib.rs"
parent_contract: "docs/implementation/crates/observability.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AAA840EDF3507BD66614-813FFB0E44","REQ-AAA840EDF3507BD66614-6D2BA34116","REQ-AAA840EDF3507BD66614-R154-01","REQ-AAA840EDF3507BD66614-R154-02","REQ-AAA840EDF3507BD66614-R193-01","REQ-AAA840EDF3507BD66614-R195-01","REQ-AAA840EDF3507BD66614-R196-01","REQ-AAA840EDF3507BD66614-R196-02","REQ-AAA840EDF3507BD66614-R197-01"]
test_ids: ["TEST-AAA840EDF3507BD66614-A2E94225D0","TEST-AAA840EDF3507BD66614-1559B87472","TEST-AAA840EDF3507BD66614-462CB555EF","TEST-AAA840EDF3507BD66614-R154-01","TEST-AAA840EDF3507BD66614-R154-02","TEST-AAA840EDF3507BD66614-R193-01","TEST-AAA840EDF3507BD66614-R195-01","TEST-AAA840EDF3507BD66614-R196-01","TEST-AAA840EDF3507BD66614-R196-02","TEST-AAA840EDF3507BD66614-R197-01"]
referenced_requirement_ids: ["F26","F52","F74","P099"]
prior_document_sha256: "48069cebcdd87cfd28fdba9ce4d2ed1536fd3f29bd3d79c35c42fb0968a8b946"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f56c9ff311dac984328de68d68ec4de8bc2273bb16da830545d79081e14fbe2d"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-AAA840EDF3507BD66614-813FFB0E44","REQ-AAA840EDF3507BD66614-6D2BA34116"],"dependency":["TEST-AAA840EDF3507BD66614-462CB555EF"],"verification":["TEST-AAA840EDF3507BD66614-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-AAA840EDF3507BD66614-R154-01","test":"TEST-AAA840EDF3507BD66614-R154-01","status":"NotRun"},{"requirement":"REQ-AAA840EDF3507BD66614-R154-02","test":"TEST-AAA840EDF3507BD66614-R154-02","status":"NotRun"},{"requirement":"REQ-AAA840EDF3507BD66614-R193-01","test":"TEST-AAA840EDF3507BD66614-R193-01","status":"NotRun"},{"requirement":"REQ-AAA840EDF3507BD66614-R195-01","test":"TEST-AAA840EDF3507BD66614-R195-01","status":"NotRun"},{"requirement":"REQ-AAA840EDF3507BD66614-R196-01","test":"TEST-AAA840EDF3507BD66614-R196-01","status":"NotRun"},{"requirement":"REQ-AAA840EDF3507BD66614-R196-02","test":"TEST-AAA840EDF3507BD66614-R196-02","status":"NotRun"},{"requirement":"REQ-AAA840EDF3507BD66614-R197-01","test":"TEST-AAA840EDF3507BD66614-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact export inventory and opt-in collector capability/configuration."}
r195_review: {"disposition":"OBS0-SCALAR scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["OBS0-SCALAR: D4 scoped; runtime NotRun"]
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"Owner approval of exact isolated REC-SLO-F1 local reducer and verification source. Real P010 accelerator/device parity, P019 signed/authenticated time-to-cut restore, actual P020 observer-clock/availability/SLO deployment qualification remain independent; Rust NotRun."}
---

# Rust contract: crates/samueldb-observability/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-observability/src/lib.rs` · **Owner:** [observability authority](../../../docs/implementation/crates/observability.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F26](../../../docs/implementation/features/F26.md), [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the observability boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for observability; bind declared sibling modules (diagnostics, health, logging, metrics, redaction, tracing), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Effective configuration and governed telemetry (R080)

Import and registry configuration do not enable outbound export. A registered sink without current outbound permission receives no observations; removing it cannot change a verdict from transaction authority.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M29-011](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m29-011).

An observability provider is a named scoped consumer of already projected evidence and owns no record or decision authority. Passing dropped export samples must not rewrite data operation results, and attaching a remote sink shall not enable disclosure without a policy grant.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**RegisterLocalObservationSink(typed open schema, explicitly admitted local sink, resource ceiling) → bounded sink lease or refusal.** Validate field schema and output destination before attaching the lease. Qualifying one local sink yields one inert observation port; loading the façade itself must never export data or register an external destination. On sink removal release buffers and preserve user operation outcomes.

## Paired interface R092 · U12

[Integration rule U12](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u12) · [Counterpart](../../../crates/samueldb-observability/src/health.contract.md).

**U12 consumer ← Observability Health (crates/samueldb-observability/src/health.rs).** Accept HealthObservation for a scoped sink only after its destination and policy authorize those fields. A valid ready observation attached to an unapproved external sink must not trigger export or mutate lifecycle. Release sink/sample quota on refusal without degrading local operation evidence.

## Implementation acceptance R097-OPS-16

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D16.** Qualify a local sink with a declared projected schema; one allowed observation may be accepted. Adding an external destination without outbound grant or unsupported event fields sends zero bytes externally; dropping the sink refunds its allocations. Neither attaching nor removing a sink changes committed decisions or makes a profile ready.

## End-to-end schedule R102-O04-3

[Implementation schedule O04](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#o04) · [Step 1](../../../crates/samueldb-security/src/lib.contract.md#end-to-end-schedule-r102-o04-1) · [Step 2](../../../crates/samueldb-governance/src/private_releases.contract.md#end-to-end-schedule-r102-o04-2). Documentary acceptance only; not executed.

**O04 · Observe coarse release status.** A separately scoped observation sink may receive one approved coarse owner status; raw input, sampled value and remaining privacy allowance are not inherited from monitoring permission. Simulate revoked sink after result staging: zero external emission and observation buffers released, without changing any authorized governance release/budget outcome.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Observation sink sign-off.** For qualified coarse private-release status, monitor actual governed owner/budget result independently of delivery. Remove permitted outbound projection just before export and require zero external bytes, release sink buffers, and unchanged recorded budget/disposition. Sink readiness or coarse status cannot grant permission to raw or sampled data.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Export inert TraceId, RedactionPolicy, MetricKey and DiagnosticSnapshot shapes and explicitly qualified sink setup only. Attach approved local/outbound sink after scope and budget, then deliver sanitized observation through owner gates. Missing egress approval means local qualification only or refusal, never implicit export on import or authority-side changes.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unqualified sink or missing current egress permission refuses attachment/export; release staged buffers and preserve local qualified mode and owner outcomes. A sink disappears after an event is emitted and may leave delivery uncertain; no observation warrants reexecuting original owner work. Retry only under renewed projection/sink permission and its declared delivery semantics.

## Master clause reconciliation R119 M24-015

[Pinned master clause M24-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1154-L1154) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m24-015). Reviewed-partial; design only, runtime NotRun.

Monitoring sinks may consume owner-defined approved observation projections but cannot select extra raw fields, change measurement semantics, or acquire data authority. Explicit destination and allowed egress qualify each provider separately. A local snapshot renderer remains optional and provider-independent; absent a qualified sink drop/refuse export rather than posting to a default service.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Bounded test observability supports G1-V, but monitoring provider export is optional and destination-specific. Need real projected schema authority, bounded sink behavior and revoked outbound grant control. Otherwise leave external sinks disabled while eligible local evidence remains available. Requalify exact output audience/egress and do not depend on a hidden telemetry provider for direct startup.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Export bounded telemetry facts and approved sink lease interfaces over core/resource/error only. No direct server/security/registry provider activation on import, no rights inference from recorded spans. Absent admissible egress policy keep export disabled or local-only where independently qualified, and never grant output from raw owner observation.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Sink admission worksheet.** Approved bounded local sink can receive one typed already-projected observation. Add optional remote destination without admitted egress grant; independently capture zero outbound opens/bytes while local qualified observation behavior stays unchanged. Retire sink/buffer allocations and record scope/schema profile, not secret destination metadata or affected transactions.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L41: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L1: Rust contract: crates/samueldb-observability/src/lib.rs | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-AAA840EDF3507BD66614-813FFB0E44 | 12 | requirement_group |
| REQ-AAA840EDF3507BD66614-6D2BA34116 | 17 | requirement_group |
| TEST-AAA840EDF3507BD66614-A2E94225D0 | 22 | evidence_group |
| TEST-AAA840EDF3507BD66614-1559B87472 | 61 | evidence_group |
| TEST-AAA840EDF3507BD66614-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/observability.md](../../../docs/implementation/crates/observability.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: **RegisterLocalObservationSink(typed open schema, explicitly admitted local sink, resource ceiling) → bounded sink lease or refusal.** Validate field schema and output destination before attaching the lease. Qualifying one local sink yields one inert observation port; loading the façade itself must never export data or register an external destination. On sink removal release buffers and preserve user operation outcomes. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for observability; bind declared sibling modules (diagnostics, health, logging, metrics, redaction, tracing), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-AAA840EDF3507BD66614-813FFB0E44, REQ-AAA840EDF3507BD66614-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: **Dependency/authority guard:** Export bounded telemetry facts and approved sink lease interfaces over core/resource/error only. No direct server/security/registry provider activation on import, no rights inference from recorded spans. Absent admissible egress policy keep export disabled or local-only where independently qualified, and never grant output from raw owner observation.; existing IDs TEST-AAA840EDF3507BD66614-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: **Failure decisions:** Unqualified sink or missing current egress permission refuses attachment/export; release staged buffers and preserve local qualified mode and owner outcomes. A sink disappears after an event is emitted and may leave delivery uncertain; no observation warrants reexecuting original owner work. Retry only under renewed projection/sink permission and its declared delivery semantics. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: **Sink admission worksheet.** Approved bounded local sink can receive one typed already-projected observation. Add optional remote destination without admitted egress grant; independently capture zero outbound opens/bytes while local qualified observation behavior stays unchanged. Retire sink/buffer allocations and record scope/schema profile, not secret destination metadata or affected transactions.; existing IDs TEST-AAA840EDF3507BD66614-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-AAA840EDF3507BD66614-813FFB0E44, REQ-AAA840EDF3507BD66614-6D2BA34116 and existing verification identifiers TEST-AAA840EDF3507BD66614-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped telemetry facets and approved sink leases → bounded export interfaces. Design boundary, not a verified Rust API.

Controlling and related design paths: [observability.md](../../../docs/implementation/crates/observability.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [F26.md](../../../docs/implementation/features/F26.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../../docs/implementation/414-r083-master-clause-contract-audit.md).

### Normative behaviour and paired acceptance

**REQ-AAA840EDF3507BD66614-R154-01.** MUST not activate monitoring collector or network by default import

**TEST-AAA840EDF3507BD66614-R154-01 (NotRun; verifies REQ-AAA840EDF3507BD66614-R154-01).** G1-V lifecycle evidence available locally; build/import without hosted exporter remains operational with zero network calls. (NotRun).

**REQ-AAA840EDF3507BD66614-R154-02.** MUST keep sink grants scoped and prevent trace/metric identity from authorizing output

**TEST-AAA840EDF3507BD66614-R154-02 (NotRun; verifies REQ-AAA840EDF3507BD66614-R154-02).** Sink S lease revoked, existing TraceId remains descriptive only; subsequent export refused before send, no automatic alternate destination. (NotRun).

### Applicability and remaining decisions

Optional destination-specific monitoring. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Expose passive event/metric descriptors separately from an explicitly admitted collector or export capability; construction alone may not allocate host transport or background work. A collector attaching after policy rotation receives only currently allowed projection and cannot replay suppressed history by default.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [diagnostics.contract.md](diagnostics.contract.md) · [redaction.contract.md](redaction.contract.md).

**REQ-AAA840EDF3507BD66614-R193-01.** Observability import or descriptor use must not activate a sink.

**TEST-AAA840EDF3507BD66614-R193-01 (NotRun; verifies REQ-AAA840EDF3507BD66614-R193-01).** Construct metric descriptor with exporter disabled and transport unavailable: no I/O or spawned collector; explicit unqualified attach refuses without affecting database outcome.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact export inventory and opt-in collector capability/configuration..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### OBS0-SCALAR selected local contract

Own typed local request/response union for counters, diagnostics, health, log facts and trace close count; no external collector/provider. Select projection, validate source scalar shape and invoke one exact leaf only, then return tagged fixed fact or bounded typed rejection. Work allowance for slice routes, scalar routes fixed work. No cross-family cast; projection None does not skip validation.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [298-p070-observability-redaction-and-counters.md](../../../docs/implementation/298-p070-observability-redaction-and-counters.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [metrics.contract.md](metrics.contract.md) · [redaction.contract.md](redaction.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [health.contract.md](health.contract.md) · [logging.contract.md](logging.contract.md) · [tracing.contract.md](tracing.contract.md).

**REQ-AAA840EDF3507BD66614-R195-01.** Façade MUST be passive and reject malformed observation without publishing partial data.

**TEST-AAA840EDF3507BD66614-R195-01 (NotRun; verifies REQ-AAA840EDF3507BD66614-R195-01).** Import-only/static descriptor has no collector; valid counter result cannot create live metric or span; invalid trace generation still refuses under None.

**Design handoff disposition:** OBS0-SCALAR scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-observability/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): OBS0-SCALAR. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-AAA840EDF3507BD66614-R196-01.** Preserve exact approved role crates/samueldb-observability/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-AAA840EDF3507BD66614-R196-01 (NotRun; verifies REQ-AAA840EDF3507BD66614-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-observability/src/lib.contract.md membership and scope OBS0-SCALAR with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. obs0-scalar -> tests/integration/operational_interfaces.rs (relative ../../../tests/integration/operational_interfaces.rs).

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [operational_interfaces.contract.md](../../../tests/integration/operational_interfaces.contract.md).

**REQ-AAA840EDF3507BD66614-R196-02.** crates/samueldb-observability/src/lib.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-AAA840EDF3507BD66614-R196-02 (NotRun; verifies REQ-AAA840EDF3507BD66614-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/operational_interfaces.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

REC-SLO-F1 facade contract. Route only admitted synthetic ledger and interval records to local immutable reducer, no clock/provider export.

REC-SLO-F1, default-off rec-slo-f1 selector, independent of OBS0-SCALAR. Exact existing Observability lib.rs,metrics.rs,tracing.rs only; zero normal/dev/build/external/proc-macro edges, existing native x86_64-unknown-linux-gnu edition2021/Rust1.97.1/resolver2 library, no extra target. Pure synthetic fixture timing evidence, no clock acquisition, provider, real fault injection, restore, actual hardware comparison or service guarantee. Caller owns complete immutable admitted slices and preheld fixed output/checked work; no dynamic allocation or hidden grant. Every record binds same exact fixture drill/authority/source/clock-incarnation (opaque fixture IDs), same explicit monotonic tick unit, expected ordered independent ack and service observation rosters, fault onset F, completed verified clock continuity through observed horizon H, configured stability duration W≥1 and RPO/RTO threshold ticks. Actual record observations are separately supplied synthetic evidence; reducer validates identities/coverage/timestamps, does not authenticate or invent them. Validate requested scope/edition/current stop before bounded inspection; checked read/work budget includes each slot and exact identity comparison. No negative elapsed time, no overflow or wrap (u64 ticks are finite synthetic clock coordinate, not temporal semantic cap). Comparison of independently listed expected ack IDs and actual observed restored membership by exact IDs; duplicate expected IDs invalid, exact identical replay no-op only with complete original same-epoch body, conflicting duplicate invalid. Acknowledgment timestamp in same clock ≤F. Missing restored status must be independently proved absent under complete sealed restored inventory, not omission from incomplete scan. For complete confirmed ledger and inventory, lost count = number of expected acknowledged operations proved absent (including interior holes); RPO = F minus earliest lost timestamp, or zero if no lost acknowledgments. Return separate per-objective states Measured(count,elapsed) or Unmeasurable; incomplete/foreign/malformed evidence cannot yield numeric success. Do not derive real recovery authority.

RTO uses complete expected contiguous observation schedule of exact non-overlapping half-open time intervals [start,end), F≤start<end≤H, monotonic one clock. Each independently supplied synthetic interval class Healthy only when authorized read AND authorized write successful with same required guarantees throughout that entire interval; Failed or Unknown otherwise, no interpolation from point probes or process restart. A fully proved first complete healthy run of consecutive intervals starting at S≥F and spanning at least W ticks from S yields RTO=S−F; any Failed interval breaks streak. Unknown/missing/gap or foreign monitor evidence prevents certifying first RTO; if an earlier unknown could conceal qualifying run, do not select later measured time—return Unmeasurable. Complete evidence without qualifying run before registered horizon can establish no measured recovery; separate confirmed threshold breach iff continuous complete known evidence rules out a qualifying start by deadline and coverage through deadline+W (checked add, no wrap). Exact interval roster and terminal end prove complete observation; no deadline conclusion from incomplete future observations. Threshold status for measured RTO/RPO compare exact elapsed against configured thresholds (equal within; greater breach). RPO independent of RTO evidence and vice versa; report measured/unknown/breach per objective, never omitted from enrolled population. Return one fixed local report after complete permitted inspection and checked elapsed arithmetic; no raw application payload, real observer IDs or service receipt.

One private cfg(test)-only child of crates/samueldb-observability/src/lib.rs under exact default-off rec-slo-f1 selected native library/unit invocation, relative path ../../../tests/integration/hardware_recovery.rs resolves to original tests/integration/hardware_recovery.rs. Preserve inline fixtures. No separate Cargo target, dependency or source relocation; no ordinary module or public reexport; verify future compiler unit graph and exact private path. Only same selected semantic role allowed, not feature-union; actual compile and Rust test NotRun.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [270-p020-recovery-slo-measurement.md](../../../docs/implementation/270-p020-recovery-slo-measurement.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [metrics.contract.md](metrics.contract.md) · [tracing.contract.md](tracing.contract.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [hardware_recovery.contract.md](../../../tests/integration/hardware_recovery.contract.md).

**REQ-AAA840EDF3507BD66614-R197-01.** REC-SLO-F1 facade MUST implement its exact local role without reconstructing unavailable recovery authority. REC-SLO-F1 unit graph MUST attach exact hardware-recovery synthetic evidence test only under its selected private target.

**TEST-AAA840EDF3507BD66614-R197-01 (NotRun; verifies REQ-AAA840EDF3507BD66614-R197-01).** RS-L01 selected complete fixture returns local report; no real observer/sink capability. Rust NotRun. RS-A01 exact private test path under rec-slo-f1 and absent ordinary/OBS0-SCALAR build; Rust NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** Owner approval of exact isolated REC-SLO-F1 local reducer and verification source. Real P010 accelerator/device parity, P019 signed/authenticated time-to-cut restore, actual P020 observer-clock/availability/SLO deployment qualification remain independent; Rust NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev233 — isolated registered synthetic source roles

**REQ-AAA840EDF3507BD66614-R233-01.** Default-off independent source cells with union refused, no_std and forbid unsafe. OBS0 typed route fixed scalar/slice input with projection after validation. REC-SLO-F1 independently compares caller requested scope/edition/current stop and preflights checked complete work bound, performs separate RPO/RTO reductions and rechecks stop before one fixed report. Exact unit-only child paths; no collector/export, dynamic allocation or hardware/clock evidence. Source selected only in independent scratch graph; ordinary workspace activation is held.

**TEST-AAA840EDF3507BD66614-R233-01 (NotRun in design; verifies REQ-AAA840EDF3507BD66614-R233-01).** Exercise matching selected local fixture and negative feature/custody controls; retain actual separate execution evidence. No hosted or production qualification.
