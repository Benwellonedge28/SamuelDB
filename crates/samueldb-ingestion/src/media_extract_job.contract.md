---
document_id: "SDB-DOC-C224044112F4526E7734"
title: "Contract: crates/samueldb-ingestion/src/media_extract_job.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-ingestion/src/media_extract_job.rs"
contract_level: 4
design_path: "crates/samueldb-ingestion/src/media_extract_job.contract.md"
implementation_path: "crates/samueldb-ingestion/src/media_extract_job.rs"
parent_contract: "docs/implementation/crates/ingestion.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C224044112F4526E7734-R154-01","REQ-C224044112F4526E7734-R154-02","REQ-C224044112F4526E7734-R165-01","REQ-C224044112F4526E7734-R193-01","REQ-C224044112F4526E7734-R196-01","REQ-C224044112F4526E7734-R197-01"]
test_ids: ["TEST-C224044112F4526E7734-8280448FF8","TEST-C224044112F4526E7734-6E05B205D0","TEST-C224044112F4526E7734-R154-01","TEST-C224044112F4526E7734-R154-02","TEST-C224044112F4526E7734-R165-01","TEST-C224044112F4526E7734-R193-01","TEST-C224044112F4526E7734-R196-01","TEST-C224044112F4526E7734-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "835f14f277902c44e480078d58e8a5e24774d18a297a542fcdb312cf22e8554c"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "411930d6b5f211cf853051ab8fde3fff0f420639133f17a98510240c4749cbe3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-C224044112F4526E7734-6E05B205D0"],"verification":["TEST-C224044112F4526E7734-6E05B205D0"]}}
paired_requirement_tests: [{"requirement":"REQ-C224044112F4526E7734-R154-01","test":"TEST-C224044112F4526E7734-R154-01","status":"NotRun"},{"requirement":"REQ-C224044112F4526E7734-R154-02","test":"TEST-C224044112F4526E7734-R154-02","status":"NotRun"},{"requirement":"REQ-C224044112F4526E7734-R165-01","test":"TEST-C224044112F4526E7734-R165-01","status":"NotRun"},{"requirement":"REQ-C224044112F4526E7734-R193-01","test":"TEST-C224044112F4526E7734-R193-01","status":"NotRun"},{"requirement":"REQ-C224044112F4526E7734-R196-01","test":"TEST-C224044112F4526E7734-R196-01","status":"NotRun"},{"requirement":"REQ-C224044112F4526E7734-R197-01","test":"TEST-C224044112F4526E7734-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Qualified bounded processor profile, exact source revision/job lease persistence and resource/receipt integration remain to design-select."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure synthetic ingestion/stage/workflow fixture scope approval pending; live adapters, actual Schema/Transaction/processor, media trust, persistent receipts/CAS and authorized imports held."}
approved_design_scopes: ["INGEST-V1: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-ingestion/src/media_extract_job.rs

**Proposed Safe Rust source, not implemented.** Owner: ingestion. [Controlling design](../../../docs/implementation/159-media-extract1-job-and-admission.md) · [Safe Rust governance](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Admit exact source intent and resource budgets; persist attempt state and advance leases by CAS. Only accept registered processor profiles.

## Required acceptance
E04/E05/E07/E08/E11; restart does not revive terminal/imported jobs.

## Current-source derivative publication (R068)

Publish current worker output only by exact parent, scope, review and slot CAS with current rights. A stale worker cannot promote a result for a previously active digest; authorized history write is separate. Unknown terminal uses exact prior resolve.

## Source-stable ingest and extraction (R081)

Bind the job to source asset revision, selector, immutable recipe/provider edition and intended output evidence. Duplicate worker computation is not duplicate publication authority; resolve operation identity after a lost reply. Revocation before output publication blocks egress even for ready results; a successor asset revision cannot inherit the old job's completion.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

DispatchExtraction accepts authorized review policy, exact original revision, recipe and qualified provider artifacts. Store privately tracked attempt identity for any compatible external worker, then use guarded prepare/validation and owning publication. Late job result with obsolete source revision is not a current derivative even if payload digest matches; loss of reply cannot authorize publishing the same effect under a fresh key.

## Paired interface R091 · M15

[Integration rule M15](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m15) · [Counterpart](../../../crates/samueldb-ingestion/src/media_stage.contract.md).

M15 consumer of ingestion/src/media_stage: check approved source/revision has been authoritatively published, named exact recipe/provider and current policy before worker admission. Output under a retirement or replacement source may be kept only as governed historic evidence when independently authorized; it cannot promote to current result. On uncertain result ownership resolve original attempt and do not fabricate successful extraction.

## Implementation acceptance R096-ROOT-27

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C27. Admit an extraction attempt for immutable revision R1 and frozen qualified recipe, switch current asset pointer to R2 before worker result arrives. Identical original digest does not permit attaching result to R2. Authorized history may retain exact R1 provenance if policy allows; stale current release must fail. Losing one response after accepted derivative publication is resolved under original attempt, not a new extraction write identity.

## End-to-end schedule R100-T08-3

[Implementation schedule T08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t08) · [Step 1](../../../crates/samueldb-ingestion/src/validation.contract.md#end-to-end-schedule-r100-t08-1) · [Step 2](../../../crates/samueldb-ingestion/src/media_stage.contract.md#end-to-end-schedule-r100-t08-2). Documentary acceptance only; not executed.

T08 · Step 3 of 3. Schedule or publish an extraction result only when immutable r7/source identity and current authority match the job's requested scope. Negative offers delayed r7 output to the r8 asset: there is no published derived row/index/event for r8 and no retagging of r7 evidence. The stable control may publish one lineage-bound result via the qualified transaction owner.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Use R100-T08 to observe both frozen source identity and authoritative catalog state separately from worker job status. Offer delayed output for r7 while r8 is current; verify no r8 derived row, index update or event and no relabeling of provenance. Stable control may publish through the qualified owner only; worker success is not proof of publication.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Bind a qualified input asset revision and source custody from the media owner before admitting the separately allowed extractor and work grant. Stage versioned derivation privately, recheck current requested scope and lineage, then propose one effect to the transaction owner. Stale output may neither publish for the replacement revision nor change original provenance.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A result matching the exact authorized source/revision may be staged and submitted to its qualified transactional publication. If the source is now r8 while the output derives from r7, no relabeling, row, index update or event is allowed for r8. Release the losing private extraction resources and retry only against explicitly rebound current lineage; an uncertain original adoption is subject to original resolution, not an automatic recompute-and-publish.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/159-media-extract1-job-and-admission.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Bind a worker reply to the exact durable job, generation, immutable input revision and selected processor/config before private staging. If cancellation or lease succession has already fenced the attempt, a well-formed late reply cannot repopulate the stage or publish lineage. Publication is the original operation's transactional decision; cleanup waits for active private pins to drain.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

EXTRACT1 requires separately qualified configured processor and local isolation, exact immutable source, bounded work and durable job/lease generation evidence from ingestion and transaction owners. A stale worker reply that replaces current output or an automatic ingest-triggered extraction blocks release. Leave extraction off and retain ordinary storage capability; requalify the exact processor/config and publication/receipt boundary.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use existing security/resource admission, model validation and transaction publication authority to coordinate a qualified EXTRACT1 worker through its registered host workflow. Do not directly link a decoder/model-runtime or write catalogue state from a worker reply. Without exact worker/profile, generation, source or policy proof, retain no new public material and preserve the original job decision boundary.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

For EXTRACT1 bind job generation 7 to revision r1 and processor config P; advance current lease to generation 8 before validated generation-7 output returns. A matching live result can propose staging but stale reply cannot alter catalog lineage, receive a terminal receipt or repopulate private stage after fencing. Retain job generation CAS, output proof and transaction publication counters independently.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L73: Dependency and authority boundary R128 | Review section |
| Requirements | L35: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L49: Build prerequisites and handoff R109 | Review section |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L19: Implementation handoff R087 | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L19: Implementation handoff R087 | Review section |
| Concurrency | L71: literal candidate | Review context |
| Scalability | L71: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L6: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L55: Failure decisions R113 | Review section |
| Recovery | L55: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L67: Release qualification relevance R125 | Review section |
| Observability | L43: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L11: Current-source derivative publication (R068) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-C224044112F4526E7734-8280448FF8 | 43 | evidence_group |
| TEST-C224044112F4526E7734-6E05B205D0 | 79 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/ingestion.md](../../../docs/implementation/crates/ingestion.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R087; L24: DispatchExtraction accepts authorized review policy, exact original revision, recipe and qualified provider artifacts. Store privately tracked attempt identity for any compatible external worker, then use guarded prepare/validation and owning publication. Late job result with obsolete source revision is not a current derivative even if payload digest matches; loss of reply cannot authorize publishing the same effect under a fresh key. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L74–79, Dependency and authority boundary R128; L78: Use existing security/resource admission, model validation and transaction publication authority to coordinate a qualified EXTRACT1 worker through its registered host workflow. Do not directly link a decoder/model-runtime or write catalogue state from a worker reply. Without exact worker/profile, generation, source or policy proof, retain no new public material and preserve the original job decision boundary.; existing IDs TEST-C224044112F4526E7734-6E05B205D0 | Review applicability and completeness |
| Failure/recovery | L56–61, Failure decisions R113; L60: A result matching the exact authorized source/revision may be staged and submitted to its qualified transactional publication. If the source is now r8 while the output derives from r7, no relabeling, row, index update or event is allowed for r8. Release the losing private extraction resources and retry only against explicitly rebound current lineage; an uncertain original adoption is subject to original resolution, not an automatic recompute-and-publish. | Review applicability and completeness |
| Acceptance evidence | L80–86, Implementation evidence packet R134; L84: For EXTRACT1 bind job generation 7 to revision r1 and processor config P; advance current lease to generation 8 before validated generation-7 output returns. A matching live result can propose staging but stale reply cannot alter catalog lineage, receive a terminal receipt or repopulate private stage after fencing. Retain job generation CAS, output proof and transaction publication counters independently.; existing IDs TEST-C224044112F4526E7734-6E05B205D0 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized current source revision, exact recipe and qualified processor, resource grant -> tracked attempt and guarded output candidate.

Controlling and related design paths: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [media_stage.contract.md](media_stage.contract.md) · [159-media-extract1-job-and-admission.md](../../../docs/implementation/159-media-extract1-job-and-admission.md).

### Normative behaviour and paired acceptance

**REQ-C224044112F4526E7734-R154-01.** Extraction job MUST bind output to current original revision, recipe/provider edition and admitted slot; stale worker result cannot become current.

**TEST-C224044112F4526E7734-R154-01 (NotRun; verifies REQ-C224044112F4526E7734-R154-01).** NotRun: Worker completes source revision 11 after revision 12 becomes current; reject current derivative adoption even if output bytes match.

**REQ-C224044112F4526E7734-R154-02.** Extraction job MUST resolve lost terminal response by original operation identity without authorizing redispatch or republish.

**TEST-C224044112F4526E7734-R154-02 (NotRun; verifies REQ-C224044112F4526E7734-R154-02).** NotRun: Lose reply after authorized derivative publication; issue original status resolution, assert one published derivative and no new operation.

### Applicability and remaining decisions

Job owns attempt lifecycle, not arbitrary parser loading, file execution or derivative publication authority.

**Open before D4:** CAS, qualified workers and evidence remain to be implemented.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [154-multimodal-ingestion-and-range-integrity.md](../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [159-media-extract1-job-and-admission.md](../../../docs/implementation/159-media-extract1-job-and-admission.md) · [394-r058-ingestion-time-contract.md](../../../docs/implementation/394-r058-ingestion-time-contract.md).

**REQ-C224044112F4526E7734-R165-01.** Extraction-job outcome MUST distinguish worker completion, private review-eligible staging and exact current-source publication. A stale or withdrawn original may not inherit the successor slot or release from the worker return.

**TEST-C224044112F4526E7734-R165-01 (NotRun; verifies REQ-C224044112F4526E7734-R165-01).** NotRun: A worker finishes revision A after current revision switches to B; result remains private or refusably stale, B receives no A effect; worker completion is not published.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Use compare-and-swap under the existing exact job lease/fence to advance an extraction attempt from admitted source revision to accepted processor result. The worker result remains proposed until source revision, processor profile and current job identity all match; never bless a late callback by matching job label or artifact filename. Source bytes and processor result remain separate evidence; losing a delivery reply does not reexecute a resolved attempt.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [154-multimodal-ingestion-and-range-integrity.md](../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [media_stage.contract.md](media_stage.contract.md) · [job_receipts.contract.md](../../samueldb-transaction/src/job_receipts.contract.md).

**REQ-C224044112F4526E7734-R193-01.** Media extraction MUST reject stale worker results before job progress changes and MUST resolve original attempt disposition before any replacement run.

**TEST-C224044112F4526E7734-R193-01 (NotRun; verifies REQ-C224044112F4526E7734-R193-01).** Lease L1 for source rev7 expires, L2 begins same job identity at rev8. Return processor output under L1 with same source-visible label. No adoption or cursor advance from late L1. Resolve L2 independently, with both staging sets accounted by their actual owners.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Qualified bounded processor profile, exact source revision/job lease persistence and resource/receipt integration remain to design-select..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Pure fixture state machine for independently supplied processor result metadata; does not load/run processor. Immutable job tuple B16 job ID, exact source capture ID/generation, independently admitted processor-profile ID B16, attempt lease epoch u64>0, original operation/result ID B16. States Admitted, Working, Completed(exact supplied result ID and scope-bound metadata bytes), Refused/Unknown; transitions Admitted→Working with same lease, Working→Completed only when independently admitted result matches entire tuple/current lease and declared complete opaque result extent. No format/content trust, explicit Unknown retains original identity; exact same resolved result replay inert, conflicting result refuses. Lease replacement is pure proposal from independently supplied later epoch, never restart unresolved original result automatically. Complete old outcome may be reconciled by successor as proof from original exact operation, no new dispatch. Checked comparison of fixed records and actual result extent, private immutable candidate transition only; actual CAS/durable worker/processor and custody external.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [154-multimodal-ingestion-and-range-integrity.md](../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [media_stage.contract.md](media_stage.contract.md).

**REQ-C224044112F4526E7734-R196-01.** Media job fixture MUST positively transition only exact matching independently admitted complete result at current lease while stale/conflicting result never advances, no processor dispatch.

**TEST-C224044112F4526E7734-R196-01 (NotRun; verifies REQ-C224044112F4526E7734-R196-01).** IN-08: job/source S epoch4/profile P lease1, matching result R complete→Completed, repeat R inert. Lease2 with stale L1 different result refused; unknown original operation cannot create new dispatch. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure synthetic ingestion/stage/workflow fixture scope approval pending; live adapters, actual Schema/Transaction/processor, media trust, persistent receipts/CAS and authorized imports held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-ingestion/src/media_extract_job.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): INGEST-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C224044112F4526E7734-R197-01.** Preserve exact approved role crates/samueldb-ingestion/src/media_extract_job.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C224044112F4526E7734-R197-01 (NotRun; verifies REQ-C224044112F4526E7734-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-ingestion/src/media_extract_job.contract.md membership and scope INGEST-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-C224044112F4526E7734-R234-FIXTURE-01.** Pure immutable synthetic job/lease proposal, exact independent result tuple and extent, unknown retains original operation, later lease cannot redispatch or substitute; explicit successor reconciliation only of original independently supplied result. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-C224044112F4526E7734-R234-FIXTURE-01 (NotRun in design; verifies REQ-C224044112F4526E7734-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
