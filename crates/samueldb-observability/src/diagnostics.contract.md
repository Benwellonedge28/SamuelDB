---
document_id: "SDB-DOC-E18A8626802B75B289F1"
title: "Rust contract: crates/samueldb-observability/src/diagnostics.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-observability/src/diagnostics.rs"
contract_level: 4
design_path: "crates/samueldb-observability/src/diagnostics.contract.md"
implementation_path: "crates/samueldb-observability/src/diagnostics.rs"
parent_contract: "docs/implementation/crates/observability.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E18A8626802B75B289F1-813FFB0E44","REQ-E18A8626802B75B289F1-6D2BA34116","REQ-E18A8626802B75B289F1-R154-01","REQ-E18A8626802B75B289F1-R154-02","REQ-E18A8626802B75B289F1-R193-01","REQ-E18A8626802B75B289F1-R195-01","REQ-E18A8626802B75B289F1-R196-01"]
test_ids: ["TEST-E18A8626802B75B289F1-A2E94225D0","TEST-E18A8626802B75B289F1-1559B87472","TEST-E18A8626802B75B289F1-462CB555EF","TEST-E18A8626802B75B289F1-R154-01","TEST-E18A8626802B75B289F1-R154-02","TEST-E18A8626802B75B289F1-R193-01","TEST-E18A8626802B75B289F1-R195-01","TEST-E18A8626802B75B289F1-R196-01"]
referenced_requirement_ids: ["F26","F52","F74","P099"]
prior_document_sha256: "df454602b2c6fffe2724fe867eae0d99640cf25988217dc7c32b984bd0f7c45e"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "de4f44e3353440b1ec4b6d83b3724321aacb9f5b47efb2203e039ca39d1a20eb"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E18A8626802B75B289F1-813FFB0E44","REQ-E18A8626802B75B289F1-6D2BA34116"],"dependency":["TEST-E18A8626802B75B289F1-462CB555EF"],"verification":["TEST-E18A8626802B75B289F1-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-E18A8626802B75B289F1-R154-01","test":"TEST-E18A8626802B75B289F1-R154-01","status":"NotRun"},{"requirement":"REQ-E18A8626802B75B289F1-R154-02","test":"TEST-E18A8626802B75B289F1-R154-02","status":"NotRun"},{"requirement":"REQ-E18A8626802B75B289F1-R193-01","test":"TEST-E18A8626802B75B289F1-R193-01","status":"NotRun"},{"requirement":"REQ-E18A8626802B75B289F1-R195-01","test":"TEST-E18A8626802B75B289F1-R195-01","status":"NotRun"},{"requirement":"REQ-E18A8626802B75B289F1-R196-01","test":"TEST-E18A8626802B75B289F1-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact allowed fields and documented output/cardinality policy."}
r195_review: {"disposition":"OBS0-SCALAR scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["OBS0-SCALAR: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-observability/src/diagnostics.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-observability/src/diagnostics.rs` · **Owner:** [observability authority](../../../docs/implementation/crates/observability.md) · **Origin:** Pinned blueprint.  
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

## Comparable adaptive trials and bounded decisions (R079)

A diagnostic trial summary names scenario/class and independently verified comparison status without raw parameters, table identifiers, or unauthorized key-frequency details. Unmeasured and refused remain distinct from measured-out-of-policy; do not hide timeouts to improve score.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M24-005](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m24-005).

Present estimated operator rows separately from measured operator rows, with a sampling/cut marker. Query stopped after one stage must label unentered stages unavailable, not measured zero. Gate exact counts on the owning output policy; profiling cannot bypass row visibility.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ClassifyObservationCoverage(required source set, captured observations, scoped labels) → report with unavailable or independently sampled fields.** Stabilize capture provenance before exact projection. A stopped query's unused operator has no measured count even when estimate is zero. Dispose sample buffers if projection policy changes before release.

## Paired interface R090 · D12

[Integration rule D12](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d12) · [Counterpart](../../../crates/samueldb-observability/src/tracing.contract.md).

**D12 consumer ← Observability Tracing (crates/samueldb-observability/src/tracing.rs).** Accept span observations only under requested projection and display comparisons with explicit capture boundaries. Complete spans of a single matching generation can support measured timing; measuring a partial trace cannot imply the unobserved operation completed or failed. Release evidence pins even if formatting is canceled.

## Implementation acceptance R097-OPS-15

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D15.** Observe an executed stage with measured zero and an unentered stage with no observation under a bounded diagnostic request. Preserve zero versus unavailable; a sample from a prior startup cannot fill the latter with estimated data. Release sample leases even when coherent diagnostic projection is refused.

## End-to-end schedule R100-O05-3

[Implementation schedule O05](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o05) · [Step 1](../../../crates/samueldb-observability/src/tracing.contract.md#end-to-end-schedule-r100-o05-1) · [Step 2](../../../crates/samueldb-observability/src/redaction.contract.md#end-to-end-schedule-r100-o05-2). Documentary acceptance only; not executed.

**O05 · Report only projected observations.** Assemble named diagnostic from same-cut visible evidence where available, distinguishing unobserved stage from measured zero. Mixing distinct generations cannot imply complete coverage. Outgoing diagnostics never reconstruct private span attributes or owner disposition; dispose all diagnostic sample refs on sink failure.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Observation coverage sign-off.** Compare owner-labeled metric/trace generation and stage evidence independently with diagnostic representation. Measured zero and unobserved stage remain distinct; mixed generations cannot certify a complete sample or imply an owner outcome. Verify scoped formatting, no raw attribute reconstruction and resource retirement even on sink interruption.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Gather bounded scoped DiagnosticSnapshot facts from their respective owners; retain per-field generation and measured-versus-estimated marks before redaction and safe presentation. Missing source observation remains unavailable, not inferred zero, mixed-cut proof or reconstructed authority. Diagnostics cannot dispatch target operations or certify readiness.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Missing or mixed-generation observations cannot be a single-cut report; keep observed values distinct from unavailable fields with permitted scope. If scope changes or sink closes before publication, dispose report buffers and references without leaking prior projection or altering measured owner outcomes. Retry requires new authorized evidence projection, not reusing cached private captures.

## Master clause reconciliation R118 M24-014

[Pinned master clause M24-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1152-L1152) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m24-014). Reviewed-partial; design only, runtime NotRun.

A diagnostic report claiming coherent snapshot shall name bounded source set and common cut evidence, and otherwise label per-source observations as independently timed. Missing measurements cannot be fabricated as zero or estimated exact. Scope checks remain live before publication, including for apparently harmless aggregates or count metadata. A report does not constitute authority to fix the system.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Independent scoped diagnostics are optional external projection even when G1-V lifecycle accounting is required. Verify owner-gathered observation generations, measured/unavailable distinction and privacy-safe output before advertising scoped diagnostics. Without current evidence show unavailable/refuse, not coherent snapshots fabricated from mixed data or hidden debug disclosure.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Diagnostics use allowed core/resource/error inputs and owner-projected observations. No direct security, transaction, WAL or storage debug imports to build a richer report than evidence scope. Mixed generations or denied fields are unavailable/omitted; diagnostics cannot remarshal hidden facts, run mutation to sample it, or claim independent decision authority.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Mixed observation worksheet.** One measured zero comes from current actual operator, another source unknown, and separate sample from predecessor generation. Independent expected report preserves zero vs unknown and cannot label older sample as coherent. Verify owner status and scoped sink bytes separately, with bounded sample refs returned on either negative or dropped report.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L1: Rust contract: crates/samueldb-observability/src/diagnostics.rs | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E18A8626802B75B289F1-813FFB0E44 | 12 | requirement_group |
| REQ-E18A8626802B75B289F1-6D2BA34116 | 17 | requirement_group |
| TEST-E18A8626802B75B289F1-A2E94225D0 | 22 | evidence_group |
| TEST-E18A8626802B75B289F1-1559B87472 | 61 | evidence_group |
| TEST-E18A8626802B75B289F1-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/observability.md](../../../docs/implementation/crates/observability.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: **ClassifyObservationCoverage(required source set, captured observations, scoped labels) → report with unavailable or independently sampled fields.** Stabilize capture provenance before exact projection. A stopped query's unused operator has no measured count even when estimate is zero. Dispose sample buffers if projection policy changes before release. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Filter labels/details, preserve terminal outcomes and resource safety, separate estimates and observed facts; existing IDs REQ-E18A8626802B75B289F1-813FFB0E44, REQ-E18A8626802B75B289F1-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R128; L96: **Dependency guard:** Diagnostics use allowed core/resource/error inputs and owner-projected observations. No direct security, transaction, WAL or storage debug imports to build a richer report than evidence scope. Mixed generations or denied fields are unavailable/omitted; diagnostics cannot remarshal hidden facts, run mutation to sample it, or claim independent decision authority.; existing IDs TEST-E18A8626802B75B289F1-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: **Failure decisions:** Missing or mixed-generation observations cannot be a single-cut report; keep observed values distinct from unavailable fields with permitted scope. If scope changes or sink closes before publication, dispose report buffers and references without leaking prior projection or altering measured owner outcomes. Retry requires new authorized evidence projection, not reusing cached private captures. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: **Mixed observation worksheet.** One measured zero comes from current actual operator, another source unknown, and separate sample from predecessor generation. Independent expected report preserves zero vs unknown and cannot label older sample as coherent. Verify owner status and scoped sink bytes separately, with bounded sample refs returned on either negative or dropped report.; existing IDs TEST-E18A8626802B75B289F1-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E18A8626802B75B289F1-813FFB0E44, REQ-E18A8626802B75B289F1-6D2BA34116 and existing verification identifiers TEST-E18A8626802B75B289F1-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Owner-projected scoped facts and current generation → bounded redacted diagnostic. Design boundary, not a verified Rust API.

Controlling and related design paths: [observability.md](../../../docs/implementation/crates/observability.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [F26.md](../../../docs/implementation/features/F26.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../../docs/implementation/414-r083-master-clause-contract-audit.md).

### Normative behaviour and paired acceptance

**REQ-E18A8626802B75B289F1-R154-01.** MUST retain outcome evidence and distinguish unavailable from observed result

**TEST-E18A8626802B75B289F1-R154-01 (NotRun; verifies REQ-E18A8626802B75B289F1-R154-01).** Recovery generation g4 has UnknownOutcome; diagnostic may say unknown, never "committed" from request arrival. (NotRun).

**REQ-E18A8626802B75B289F1-R154-02.** MUST apply authorized field/cardinality boundary before emission

**TEST-E18A8626802B75B289F1-R154-02 (NotRun; verifies REQ-E18A8626802B75B289F1-R154-02).** Sensitive label account-private denied; malformed and 10,000 distinct values under smaller configured budget cannot leak field names or expand output; withhold or bounded redaction. (NotRun).

### Applicability and remaining decisions

Optional diagnostics external projection. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Construct diagnostics from admitted observation record and owner outcome as independently typed inputs; unavailable signal stays unavailable, not measured zero. Apply redaction before computing displayed counts or labels; local output interruption leaves recorded owner state unchanged.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [redaction.contract.md](redaction.contract.md) · [logging.contract.md](logging.contract.md).

**REQ-E18A8626802B75B289F1-R193-01.** Diagnostic empty field and inaccessible/unobserved field must not collapse.

**TEST-E18A8626802B75B289F1-R193-01 (NotRun; verifies REQ-E18A8626802B75B289F1-R193-01).** A failed owner operation has no latency sample after cancellation; display failure with latency unavailable, neither zero nor guessed success, and log projection drops restricted identifiers.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact allowed fields and documented output/cardinality policy..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### OBS0-SCALAR selected local contract

Own local typed DiagnosticObservation {terminal: Unknown|Committed|Aborted|Cancelled|Unresolved, latency: Option<u64>, delivery: Unknown|Complete|Failed}; copy only fixed approved fields under projection. Latency is externally supplied monotonic delta observation, never measured by fixture. Missing remains None; committed and delivery failed distinct. No raw diagnostics text or provider lookup.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [298-p070-observability-redaction-and-counters.md](../../../docs/implementation/298-p070-observability-redaction-and-counters.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [metrics.contract.md](metrics.contract.md) · [redaction.contract.md](redaction.contract.md) · [health.contract.md](health.contract.md) · [logging.contract.md](logging.contract.md) · [tracing.contract.md](tracing.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-E18A8626802B75B289F1-R195-01.** Diagnostics MUST preserve each observation dimension and avoid synthetic terminal outcome.

**TEST-E18A8626802B75B289F1-R195-01 (NotRun; verifies REQ-E18A8626802B75B289F1-R195-01).** Committed + latency None + delivery Failed remains exact triple; compare latency Some(0), not same as None. Redacted projection omits all rather than replacing with zero.

**Design handoff disposition:** OBS0-SCALAR scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-observability/src/diagnostics.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): OBS0-SCALAR. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [observability.md](../../../docs/implementation/crates/observability.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E18A8626802B75B289F1-R196-01.** Preserve exact approved role crates/samueldb-observability/src/diagnostics.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-E18A8626802B75B289F1-R196-01 (NotRun; verifies REQ-E18A8626802B75B289F1-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-observability/src/diagnostics.contract.md membership and scope OBS0-SCALAR with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev233 — isolated registered synthetic source roles

**REQ-E18A8626802B75B289F1-R233-01.** Preserve fixed independently supplied Terminal, latency Option<u64> and Delivery with no raw text. The facade validates work before copying, no live observation. Source selected only in independent scratch graph; ordinary workspace activation is held.

**TEST-E18A8626802B75B289F1-R233-01 (NotRun in design; verifies REQ-E18A8626802B75B289F1-R233-01).** Exercise matching selected local fixture and negative feature/custody controls; retain actual separate execution evidence. No hosted or production qualification.
