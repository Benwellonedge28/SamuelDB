---
document_id: "SDB-DOC-1D1BD59F1989C9BD0350"
title: "Rust contract: crates/samueldb-observability/src/metrics.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-observability/src/metrics.rs"
contract_level: 4
design_path: "crates/samueldb-observability/src/metrics.contract.md"
implementation_path: "crates/samueldb-observability/src/metrics.rs"
parent_contract: "docs/implementation/crates/observability.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1D1BD59F1989C9BD0350-C6867AC191","REQ-1D1BD59F1989C9BD0350-7DB322AFFE","REQ-1D1BD59F1989C9BD0350-R154-01","REQ-1D1BD59F1989C9BD0350-R154-02"]
test_ids: ["TEST-1D1BD59F1989C9BD0350-1190F25CA0","TEST-1D1BD59F1989C9BD0350-1865E8E7DD","TEST-1D1BD59F1989C9BD0350-D7459C4D65","TEST-1D1BD59F1989C9BD0350-R154-01","TEST-1D1BD59F1989C9BD0350-R154-02"]
referenced_requirement_ids: ["F26","F52","F74","P020","P070","P099"]
prior_document_sha256: "2d4c18c1f4158d2c7e26ad4074ddaf84e1dd1341e2899cdc6bdc362a08ea95db"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "22ea18cbb5f781135895f04095beb0e68d99af728d9e971003317da71e08211c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1D1BD59F1989C9BD0350-C6867AC191","REQ-1D1BD59F1989C9BD0350-7DB322AFFE"],"dependency":["TEST-1D1BD59F1989C9BD0350-D7459C4D65"],"verification":["TEST-1D1BD59F1989C9BD0350-D7459C4D65"]}}
paired_requirement_tests: [{"requirement":"REQ-1D1BD59F1989C9BD0350-R154-01","test":"TEST-1D1BD59F1989C9BD0350-R154-01","status":"NotRun"},{"requirement":"REQ-1D1BD59F1989C9BD0350-R154-02","test":"TEST-1D1BD59F1989C9BD0350-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-observability/src/metrics.rs

**Revision 045 P070:** [Candidate refinement](../../../docs/implementation/298-p070-observability-redaction-and-counters.md). Existing authority remains controlling.

**Revision 045 P020:** [Candidate refinement](../../../docs/implementation/270-p020-recovery-slo-measurement.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-observability/src/metrics.rs` · **Owner:** [observability authority](../../../docs/implementation/crates/observability.md) · **Origin:** Pinned blueprint.  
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

Deduplicate probe samples by drill, scenario, attempt, probe ordinal and observer-clock incarnation. Exact replay no-op; conflicting replay invalidates measurement. Keep enrolled, verified, unmeasurable and breach counts separate; timeouts cannot drop from denominator.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M24-011](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m24-011), [M24-012](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m24-012).

Use bounded approved dimensions for index and error counters, distinguishing index ineligibility from provider failure and input rejection from unknown decision. Reconcile deltas within one emitter generation. Restarting a producer creates a reset boundary, not a negative error count or false improved hit rate.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**MergeDelta(source, generation, sequence, bounded projected counters) → updated sample or ignored/rejected evidence.** Check schema, monotonic evidence and limits before aggregate publication. An exact repeated emitter sequence contributes zero extra counts; conflicting same sequence or unknown dimension never partially contributes to a published sample.

## Paired interface R089 · O10

[Integration rule O10](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o10) · [Counterpart](../../../crates/samueldb-cli/src/commands/diagnostics.contract.md).

**O10 producer → CLI Diagnostics (crates/samueldb-cli/src/commands/diagnostics.rs).** Provide typed metric observations with emitter generation and reset/sequence evidence, never interpreted cross-snapshot trends. Same-generation compatible samples can support a delta; missing predecessor/exited emitter returns unavailable evidence. Release sample reservation after handoff.

## Implementation acceptance R094-OPS-16

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OBS-A01.** Merge sample generation G with sequence 1, safe increment 2, then identical replay and an unequal same-sequence sample. Published count grows by exactly 2 once; conflict does not contribute a prefix. Changing to generation H requires reset evidence, not negative delta. No engine receipt or resource grant minted by merge.

## End-to-end schedule R101-O05-2

[Implementation schedule O05](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o05) · [Step 1](../../../crates/samueldb-observability/src/logging.contract.md#end-to-end-schedule-r101-o05-1) · [Step 3](../../../crates/samueldb-cli/src/commands/diagnostics.contract.md#end-to-end-schedule-r101-o05-3). Documentary acceptance only; not executed.

**O05 · Count bounded population.** Admit catalogued safe dimensions with emitter generation and sequence, accepting repeat evidence only as duplicate. Replayed event contributes zero additional increments; same sequence changed values refuses and leaves counters unchanged. Drop sample allocations independently of local user effects.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Metric signoff.** Measure emitter generation, sequence and actual projected accumulator outcome separately from engine decisions. Run same projected sample twice then same sequence with unequal safe content; compare independent expected deltas of +2, zero and zero. Counter disputes cannot influence authoritative transaction disposition and excess staging reservations return.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Resolve authorized MetricKey, projected dimensions and source generation before merging monotone observations into bounded counters. Provide only qualified metrics to diagnostics/sinks and keep reset evidence distinct from decreases. Unsupported label/unknown source refuses or drops observation under profile; no hidden cardinality or synthetic successful transaction evidence.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Identical replay for one emitter sequence adds no delta; conflicting reuse rejects entire disputed contribution and frees bounded sample staging. A restarted emitter has distinct generation/reset evidence, not inferred negative count. Only a newly valid projected sample can merge; no metric or exporter retry modifies authoritative user outcomes.

## Master clause reconciliation R117 M24-003

[Pinned master clause M24-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1141-L1141) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m24-003). Reviewed-partial; design only, runtime NotRun.

Attach instrument owner, semantic kind and declared unit to every approved MetricKey. Merge counters only within comparable source generation and compatible unit, preserving absence distinct from an observed zero; gauges and counters must not share merge or reset semantics. Unknown optional instrument remains unavailable rather than falling back to free-form labels, source identifiers or unsafe export.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** G1-V requires resource/effect evidence for qualification, not hosted metric export. Monitoring adapter needs independent approved label/error/dedup generation and egress tests, including private cardinality suppression. Absent qualification keep external collection unavailable, leaving internal controlled evidence separate. Requalify on source, projection or sink changes rather than widening data scope.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Observability receives scoped typed metrics through allowed core/resource/error evidence boundaries; no new transaction, storage, registry or security internals for raw reconstruction or provider activation. Unsupported observation owner or generation leaves metric unavailable/noncomparable; a counter cannot mint committed results, control writes or establish authoritative readiness.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Telemetry accounting worksheet.** Give projected emitter generation G sequence 1 with +2 then exact replay and conflicting same sequence +3. Independent counter oracle expects +2 once, then no additional increments. New generation H yields reset/availability metadata, not negative fictitious effects. Retain emitter/profile and merged/public views separately from actual engine effect count; no direct raw labels.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R127 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R111 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R085 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L77: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R124 | Review section |
| Observability | L1: Rust contract: crates/samueldb-observability/src/metrics.rs | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1D1BD59F1989C9BD0350-C6867AC191 | 16 | requirement_group |
| REQ-1D1BD59F1989C9BD0350-7DB322AFFE | 21 | requirement_group |
| TEST-1D1BD59F1989C9BD0350-1190F25CA0 | 26 | evidence_group |
| TEST-1D1BD59F1989C9BD0350-1865E8E7DD | 65 | evidence_group |
| TEST-1D1BD59F1989C9BD0350-D7459C4D65 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/observability.md](../../../docs/implementation/crates/observability.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R085; L46: **MergeDelta(source, generation, sequence, bounded projected counters) → updated sample or ignored/rejected evidence.** Check schema, monotonic evidence and limits before aggregate publication. An exact repeated emitter sequence contributes zero extra counts; conflicting same sequence or unknown dimension never partially contributes to a published sample. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Filter labels/details, preserve terminal outcomes and resource safety, separate estimates and observed facts; existing IDs REQ-1D1BD59F1989C9BD0350-C6867AC191, REQ-1D1BD59F1989C9BD0350-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R127; L100: **Dependency/authority guard:** Observability receives scoped typed metrics through allowed core/resource/error evidence boundaries; no new transaction, storage, registry or security internals for raw reconstruction or provider activation. Unsupported observation owner or generation leaves metric unavailable/noncomparable; a counter cannot mint committed results, control writes or establish authoritative readiness.; existing IDs TEST-1D1BD59F1989C9BD0350-D7459C4D65 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R114; L82: **Failure decisions:** Identical replay for one emitter sequence adds no delta; conflicting reuse rejects entire disputed contribution and frees bounded sample staging. A restarted emitter has distinct generation/reset evidence, not inferred negative count. Only a newly valid projected sample can merge; no metric or exporter retry modifies authoritative user outcomes. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R133; L106: **Telemetry accounting worksheet.** Give projected emitter generation G sequence 1 with +2 then exact replay and conflicting same sequence +3. Independent counter oracle expects +2 once, then no additional increments. New generation H yields reset/availability metadata, not negative fictitious effects. Retain emitter/profile and merged/public views separately from actual engine effect count; no direct raw labels.; existing IDs TEST-1D1BD59F1989C9BD0350-D7459C4D65 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1D1BD59F1989C9BD0350-C6867AC191, REQ-1D1BD59F1989C9BD0350-7DB322AFFE and existing verification identifiers TEST-1D1BD59F1989C9BD0350-D7459C4D65 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped typed measurements, generation and approved label policy → bounded metric evidence. Design boundary, not a verified Rust API.

Controlling and related design paths: [observability.md](../../../docs/implementation/crates/observability.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [298-p070-observability-redaction-and-counters.md](../../../docs/implementation/298-p070-observability-redaction-and-counters.md) · [270-p020-recovery-slo-measurement.md](../../../docs/implementation/270-p020-recovery-slo-measurement.md) · [F26.md](../../../docs/implementation/features/F26.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md).

### Normative behaviour and paired acceptance

**REQ-1D1BD59F1989C9BD0350-R154-01.** MUST bind metric units/generation and distinguish measured zero from missing

**TEST-1D1BD59F1989C9BD0350-R154-01 (NotRun; verifies REQ-1D1BD59F1989C9BD0350-R154-01).** Gauge sample 0 bytes at g5 distinct from unavailable next sample; g6 counter reset must not become negative usage or a recovered value without evidence. (NotRun).

**REQ-1D1BD59F1989C9BD0350-R154-02.** MUST prevent sensitive/high-cardinality labels from escaping allowed projection

**TEST-1D1BD59F1989C9BD0350-R154-02 (NotRun; verifies REQ-1D1BD59F1989C9BD0350-R154-02).** A workload has 1000 private query strings, policy allows operation class only; bound labels and never export strings or count hidden groups as authorized. (NotRun).

### Applicability and remaining decisions

G1-V local qualification evidence distinct from hosted export. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
