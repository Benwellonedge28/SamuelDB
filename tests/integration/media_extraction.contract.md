---
document_id: "SDB-DOC-1130920CEF8885EEA9F3"
title: "Contract: tests/integration/media_extraction.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/media_extraction.rs"
contract_level: 5
design_path: "tests/integration/media_extraction.contract.md"
implementation_path: "tests/integration/media_extraction.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1130920CEF8885EEA9F3-R154-01","REQ-1130920CEF8885EEA9F3-R154-02","REQ-1130920CEF8885EEA9F3-R193-01","REQ-1130920CEF8885EEA9F3-R196-01","REQ-1130920CEF8885EEA9F3-R197-01"]
test_ids: ["TEST-1130920CEF8885EEA9F3-5396811B67","TEST-1130920CEF8885EEA9F3-0DE88809FB","TEST-1130920CEF8885EEA9F3-R154-01","TEST-1130920CEF8885EEA9F3-R154-02","TEST-1130920CEF8885EEA9F3-R193-01","TEST-1130920CEF8885EEA9F3-R196-01","TEST-1130920CEF8885EEA9F3-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "baeceb2d8a98439b482ced9aec058a2314e85f9f142815e37f25ab7a439fe3f2"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "623479d4c6c461d5eee3cffbde4b6d90130017ccf529f99a922a60dadb3ce135"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-1130920CEF8885EEA9F3-0DE88809FB"],"verification":["TEST-1130920CEF8885EEA9F3-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-1130920CEF8885EEA9F3-R154-01","test":"TEST-1130920CEF8885EEA9F3-R154-01","status":"NotRun"},{"requirement":"REQ-1130920CEF8885EEA9F3-R154-02","test":"TEST-1130920CEF8885EEA9F3-R154-02","status":"NotRun"},{"requirement":"REQ-1130920CEF8885EEA9F3-R193-01","test":"TEST-1130920CEF8885EEA9F3-R193-01","status":"NotRun"},{"requirement":"REQ-1130920CEF8885EEA9F3-R196-01","test":"TEST-1130920CEF8885EEA9F3-R196-01","status":"NotRun"},{"requirement":"REQ-1130920CEF8885EEA9F3-R197-01","test":"TEST-1130920CEF8885EEA9F3-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"EXTRACT1 processor and source/provenance/policy qualification; synthetic reply no real processor validation."}
r196_review: {"disposition":"Positive narrow candidate with joint pending Rev196 owner scope and private test-source approval; runtime NotRun","remaining_gate":"Actual EXTRACT1 worker, authorized extraction publication and source read provider remain held."}
approved_design_scopes: ["VERIFY-MEDIA_EXTRACTION: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/media_extraction.rs

**Proposed Safe Rust source, not implemented.** Owner: testkit. [Controlling design](../../docs/implementation/162-extract1-acceptance-and-file-plan.md) · [Safe Rust governance](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Exercise EXTRACT1 provenance, budget, revocation and recovery cases with synthetic worker replies, then qualify real processors independently.

## Required acceptance
E01–E12 and fault matrix; no success invented on reset, replay or unauthorized access.

## Independent boundary fixtures (R080)

At 48,000 ticks per second, independently verify cue intervals [12000,24000) and [18000,30000) map to [1/4,1/2) and [3/8,5/8). Crash after publication but before reply; replay the same scoped intent and require one authoritative result and matching receipt, not necessarily one external processor invocation.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

On synthetic OCR result for R1, stage approved exact source and text. Replace active revision with R2 during extraction before final publication review. Any eligible historical outcome must remain bound to R1; no result may become current R2 without a separately admitted new lineage. Refuse processor mismatch in second run before result adoption and record staged evidence, review CAS and current representation identity separately.

## Paired interface R089 · V07

[Integration rule V07](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v07) · [Counterpart](../../tests/integration/media_search.contract.md).

V07 production lineage half paired with media_search: stage synthetic R4 OCR text cat with exact processor/review fixture, then change selected current asset to R5 before release. If R4 is still eligible for explicitly authorized historical publication, only exact R4 result can exist; it must never masquerade as an R5 current slot. Positive control independently completes eligible R5 text dog. Emit logical revision, projection state and approval/transaction outcomes.

## Implementation acceptance R096-TESTS-14

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C14 fixture: EXTRACT1 admitted asset R1, source 48,000 ticks/s, segment [6000,12000) projected exact [1/8,1/4). Pause after worker result, submit another worker attempt under expired/replaced lease; current publication refuses stale lease despite matching seconds. Valid current attempt publishes qualified derived text only to R1. Close abandoned attempt and log source revision and worker receipt privately.

## End-to-end schedule R098-V07-2

[Implementation schedule V07](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v07) · [Step 1](../../tests/integration/multimodal_assets.contract.md#end-to-end-schedule-r098-v07-1) · [Step 3](../../tests/integration/media_search.contract.md#end-to-end-schedule-r098-v07-3). Documentary acceptance only; not executed.

V07 controlled interruption: worker reply for R1 staged then active asset revision moves to R2 before final adoption; result cannot become R2 current OCR. Positive separately eligible historic R1 adoption only with exact review and authority, otherwise discard and clean private attempt after proof. Unauthorized renderer cannot queue new inference to fill R2, record worker/effect counts.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R098-V07 signoff ties processor/slot/sandbox target versions to original R1, changed active R2, attempt lease and publication authority. Observe staged reply and exact current publication independently: eligible R1 history never attaches as current R2, and a read does not issue inference. Missing lease/revision gate witness means Incomplete rather than inferred zero adoption.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Require synthetic EXTRACT1 registry and source/version fixture before linking samueldb-ingestion/src/media_extract_job.rs and samueldb-ingestion/src/media_stage.rs to qualified processor evidence. Bind source and budget, stage reply, then hand exact proof to publication authority and media search's independent eligibility checks. Missing processor/review capability or revision fence blocks extraction qualification, not original-media support or predictor activation.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R098-V07-2: staged R1 OCR reply cannot become R2 current slot; that reached adoption or an unapproved worker invocation is Fail. Authorized historical R1 publication remains separate, and missing current review/revision observer is Incomplete rather than proven no-effect. Preserve sanitized lineage/worker result IDs, drain abandoned private lease, and rerun matching approved source/review fixture without real derived data emission.

## Local profile reconciliation R121

[Controlling local design](../../docs/implementation/159-media-extract1-job-and-admission.md) · [Per-file source and profile register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Tie exact immutable asset revision and processor registration atomically to job/attempt identity, not returned text similarity. A valid staged result for R1 with old attempt cannot become R2 current output after lease supersession; independently prove current worker/result relationship and permitted review adoption before any ordinary derived read. Missing authority never auto-queues another worker or erases original lineage.

## Release qualification relevance R122

[Named release boundaries](../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later EXTRACT1 qualified processor, review, placement and exact immutable lineage profile; G1-V does not imply media extraction. Require independent current source/revision and worker admission/output gates. Missing processor evidence disables extraction and cannot be repaired with a default model, stale sibling derivative, or archive readability. Keep any independently qualified original-media and typed reads distinct from extraction readiness.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Runner can supply synthetic immutable worker reply only to the approved EXTRACT1 lineage/attempt admission in samueldb-ingestion/src/media_extract_job.rs and staged evidence owner in samueldb-ingestion/src/media_stage.rs. It cannot register review itself, auto-approve worker by byte match or call private processor directly. Missing source/attempt/review proof keeps candidate private or refused; no current published derivative forged by the test.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ18 extraction worksheet: synthetic transcript stream R1 timebase 48,000 ticks/s gives [6000,12000) endpoints [1/8,1/4), staged under admitted worker lease. Supersede source/worker before publication; result may never become current R2 output. Retain independent rational timing oracle, lineage/review witness, worker-attempt and final effect counts; no external worker invocation default. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Responsibility | Review section |
| Does not own | L11: Independent boundary fixtures (R080) | Review section |
| Requirements | L19: literal candidate | Review context |
| Invariants | L25: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R108 | Review section |
| Data model | L19: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L25: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/media_extraction.rs | Review section |
| Concurrency | L49: literal candidate | Review context |
| Scalability | L6: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L6: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R115 | Review section |
| Recovery | L51: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R122 | Review section |
| Observability | L39: Implementation sign-off evidence R103 | Review section |
| Testing | L1: Contract: tests/integration/media_extraction.rs | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-1130920CEF8885EEA9F3-5396811B67 | 39 | evidence_group |
| TEST-1130920CEF8885EEA9F3-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: On synthetic OCR result for R1, stage approved exact source and text. Replace active revision with R2 during extraction before final publication review. Any eligible historical outcome must remain bound to R1; no result may become current R2 without a separately admitted new lineage. Refuse processor mismatch in second run before result adoption and record staged evidence, review CAS and current representation identity separately. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R129; L74: Runner can supply synthetic immutable worker reply only to the approved EXTRACT1 lineage/attempt admission in samueldb-ingestion/src/media_extract_job.rs and staged evidence owner in samueldb-ingestion/src/media_stage.rs. It cannot register review itself, auto-approve worker by byte match or call private processor directly. Missing source/attempt/review proof keeps candidate private or refused; no current published derivative forged by the test.; existing IDs TEST-1130920CEF8885EEA9F3-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R115; L56: R098-V07-2: staged R1 OCR reply cannot become R2 current slot; that reached adoption or an unapproved worker invocation is Fail. Authorized historical R1 publication remains separate, and missing current review/revision observer is Incomplete rather than proven no-effect. Preserve sanitized lineage/worker result IDs, drain abandoned private lease, and rerun matching approved source/review fixture without real derived data emission. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R132; L80: VQ18 extraction worksheet: synthetic transcript stream R1 timebase 48,000 ticks/s gives [6000,12000) endpoints [1/8,1/4), staged under admitted worker lease. Supersede source/worker before publication; result may never become current R2 output. Retain independent rational timing oracle, lineage/review witness, worker-attempt and final effect counts; no external worker invocation default. NotRun.; existing IDs TEST-1130920CEF8885EEA9F3-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

EXTRACT1 harness drives synthetic processor outputs with pinned extraction intents and exact cue timeline; independently checks provenance and release receipts.

Controlling and related design paths: [162-extract1-acceptance-and-file-plan.md](../../docs/implementation/162-extract1-acceptance-and-file-plan.md).

### Normative behaviour and paired acceptance

**REQ-1130920CEF8885EEA9F3-R154-01.** Exact extraction fixture MUST preserve rational cue timing rather than rounded seconds.

**TEST-1130920CEF8885EEA9F3-R154-01 (NotRun; verifies REQ-1130920CEF8885EEA9F3-R154-01).** NotRun: At 48000 ticks/s compare cue [12000,24000) with independent oracle [1/4,1/2); second [18000,30000) equals [3/8,5/8).

**REQ-1130920CEF8885EEA9F3-R154-02.** Lost publication reply MUST resolve one authoritative extraction result under original identity.

**TEST-1130920CEF8885EEA9F3-R154-02 (NotRun; verifies REQ-1130920CEF8885EEA9F3-R154-02).** NotRun: Crash after recorded publication before reply, replay identical scoped request; assert one output authority/receipt, not necessarily only one external call.

### Applicability and remaining decisions

Synthetic worker doubles cannot qualify real external processors.

**Open before D4:** Real EXTRACT1 processor and crash behavior remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Bind synthetic worker evidence to exact source revision and processor descriptor, never claim OCR text proves business data. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [162-extract1-acceptance-and-file-plan.md](../../docs/implementation/162-extract1-acceptance-and-file-plan.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [420-r089-paired-interface-consistency-review.md](../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [media_search.contract.md](media_search.contract.md) · [427-r096-negative-controls-and-acceptance.md](../../docs/implementation/427-r096-negative-controls-and-acceptance.md) · [429-r098-end-to-end-implementation-schedules.md](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md) · [multimodal_assets.contract.md](multimodal_assets.contract.md).

**REQ-1130920CEF8885EEA9F3-R193-01.** Worker result arriving for superseded asset revision MUST NOT publish into replacement revision.

**TEST-1130920CEF8885EEA9F3-R193-01 (NotRun; verifies REQ-1130920CEF8885EEA9F3-R193-01).** Asset v1 digest d1; stage extraction, replace asset with v2 d2 before reply. A v1 result may only be bound to permitted v1, never v2; revoked v1 read publishes nothing. Count processor replies and authority writes independently. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** EXTRACT1 processor and source/provenance/policy qualification; synthetic reply no real processor validation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Exact typed synthetic derived result provenance and scalar-span validation; no processor execution. Propose one private cfg(test) child attachment of tests/integration/media_extraction.rs (relative ../../../../tests/integration/media_extraction.rs) to crates/samueldb-model/src/media/extraction_result.rs only under exact named model-media-lineage1-fixture unit selector. Same Rev196 owner proposal MODEL-MEDIA-LINEAGE1-fixture and this test attachment require JOINT explicit approval; no previously approved public runtime role or graph broadened. Preserve prior owner inline fixtures. No separate Cargo target, edges, new path, public exposure, or ordinary module inclusion; reject duplicate same-path target.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [extraction_result.contract.md](../../crates/samueldb-model/src/media/extraction_result.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1130920CEF8885EEA9F3-R196-01.** A supplied exact extraction result MUST keep source revision and typed scalar span, never retarget or convert unsupported page representation.

**TEST-1130920CEF8885EEA9F3-R196-01 (NotRun; verifies REQ-1130920CEF8885EEA9F3-R196-01).** NotRun: text éa exactly two Unicode scalars; [0,1) valid, [0,3) invalid. Overlapping boxes preserve ordinal order; unsupported page with segments refuses. Synthetic R1-derived result stays R1 when R2 supplied, no processor call.

**Design handoff disposition:** Positive narrow candidate with joint pending Rev196 owner scope and private test-source approval; runtime NotRun.

**Remaining gate:** Actual EXTRACT1 worker, authorized extraction publication and source read provider remain held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/media_extraction.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-MEDIA_EXTRACTION. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1130920CEF8885EEA9F3-R197-01.** Preserve exact approved role tests/integration/media_extraction.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1130920CEF8885EEA9F3-R197-01 (NotRun; verifies REQ-1130920CEF8885EEA9F3-R197-01).** RV197-APPROVAL: compare exact tests/integration/media_extraction.contract.md membership and scope VERIFY-MEDIA_EXTRACTION with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — approved fixture-only graph correction

Exercise actual selected Model owner fixture in model-media-lineage1-fixture + model-fixture-verification, through original Resource-funded host and Core/Registry reviewed context. Previous independent host vectors are retained as literal expectations; no new independent runtime qualification or duplicate evidence count.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
