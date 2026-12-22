---
document_id: "SDB-DOC-C9A5C24BA3C288E5DC6B"
title: "Rust contract: crates/samueldb-observability/src/tracing.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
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
requirement_ids: ["REQ-C9A5C24BA3C288E5DC6B-813FFB0E44","REQ-C9A5C24BA3C288E5DC6B-6D2BA34116","REQ-C9A5C24BA3C288E5DC6B-R154-01","REQ-C9A5C24BA3C288E5DC6B-R154-02"]
test_ids: ["TEST-C9A5C24BA3C288E5DC6B-A2E94225D0","TEST-C9A5C24BA3C288E5DC6B-8B424E012D","TEST-C9A5C24BA3C288E5DC6B-462CB555EF","TEST-C9A5C24BA3C288E5DC6B-R154-01","TEST-C9A5C24BA3C288E5DC6B-R154-02"]
referenced_requirement_ids: ["F26","F52","F74","P099"]
prior_document_sha256: "cd5c9c0360dc06e157d934f2460d20d5bb97672dde465dbf429198ab20f6dc8e"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4ba07dad05be0ef7860113b08cee5345670a899b76d2892a8b2afb7b189d7b59"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C9A5C24BA3C288E5DC6B-813FFB0E44","REQ-C9A5C24BA3C288E5DC6B-6D2BA34116"],"dependency":["TEST-C9A5C24BA3C288E5DC6B-462CB555EF"],"verification":["TEST-C9A5C24BA3C288E5DC6B-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-C9A5C24BA3C288E5DC6B-R154-01","test":"TEST-C9A5C24BA3C288E5DC6B-R154-01","status":"NotRun"},{"requirement":"REQ-C9A5C24BA3C288E5DC6B-R154-02","test":"TEST-C9A5C24BA3C288E5DC6B-R154-02","status":"NotRun"}]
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
