---
document_id: "SDB-DOC-C9A5C24BA3C288E5DC6B"
title: "Rust contract: crates/samueldb-observability/src/tracing.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-observability/src/tracing.rs"
contract_level: 4
design_path: "crates/samueldb-observability/src/tracing.contract.md"
implementation_path: "crates/samueldb-observability/src/tracing.rs"
parent_contract: "docs/implementation/crates/observability.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C9A5C24BA3C288E5DC6B-813FFB0E44","REQ-C9A5C24BA3C288E5DC6B-6D2BA34116","REQ-C9A5C24BA3C288E5DC6B-R154-01","REQ-C9A5C24BA3C288E5DC6B-R154-02","REQ-C9A5C24BA3C288E5DC6B-R193-01","REQ-C9A5C24BA3C288E5DC6B-R195-01","REQ-C9A5C24BA3C288E5DC6B-R196-01","REQ-C9A5C24BA3C288E5DC6B-R197-01"]
test_ids: ["TEST-C9A5C24BA3C288E5DC6B-A2E94225D0","TEST-C9A5C24BA3C288E5DC6B-8B424E012D","TEST-C9A5C24BA3C288E5DC6B-462CB555EF","TEST-C9A5C24BA3C288E5DC6B-R154-01","TEST-C9A5C24BA3C288E5DC6B-R154-02","TEST-C9A5C24BA3C288E5DC6B-R193-01","TEST-C9A5C24BA3C288E5DC6B-R195-01","TEST-C9A5C24BA3C288E5DC6B-R196-01","TEST-C9A5C24BA3C288E5DC6B-R197-01"]
referenced_requirement_ids: ["F26","F52","F74","P099"]
prior_document_sha256: "cd5c9c0360dc06e157d934f2460d20d5bb97672dde465dbf429198ab20f6dc8e"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3847b7ae2102526902a7502c146e32b7ae6900bc68be61c39e10872973fe95c4"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C9A5C24BA3C288E5DC6B-813FFB0E44","REQ-C9A5C24BA3C288E5DC6B-6D2BA34116"],"dependency":["TEST-C9A5C24BA3C288E5DC6B-462CB555EF"],"verification":["TEST-C9A5C24BA3C288E5DC6B-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-C9A5C24BA3C288E5DC6B-R154-01","test":"TEST-C9A5C24BA3C288E5DC6B-R154-01","status":"NotRun"},{"requirement":"REQ-C9A5C24BA3C288E5DC6B-R154-02","test":"TEST-C9A5C24BA3C288E5DC6B-R154-02","status":"NotRun"},{"requirement":"REQ-C9A5C24BA3C288E5DC6B-R193-01","test":"TEST-C9A5C24BA3C288E5DC6B-R193-01","status":"NotRun"},{"requirement":"REQ-C9A5C24BA3C288E5DC6B-R195-01","test":"TEST-C9A5C24BA3C288E5DC6B-R195-01","status":"NotRun"},{"requirement":"REQ-C9A5C24BA3C288E5DC6B-R196-01","test":"TEST-C9A5C24BA3C288E5DC6B-R196-01","status":"NotRun"},{"requirement":"REQ-C9A5C24BA3C288E5DC6B-R197-01","test":"TEST-C9A5C24BA3C288E5DC6B-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact span identity and redacted trace schema, collector qualification."}
r195_review: {"disposition":"OBS0-SCALAR scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["OBS0-SCALAR: D4 scoped; runtime NotRun"]
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"Owner approval of exact isolated REC-SLO-F1 local reducer and verification source. Real P010 accelerator/device parity, P019 signed/authenticated time-to-cut restore, actual P020 observer-clock/availability/SLO deployment qualification remain independent; Rust NotRun."}
---

# Rust contract: crates/samueldb-observability/src/tracing.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-observability/src/tracing.rs` · **Owner:** [observability authority](../../../docs/implementation/crates/observability.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F26](../../../docs/implementation/features/F26.md), [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped runtime/case evidence → bounded redacted diagnostic/typed output

This file operates inside the observability boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Filter labels/details, preserve terminal outcomes and resource safety, separate estimates and observed facts

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Suppress unauthorized details; no fabricated success

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Malformed or sensitive fixture cannot appear in emitted diagnostic; cap cardinality
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Portable archive and independently witnessed drills (R078)

Correlate outage onset and readiness on one admitted monotonic observer/boot identity or separately qualified clock alignment. Observer restart without continuity makes elapsed time unmeasurable, not zero or negative. Record scoped milestones without payloads.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M24-004](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m24-004).

Bind spans to locally minted scoped trace context only through approved propagation; unknown external IDs remain untrusted metadata or are dropped. Finish spans once with observed outcome class; canceled local wait over unresolved execution cannot emit a committed span status.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**CloseObservationSpan(span lease, local phase, optional verified owner outcome) → one projected completed span.** Check owned generation and one-time finish before publication. Complete the same span twice and only one result is eligible; a local cancel without validated owner termination cannot become abort evidence. Release span accounting even on sink suppression.

## Paired interface R090 · D12

[Integration rule D12](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d12) · [Counterpart](../../../crates/samueldb-observability/src/diagnostics.contract.md).

**D12 producer → Observability Diagnostics (crates/samueldb-observability/src/diagnostics.rs).** Export only projected span evidence with source and startup generation plus distinct wait-phase versus owner-result labels. Closing a timed-out client wait marks no owner decision. Dispose staged span detail after release or suppression.

## Implementation acceptance R095-OPS-19

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B19.** Close one bounded trace span twice with the same owned lease; one permitted event and one accounting release result. In disconnected-write fixture the client-wait span may report known local close, but authority outcome remains unresolved absent receipt. No trace emitter can mint a terminal write decision.

## End-to-end schedule R100-O05-1

[Implementation schedule O05](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o05) · [Step 2](../../../crates/samueldb-observability/src/redaction.contract.md#end-to-end-schedule-r100-o05-2) · [Step 3](../../../crates/samueldb-observability/src/diagnostics.contract.md#end-to-end-schedule-r100-o05-3). Documentary acceptance only; not executed.

**O05 · Observe.** Close one bounded span for local request wait; tag it by exact startup/trace generation and separate any independent checked owner disposition. Replaying span close produces no second event. Interrupted wait alone yields no transaction status; return span accounting once.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Trace sign-off.** Match actual trace publication and quota counters to the owned span generation. Duplicate close emits one permitted observation at most; canceling local wait with unresolved owner operation cannot mark authoritative abort. Independently record owner disposition when eligible, and verify release of span budget even if logging sink denies output.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Bind locally owned TraceId/span generation and permitted attributes before storing or publishing observations. Distinguish caller-wait completion from authority decision evidence; pass scoped trace only to an approved sink after redaction and current grant. Unknown trace source or revoked visibility cannot extend scope, and a sink/drop never decides a transaction.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Spans closed twice for the same owned generation are not separate owner operations; dispose duplicate completion without double charge. Local timeout closes wait-phase observation only when authority remains unresolved. Current sink permission required for any later permitted projection; do not rewrite trace outcome into a fabricated commit/abort or repeat underlying scoped request.

## Master clause reconciliation R117 M24-004

[Pinned master clause M24-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1142-L1142) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m24-004). Reviewed-partial; design only, runtime NotRun.

Keep trace context scoped to live approved propagation profile and distinguish local observation from owner decision in emitted terminal spans. A timing span may end successfully when receiving a refusal; do not infer data success from successful trace transport. A detached child cannot revive a canceled parent admission or propagate privileged metadata by keeping a trace ID.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Trace propagation and hosted exporter are optional, not a G1-V prerequisite or W1 authorization grant. Qualify current generation/arrival and destination projection with duplicate-close and unresolved-operation controls. In absence suppress traces rather than correlate private roots or infer owner outcome, and requalify exact propagation and redaction scope before external activation.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Scoped TraceId and completion evidence are descriptive over core/resource/error. Do not import client/server/transaction to infer owner state from transport spans or carry privilege across trace propagation. Missing current scope prevents emission; closing span or wait does not certify owner abort or completed effect.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Span lifecycle worksheet.** One valid projected span under generation G is closed twice, yielding at most one emitted completion and one release of accounting. Separate case cancels local wait while owner outcome unknown; independent owner witness and actual event must not imply abort. Preserve safe span/generation identity and counts; avoid adding token or scope-grant semantics to trace data.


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
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L1: Rust contract: crates/samueldb-observability/src/tracing.rs | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C9A5C24BA3C288E5DC6B-813FFB0E44 | 12 | requirement_group |
| REQ-C9A5C24BA3C288E5DC6B-6D2BA34116 | 17 | requirement_group |
| TEST-C9A5C24BA3C288E5DC6B-A2E94225D0 | 22 | evidence_group |
| TEST-C9A5C24BA3C288E5DC6B-8B424E012D | 61 | evidence_group |
| TEST-C9A5C24BA3C288E5DC6B-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/observability.md](../../../docs/implementation/crates/observability.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: **CloseObservationSpan(span lease, local phase, optional verified owner outcome) → one projected completed span.** Check owned generation and one-time finish before publication. Complete the same span twice and only one result is eligible; a local cancel without validated owner termination cannot become abort evidence. Release span accounting even on sink suppression. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Filter labels/details, preserve terminal outcomes and resource safety, separate estimates and observed facts; existing IDs REQ-C9A5C24BA3C288E5DC6B-813FFB0E44, REQ-C9A5C24BA3C288E5DC6B-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: **Dependency/authority guard:** Scoped TraceId and completion evidence are descriptive over core/resource/error. Do not import client/server/transaction to infer owner state from transport spans or carry privilege across trace propagation. Missing current scope prevents emission; closing span or wait does not certify owner abort or completed effect.; existing IDs TEST-C9A5C24BA3C288E5DC6B-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: **Failure decisions:** Spans closed twice for the same owned generation are not separate owner operations; dispose duplicate completion without double charge. Local timeout closes wait-phase observation only when authority remains unresolved. Current sink permission required for any later permitted projection; do not rewrite trace outcome into a fabricated commit/abort or repeat underlying scoped request. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: **Span lifecycle worksheet.** One valid projected span under generation G is closed twice, yielding at most one emitted completion and one release of accounting. Separate case cancels local wait while owner outcome unknown; independent owner witness and actual event must not imply abort. Preserve safe span/generation identity and counts; avoid adding token or scope-grant semantics to trace data.; existing IDs TEST-C9A5C24BA3C288E5DC6B-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C9A5C24BA3C288E5DC6B-813FFB0E44, REQ-C9A5C24BA3C288E5DC6B-6D2BA34116 and existing verification identifiers TEST-C9A5C24BA3C288E5DC6B-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Allowed scoped TraceId, span evidence and owner completion facts → descriptive trace. Design boundary, not a verified Rust API.

Controlling and related design paths: [observability.md](../../../docs/implementation/crates/observability.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [F26.md](../../../docs/implementation/features/F26.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../../docs/implementation/414-r083-master-clause-contract-audit.md).

### Normative behaviour and paired acceptance

**REQ-C9A5C24BA3C288E5DC6B-R154-01.** MUST not infer terminal state or privileges from span completion

**TEST-C9A5C24BA3C288E5DC6B-R154-01 (NotRun; verifies REQ-C9A5C24BA3C288E5DC6B-R154-01).** Transport span closes successfully while owner terminal unknown; trace marks transport done, never durable commit or authorization grant. (NotRun).

**REQ-C9A5C24BA3C288E5DC6B-R154-02.** MUST deduplicate close evidence and validate generation before export

**TEST-C9A5C24BA3C288E5DC6B-R154-02 (NotRun; verifies REQ-C9A5C24BA3C288E5DC6B-R154-02).** Duplicate close for span S at generation g2 counts once; stale g1 close cannot terminate g2 or release unrelated borrower. (NotRun).

### Applicability and remaining decisions

Later trace propagation/export. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Bind span identity to one authorized operation observation and generation. Close is an idempotent observation rather than commit; a stale close for prior span generation cannot close a reused name or new span. Export only approved structural fields, never private payload on delivery error.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [logging.contract.md](logging.contract.md) · [redaction.contract.md](redaction.contract.md).

**REQ-C9A5C24BA3C288E5DC6B-R193-01.** Span completion cannot manufacture business outcome or close another generation.

**TEST-C9A5C24BA3C288E5DC6B-R193-01 (NotRun; verifies REQ-C9A5C24BA3C288E5DC6B-R193-01).** Same display span name reused after old span closes; late duplicate close from old generation affects neither new span nor transaction outcome, and is not exported twice.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact span identity and redacted trace schema, collector qualification..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### OBS0-SCALAR selected local contract

Own synthetic span close observation {generation,id,close:bool,eligible:bool}. Given expected generation and immutable slice, precheck work n+n(n-1)/2, count first eligible close for exact generation,id; ignore other opens or suppressed records, reject mismatching eligible generation. Return close count only, no span IDs or business outcomes. No real span lifecycle or sink.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [298-p070-observability-redaction-and-counters.md](../../../docs/implementation/298-p070-observability-redaction-and-counters.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [metrics.contract.md](metrics.contract.md) · [redaction.contract.md](redaction.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [health.contract.md](health.contract.md) · [logging.contract.md](logging.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-C9A5C24BA3C288E5DC6B-R195-01.** A duplicate/stale close MUST NOT close/count a newer span or claim transaction state.

**TEST-C9A5C24BA3C288E5DC6B-R195-01 (NotRun; verifies REQ-C9A5C24BA3C288E5DC6B-R195-01).** Eligible G7 close1 twice and open2 ⇒ count1; stale eligible G6 close1 refuses; excluded old close cannot alter output.

**Design handoff disposition:** OBS0-SCALAR scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-observability/src/tracing.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): OBS0-SCALAR. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C9A5C24BA3C288E5DC6B-R196-01.** Preserve exact approved role crates/samueldb-observability/src/tracing.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C9A5C24BA3C288E5DC6B-R196-01 (NotRun; verifies REQ-C9A5C24BA3C288E5DC6B-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-observability/src/tracing.contract.md membership and scope OBS0-SCALAR with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

REC-SLO-F1 tracing contract. Own exact contiguous health-interval first qualifying run RTO and unknown/breach logic; no wall-clock restore-time authority.

REC-SLO-F1, default-off rec-slo-f1 selector, independent of OBS0-SCALAR. Exact existing Observability lib.rs,metrics.rs,tracing.rs only; zero normal/dev/build/external/proc-macro edges, existing native x86_64-unknown-linux-gnu edition2021/Rust1.97.1/resolver2 library, no extra target. Pure synthetic fixture timing evidence, no clock acquisition, provider, real fault injection, restore, actual hardware comparison or service guarantee. Caller owns complete immutable admitted slices and preheld fixed output/checked work; no dynamic allocation or hidden grant. Every record binds same exact fixture drill/authority/source/clock-incarnation (opaque fixture IDs), same explicit monotonic tick unit, expected ordered independent ack and service observation rosters, fault onset F, completed verified clock continuity through observed horizon H, configured stability duration W≥1 and RPO/RTO threshold ticks. Actual record observations are separately supplied synthetic evidence; reducer validates identities/coverage/timestamps, does not authenticate or invent them. Validate requested scope/edition/current stop before bounded inspection; checked read/work budget includes each slot and exact identity comparison. No negative elapsed time, no overflow or wrap (u64 ticks are finite synthetic clock coordinate, not temporal semantic cap). Comparison of independently listed expected ack IDs and actual observed restored membership by exact IDs; duplicate expected IDs invalid, exact identical replay no-op only with complete original same-epoch body, conflicting duplicate invalid. Acknowledgment timestamp in same clock ≤F. Missing restored status must be independently proved absent under complete sealed restored inventory, not omission from incomplete scan. For complete confirmed ledger and inventory, lost count = number of expected acknowledged operations proved absent (including interior holes); RPO = F minus earliest lost timestamp, or zero if no lost acknowledgments. Return separate per-objective states Measured(count,elapsed) or Unmeasurable; incomplete/foreign/malformed evidence cannot yield numeric success. Do not derive real recovery authority.

RTO uses complete expected contiguous observation schedule of exact non-overlapping half-open time intervals [start,end), F≤start<end≤H, monotonic one clock. Each independently supplied synthetic interval class Healthy only when authorized read AND authorized write successful with same required guarantees throughout that entire interval; Failed or Unknown otherwise, no interpolation from point probes or process restart. A fully proved first complete healthy run of consecutive intervals starting at S≥F and spanning at least W ticks from S yields RTO=S−F; any Failed interval breaks streak. Unknown/missing/gap or foreign monitor evidence prevents certifying first RTO; if an earlier unknown could conceal qualifying run, do not select later measured time—return Unmeasurable. Complete evidence without qualifying run before registered horizon can establish no measured recovery; separate confirmed threshold breach iff continuous complete known evidence rules out a qualifying start by deadline and coverage through deadline+W (checked add, no wrap). Exact interval roster and terminal end prove complete observation; no deadline conclusion from incomplete future observations. Threshold status for measured RTO/RPO compare exact elapsed against configured thresholds (equal within; greater breach). RPO independent of RTO evidence and vice versa; report measured/unknown/breach per objective, never omitted from enrolled population. Return one fixed local report after complete permitted inspection and checked elapsed arithmetic; no raw application payload, real observer IDs or service receipt.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [270-p020-recovery-slo-measurement.md](../../../docs/implementation/270-p020-recovery-slo-measurement.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [metrics.contract.md](metrics.contract.md) · [tracing.contract.md](tracing.contract.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-C9A5C24BA3C288E5DC6B-R197-01.** REC-SLO-F1 tracing MUST implement its exact local role without reconstructing unavailable recovery authority.

**TEST-C9A5C24BA3C288E5DC6B-R197-01 (NotRun; verifies REQ-C9A5C24BA3C288E5DC6B-R197-01).** RS-T01 F100, first fully healthy run 112..117 stability5 gives RTO12, earlier Unknown inhibits certification. Rust NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** Owner approval of exact isolated REC-SLO-F1 local reducer and verification source. Real P010 accelerator/device parity, P019 signed/authenticated time-to-cut restore, actual P020 observer-clock/availability/SLO deployment qualification remain independent; Rust NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev233 — isolated registered synthetic source roles

**REQ-C9A5C24BA3C288E5DC6B-R233-01.** OBS0 preflight checked triangular work, exact generation and eligible close identity only. REC-SLO-F1 exact scope/edition ordered complete interval roster; contiguous half-open intervals, measured first stable read+write same-guarantees run only if optimistic unknown coverage cannot conceal earlier run. Known failed evidence through checked deadline+stability proves breach without elapsed result. No real span, clock or recovery. Source selected only in independent scratch graph; ordinary workspace activation is held.

**TEST-C9A5C24BA3C288E5DC6B-R233-01 (NotRun in design; verifies REQ-C9A5C24BA3C288E5DC6B-R233-01).** Exercise matching selected local fixture and negative feature/custody controls; retain actual separate execution evidence. No hosted or production qualification.
