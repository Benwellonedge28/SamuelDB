---
document_id: "SDB-DOC-9A735B0B01812402AE8F"
title: "Contract: crates/samueldb-ingestion/src/media_stage.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-ingestion/src/media_stage.rs"
contract_level: 4
design_path: "crates/samueldb-ingestion/src/media_stage.contract.md"
implementation_path: "crates/samueldb-ingestion/src/media_stage.rs"
parent_contract: "docs/implementation/crates/ingestion.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9A735B0B01812402AE8F-R154-01","REQ-9A735B0B01812402AE8F-R154-02","REQ-9A735B0B01812402AE8F-R193-01","REQ-9A735B0B01812402AE8F-R196-01","REQ-9A735B0B01812402AE8F-R197-01"]
test_ids: ["TEST-9A735B0B01812402AE8F-521A5466F5","TEST-9A735B0B01812402AE8F-0B89319A95","TEST-9A735B0B01812402AE8F-R154-01","TEST-9A735B0B01812402AE8F-R154-02","TEST-9A735B0B01812402AE8F-R193-01","TEST-9A735B0B01812402AE8F-R196-01","TEST-9A735B0B01812402AE8F-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "0cf222c15b96c766ac2b4743ec821828f122f11f1530719d4df8e02eccd05dc3"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9b223bf2150fbaf2581e7fb7829ff9b9e6046cb1f613b17c4fc32473c33ba864"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-9A735B0B01812402AE8F-0B89319A95"],"verification":["TEST-9A735B0B01812402AE8F-0B89319A95"]}}
paired_requirement_tests: [{"requirement":"REQ-9A735B0B01812402AE8F-R154-01","test":"TEST-9A735B0B01812402AE8F-R154-01","status":"NotRun"},{"requirement":"REQ-9A735B0B01812402AE8F-R154-02","test":"TEST-9A735B0B01812402AE8F-R154-02","status":"NotRun"},{"requirement":"REQ-9A735B0B01812402AE8F-R193-01","test":"TEST-9A735B0B01812402AE8F-R193-01","status":"NotRun"},{"requirement":"REQ-9A735B0B01812402AE8F-R196-01","test":"TEST-9A735B0B01812402AE8F-R196-01","status":"NotRun"},{"requirement":"REQ-9A735B0B01812402AE8F-R197-01","test":"TEST-9A735B0B01812402AE8F-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact source/part provider and admitted custody/storage media layout, processor separation and transaction profile remain held."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure synthetic ingestion/stage/workflow fixture scope approval pending; live adapters, actual Schema/Transaction/processor, media trust, persistent receipts/CAS and authorized imports held."}
approved_design_scopes: ["INGEST-V1: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-ingestion/src/media_stage.rs

**Proposed Safe Rust source; not implemented.** Owner: ingestion. [Multimodal model](../../../docs/implementation/153-multimodal-model-and-authority.md) · [Safe Rust](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Stage bounded opaque original bytes and part evidence under a qualified source scope. Submit revision proposal via existing transaction; never execute file contents.

## Required acceptance
Incomplete or unauthorized stage does not publish, and uncertain outcome resolves originally scoped operation.

## Derived export custody and destination proof (R078)

Private export processing uses exact allowed scratch host/region, placement and key context. No ambient plaintext temp directory fallback. Crash before manifest activation leaves no public locator; keep residual charges until verified disposal.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

SealOriginal accepts bound revision candidate, governed part evidence and exact whole-stream length/digest. Verify nonoverlap, no gaps and final original SHA-256 under approved staging grant, then expose inert seal. Same length and swapped parts fail identity even with valid part digests. Uncertain commit keeps seal fenced for original operation resolution, never automatic republish.

## Paired interface R091 · M15

[Integration rule M15](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m15) · [Counterpart](../../../crates/samueldb-ingestion/src/media_extract_job.contract.md).

M15 producer for ingestion/src/media_extract_job: provide immutable original revision and whole-byte verified evidence plus scoped stage status; neither successful staging nor digest equality implies original revision is active or approved for extraction. Fixture original staged seal valid but not owner-published cannot create an extraction job that claims a committed origin.

## Implementation acceptance R095-ROOT-27

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-27. Under admitted original revision, stage bytes abc and de with exact part offsets 0 and 3, length sum 5 and verified whole digest of abcde. Positive seal is private evidence only. Swapping next offset to 2 or changing part order while preserving total length refuses seal and is not eligible for original publication or extraction. Close or quarantine bounded staging as owner evidence permits.

## End-to-end schedule R100-T08-2

[Implementation schedule T08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t08) · [Step 1](../../../crates/samueldb-ingestion/src/validation.contract.md#end-to-end-schedule-r100-t08-1) · [Step 3](../../../crates/samueldb-ingestion/src/media_extract_job.contract.md#end-to-end-schedule-r100-t08-3). Documentary acceptance only; not executed.

T08 · Step 2 of 3. Stage the accepted source bytes privately for authorized asset revision r7. Hold before publication, bind exact source identity, and fail if revision r8 replaces r7 before the publication fence unless the original revision independently remains authorized by the requested mode. Fixture forbids that override. Release only r7's uncommitted temporary media resources.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R100-T08 record original source byte identity, revision r7 and the owned staging lease. At the fence rotate to r8 and independently inspect asset catalog, derivation paths and temporary ownership. Sign-off fails if stale stage adopts r8, causes a derived effect or leaks r7 private storage. Retain already-authoritative r7 observations where allowed.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Receive the immutable authorized original asset revision, declared bytes/range and resource grant from source and identity owners. Stage in private custody, keep exact original lineage alongside extent and owner, and hand candidate to its qualified publication path. A new revision or authorization generation cannot adopt old-stage bytes by silently changing the revision reference.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Verified original bytes for one immutable authorized asset revision may be staged privately with their exact lineage and extent. Revoked scope or a different revision cannot adopt those bytes, and cancellation before adoption drains private holds without projecting a published asset. Consult the publication owner if adoption might have occurred; restage only under independently current proof, never by rewriting old-stage lineage.

## Master clause reconciliation R120 M33-009

[Pinned master clause M33-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1334-L1334) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m33-009). Reviewed-partial; design only, runtime NotRun.

Bound private media staging by the authorized allocation for the exact asset revision and qualified original extent. On resource exhaustion or interrupted staging, do not publish bytes as complete, truncate a range, or relabel a fragment onto a newer revision. Release private holds unless adoption is uncertain; then preserve exact stage evidence for authority-side resolution.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

The optional multimodal original-ingestion path needs approved immutable asset/revision custody, exact extent/range evidence and resource grants before staging. A truncated stage advertised as complete or a fragment relabeled to another revision blocks asset publication. Disable media-ingestion publication, not ordinary qualified storage; requalify the exact scoped revision and resolve any uncertain original stage adoption separately.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use allowed model roles to preserve original revision lineage, security/resource to admit bounded staged bytes and transaction authority to publish. Do not add raw storage, decoder or media-search dependencies to interpret the payload or infer durable adoption. Missing extent, revision or current grant blocks stage publication; retain only required original evidence for uncertain authority-side resolution.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Stage exact original bytes for asset A/revision r1, extents [0,2) and [2,5), under one owner grant; omit the second span or substitute r2 as separate controls. Only complete same-revision verified coverage can propose publication. Retain expected versus actual range/digest oracle, custody and private hold ledger; incomplete candidate emits no original-byte visibility.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R128 | Review section |
| Requirements | L73: literal candidate | Review context |
| Invariants | L6: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R110 | Review section |
| Data model | L43: literal candidate | Review context |
| Interfaces | L11: Derived export custody and destination proof (R078) | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L15: Implementation handoff R087 | Review section |
| Concurrency | L37: literal candidate | Review context |
| Scalability | L6: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L49: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R116 | Review section |
| Recovery | L51: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R125 | Review section |
| Observability | L39: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-9A735B0B01812402AE8F-521A5466F5 | 39 | evidence_group |
| TEST-9A735B0B01812402AE8F-0B89319A95 | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/ingestion.md](../../../docs/implementation/crates/ingestion.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R087; L20: SealOriginal accepts bound revision candidate, governed part evidence and exact whole-stream length/digest. Verify nonoverlap, no gaps and final original SHA-256 under approved staging grant, then expose inert seal. Same length and swapped parts fail identity even with valid part digests. Uncertain commit keeps seal fenced for original operation resolution, never automatic republish. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R128; L74: Use allowed model roles to preserve original revision lineage, security/resource to admit bounded staged bytes and transaction authority to publish. Do not add raw storage, decoder or media-search dependencies to interpret the payload or infer durable adoption. Missing extent, revision or current grant blocks stage publication; retain only required original evidence for uncertain authority-side resolution.; existing IDs TEST-9A735B0B01812402AE8F-0B89319A95 | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R116; L56: Verified original bytes for one immutable authorized asset revision may be staged privately with their exact lineage and extent. Revoked scope or a different revision cannot adopt those bytes, and cancellation before adoption drains private holds without projecting a published asset. Consult the publication owner if adoption might have occurred; restage only under independently current proof, never by rewriting old-stage lineage. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R134; L80: Stage exact original bytes for asset A/revision r1, extents [0,2) and [2,5), under one owner grant; omit the second span or substitute r2 as separate controls. Only complete same-revision verified coverage can propose publication. Retain expected versus actual range/digest oracle, custody and private hold ledger; incomplete candidate emits no original-byte visibility.; existing IDs TEST-9A735B0B01812402AE8F-0B89319A95 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped original revision candidate and bounded opaque parts -> exact whole-byte verified inert seal.

Controlling and related design paths: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [media_extract_job.contract.md](media_extract_job.contract.md) · [153-multimodal-model-and-authority.md](../../../docs/implementation/153-multimodal-model-and-authority.md).

### Normative behaviour and paired acceptance

**REQ-9A735B0B01812402AE8F-R154-01.** Stage MUST enforce ordered complete nonoverlapping parts and exact whole digest independently of individual part checks.

**TEST-9A735B0B01812402AE8F-R154-01 (NotRun; verifies REQ-9A735B0B01812402AE8F-R154-01).** NotRun: Present parts 0 and 3 with correct digests but gap at byte 2; reject whole seal and no revision proposal.

**REQ-9A735B0B01812402AE8F-R154-02.** Stage MUST not allow extraction of sealed but unpublished original; uncertain commit uses original operation resolution.

**TEST-9A735B0B01812402AE8F-R154-02 (NotRun; verifies REQ-9A735B0B01812402AE8F-R154-02).** NotRun: Complete seal then lose publication response; extraction cannot admit until owner resolves active revision; no fresh publication key.

### Applicability and remaining decisions

Stage is opaque source evidence only, not execution or active derivative authority.

**Open before D4:** Qualified scratch custody, whole-byte oracle and publication integration remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Maintain private verified part inventory tied to exact original staged-source extent; part ordering and checked total extent are not inferred from uploaded length or part count. On completion, compare whole-byte coverage and original source scope before any proposal to transaction authority. Staging success gives no processor execution, type trust, or document mutation authority.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [154-multimodal-ingestion-and-range-integrity.md](../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [source.contract.md](source.contract.md) · [media_extract_job.contract.md](media_extract_job.contract.md).

**REQ-9A735B0B01812402AE8F-R193-01.** Media staging MUST reject missing, overlapping or differently scoped required parts before emitting a complete revision proposal.

**TEST-9A735B0B01812402AE8F-R193-01 (NotRun; verifies REQ-9A735B0B01812402AE8F-R193-01).** Stage declared three parts at adjacent intervals. Supply two authentic parts and duplicate the first at the third part label with identical size. No complete revision proposal; private charges retained until cleanup of actual staged parts. Do not parse or execute bytes.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact source/part provider and admitted custody/storage media layout, processor separation and transaction profile remain held..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Opaque-media-v1 original sealed byte capture, independently expected total u64 length L and ordered finite proposed part descriptors (start,length, borrowed exact source-local span), no external digests/codec inference. Require positive-length parts if L>0, next start=current end, length≤L−start; verify each part exact original slice identity and bytes. End exactly L and complete expected descriptor EOF; empty L requires zero parts. A duplicate/overlap/gap/foreign span invalid/refused, never pad or splice. Prehold measured output L bytes and fixed descriptors if copy needed; selected first reference returns one independent owned exact reconstructed byte buffer, copying complete original parts in order, no interpretation/execution. Input and output overlap held; grant/cancel before completion releases/disposes private new backing only. No hashing/signing authority, typed media decode, extraction engine or persistent staging.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [154-multimodal-ingestion-and-range-integrity.md](../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [source.contract.md](source.contract.md).

**REQ-9A735B0B01812402AE8F-R196-01.** Opaque staging MUST positively reconstruct complete exact original source bytes at checked contiguous part boundaries without executing or assigning trust.

**TEST-9A735B0B01812402AE8F-R196-01 (NotRun; verifies REQ-9A735B0B01812402AE8F-R196-01).** IN-07: original bytes 01 02 03 04 05, parts [0,2),[2,5) yields exact five bytes; overlap [1,4), missing last or equal-length foreign source refuse. Empty L=0 yields empty candidate. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure synthetic ingestion/stage/workflow fixture scope approval pending; live adapters, actual Schema/Transaction/processor, media trust, persistent receipts/CAS and authorized imports held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-ingestion/src/media_stage.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): INGEST-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-9A735B0B01812402AE8F-R197-01.** Preserve exact approved role crates/samueldb-ingestion/src/media_stage.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-9A735B0B01812402AE8F-R197-01 (NotRun; verifies REQ-9A735B0B01812402AE8F-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-ingestion/src/media_stage.contract.md membership and scope INGEST-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-9A735B0B01812402AE8F-R234-FIXTURE-01.** Reconstruct exact original opaque source spans, contiguous positive extent and pointer plus byte equality, precharged complete owned output, reject foreign equal bytes, gap/overlap/short image. No content trust/execution. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-9A735B0B01812402AE8F-R234-FIXTURE-01 (NotRun in design; verifies REQ-9A735B0B01812402AE8F-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
