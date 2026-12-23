---
document_id: "SDB-DOC-0E13FA63FF0E43564BD0"
title: "Rust contract: crates/samueldb-ingestion/src/pipeline.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-ingestion/src/pipeline.rs"
contract_level: 4
design_path: "crates/samueldb-ingestion/src/pipeline.contract.md"
implementation_path: "crates/samueldb-ingestion/src/pipeline.rs"
parent_contract: "docs/implementation/crates/ingestion.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0E13FA63FF0E43564BD0-813FFB0E44","REQ-0E13FA63FF0E43564BD0-6D2BA34116","REQ-0E13FA63FF0E43564BD0-R154-01","REQ-0E13FA63FF0E43564BD0-R154-02","REQ-0E13FA63FF0E43564BD0-R165-01","REQ-0E13FA63FF0E43564BD0-R193-01","REQ-0E13FA63FF0E43564BD0-R196-01","REQ-0E13FA63FF0E43564BD0-R197-01"]
test_ids: ["TEST-0E13FA63FF0E43564BD0-A2E94225D0","TEST-0E13FA63FF0E43564BD0-5C3208C2F6","TEST-0E13FA63FF0E43564BD0-5A1D7819C5","TEST-0E13FA63FF0E43564BD0-R154-01","TEST-0E13FA63FF0E43564BD0-R154-02","TEST-0E13FA63FF0E43564BD0-R165-01","TEST-0E13FA63FF0E43564BD0-R193-01","TEST-0E13FA63FF0E43564BD0-R196-01","TEST-0E13FA63FF0E43564BD0-R197-01"]
referenced_requirement_ids: ["F36","F37","F61"]
prior_document_sha256: "2923425e2edd959421b2a8d03ccbff1c6cfc55d992eb3a6c14dd5c3f5a426332"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bc17214061fbb564ef00bac471a8e1f3ecb283b5feda57737ef05ebc5dcf0ba6"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-0E13FA63FF0E43564BD0-813FFB0E44","REQ-0E13FA63FF0E43564BD0-6D2BA34116"],"dependency":["TEST-0E13FA63FF0E43564BD0-5A1D7819C5"],"verification":["TEST-0E13FA63FF0E43564BD0-5A1D7819C5"]}}
paired_requirement_tests: [{"requirement":"REQ-0E13FA63FF0E43564BD0-R154-01","test":"TEST-0E13FA63FF0E43564BD0-R154-01","status":"NotRun"},{"requirement":"REQ-0E13FA63FF0E43564BD0-R154-02","test":"TEST-0E13FA63FF0E43564BD0-R154-02","status":"NotRun"},{"requirement":"REQ-0E13FA63FF0E43564BD0-R165-01","test":"TEST-0E13FA63FF0E43564BD0-R165-01","status":"NotRun"},{"requirement":"REQ-0E13FA63FF0E43564BD0-R193-01","test":"TEST-0E13FA63FF0E43564BD0-R193-01","status":"NotRun"},{"requirement":"REQ-0E13FA63FF0E43564BD0-R196-01","test":"TEST-0E13FA63FF0E43564BD0-R196-01","status":"NotRun"},{"requirement":"REQ-0E13FA63FF0E43564BD0-R197-01","test":"TEST-0E13FA63FF0E43564BD0-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact ingestion source adapter, parser and durable job/transaction profile selection (including original receipt handling) remain outside completed baseline scope."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure synthetic ingestion/stage/workflow fixture scope approval pending; live adapters, actual Schema/Transaction/processor, media trust, persistent receipts/CAS and authorized imports held."}
approved_design_scopes: ["INGEST-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-ingestion/src/pipeline.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-ingestion/src/pipeline.rs` · **Owner:** [ingestion authority](../../../docs/implementation/crates/ingestion.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F36](../../../docs/implementation/features/F36.md), [F37](../../../docs/implementation/features/F37.md), [F61](../../../docs/implementation/features/F61.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped bounded input stream and plan → ordered typed batch/outcome or checkpoint

This file operates inside the ingestion boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate stage, consume budget, preserve stable per-item identities and end-of-stream completeness

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Typed terminal failure; no partial successful outcome

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Cancel after first staged batch and test cleanup and retry identity
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Interrupted exact range import (R073)

Keep private decode/validation stage separate from each range terminal. Reject malformed source record, unauthorized mapping or out-of-interval target effect before that range's commit. A range refusal does not implicitly skip records or advance the job; reopening remains bound to same sealed plan and verified earlier receipts.

## Source-stable ingest and extraction (R081)

Keep producer coverage, validation disposition and publication evidence independent. A bounded stage may yield backpressure or known skip under a declared policy, but missing ordinal or failed producer cannot become exact end-of-source. Test transient stage retry with nondeterministic arrival and require the admitted stable order or explicit no-success.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ProcessStages accepts bounded immutable source, ordered stage list and operation control. Validate dispatch dependencies for each stage, transfer durable output ownership only after its evidence, and couple cancellation to the current generation. Failed stage cannot masquerade as EOF; resource release after owner cleanup does not affect already published checkpointed ranges. No network or code execution may be inferred from the source text.

## Paired interface R092 · R14

[Integration rule R14](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r14) · [Counterpart](../../../crates/samueldb-migration/src/lib.contract.md).

R14 producer for migration/src/lib: emit verified private stage coverage and exact mapping context for a named import job; typed rows, complete range evidence and original scoped receipt are separate artifacts. Partial stage, even all type-valid, cannot be treated as published migrated result without exact required coverage or owning commit evidence.

## Implementation acceptance R097-ROOT-22

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D22. Sequence approved ordered ranges [0,4),[4,8), record privately validated first stage, then fail required second provider at exact hook. Result does not advertise complete accepted rows; atomic profile publishes none. Under separately qualified checkpointed mode preserve specifically established prior receipt but report overall incomplete. After separate verified retry, confirm exact continuity and no duplicate first-stage effects.

## End-to-end schedule R102-T05-2

[Implementation schedule T05](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t05) · [Step 1](../../../crates/samueldb-ingestion/src/lib.contract.md#end-to-end-schedule-r102-t05-1) · [Step 3](../../../crates/samueldb-migration/src/lib.contract.md#end-to-end-schedule-r102-t05-3). Documentary acceptance only; not executed.

T05 · Step 2 of 3. Admit one typed batch of two valid distinct keys; stage and account under declared atomic batch mode. Replace mapping generation before its commit check in the negative branch. No prefix of the batch becomes visible; release private objects and retain independent source provenance. In positive control preserve both rows without coercion.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

At R102-T05 preserve an exact two-key accepted input under atomic batch and independently check persisted or exposed results after the mapper generation is rotated before commit. Negative visible row count for the attempted batch is zero and there is no success receipt; private resources are released with original source evidence unchanged. No prefix or automatic coercion qualifies.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Take validated typed records and exact approved mapping from upstream; bound a private accepted batch and isolate redacted rejects. Recheck mapping/source scope and profile-defined atomicity before submitting to the transaction owner, then relay only its authoritative outcome. Reject incomplete mapping or changed generation with no committed prefix in atomic mode.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A complete validated batch under the pinned mapping may advance to the transaction owner, whose authoritative outcome alone establishes a committed effect. Changed mapping or cancellation before atomic submission causes no committed prefix and drains attempt holds. After possible acceptance preserve the original batch and reconcile its pending outcome with the owner before retrying; isolated redacted rejects are not a commit record.

## Master clause reconciliation R120 M05-049

[Pinned master clause M05-049](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L157-L157) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m05-049). Reviewed-partial; design only, runtime NotRun.

Charge private intake, validation, accepted batch and retained spill through the single resource authority; transfer ownership explicitly before transaction submission rather than charging each adapter independently. A stale mapping or failed reservation stops the batch. Release only this attempt's holds and keep measured work separate from the transaction owner's decision.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

An admitted logical-ingestion profile requires the pipeline owner's pinned mapping and owned batch bounds plus independent transaction-authority proof of the admitted atomicity/terminal semantics. Writing a committed prefix on stale mapping or reporting success from redacted rejects blocks release. Keep that route disabled until exact profile, cancellation and original-outcome evidence qualify; G1-V alone is not import support.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use existing schema/catalog/model validation and transaction/security/stream/resource boundaries, not storage providers, WAL, numeric implementation or migration as a second effect owner. Normalize qualified bounded rows before passing a private stage to transaction. Missing source/mapping proof cannot activate a different importer or emit partial atomic success.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Under the named atomic mode receive two validated rows then rotate mapping before transaction stage, or cancel before submission in a separate case. Neither yields a committed prefix; the unchanged complete run forwards one owner-owned batch. Keep independent observed phase, source/mapping epochs and charged/held work records, with transaction receipt evidence distinct from pipeline status.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R116 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L83: Release qualification relevance R125 | Review section |
| Observability | L59: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: Source-stable ingest and extraction (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0E13FA63FF0E43564BD0-813FFB0E44 | 12 | requirement_group |
| REQ-0E13FA63FF0E43564BD0-6D2BA34116 | 17 | requirement_group |
| TEST-0E13FA63FF0E43564BD0-A2E94225D0 | 22 | evidence_group |
| TEST-0E13FA63FF0E43564BD0-5C3208C2F6 | 59 | evidence_group |
| TEST-0E13FA63FF0E43564BD0-5A1D7819C5 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/ingestion.md](../../../docs/implementation/crates/ingestion.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R087; L40: ProcessStages accepts bounded immutable source, ordered stage list and operation control. Validate dispatch dependencies for each stage, transfer durable output ownership only after its evidence, and couple cancellation to the current generation. Failed stage cannot masquerade as EOF; resource release after owner cleanup does not affect already published checkpointed ranges. No network or code execution may be inferred from the source text. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate stage, consume budget, preserve stable per-item identities and end-of-stream completeness; existing IDs REQ-0E13FA63FF0E43564BD0-813FFB0E44, REQ-0E13FA63FF0E43564BD0-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R127; L94: Use existing schema/catalog/model validation and transaction/security/stream/resource boundaries, not storage providers, WAL, numeric implementation or migration as a second effect owner. Normalize qualified bounded rows before passing a private stage to transaction. Missing source/mapping proof cannot activate a different importer or emit partial atomic success.; existing IDs TEST-0E13FA63FF0E43564BD0-5A1D7819C5 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R116; L76: A complete validated batch under the pinned mapping may advance to the transaction owner, whose authoritative outcome alone establishes a committed effect. Changed mapping or cancellation before atomic submission causes no committed prefix and drains attempt holds. After possible acceptance preserve the original batch and reconcile its pending outcome with the owner before retrying; isolated redacted rejects are not a commit record. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R134; L100: Under the named atomic mode receive two validated rows then rotate mapping before transaction stage, or cancel before submission in a separate case. Neither yields a committed prefix; the unchanged complete run forwards one owner-owned batch. Keep independent observed phase, source/mapping epochs and charged/held work records, with transaction receipt evidence distinct from pipeline status.; existing IDs TEST-0E13FA63FF0E43564BD0-5A1D7819C5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-0E13FA63FF0E43564BD0-813FFB0E44, REQ-0E13FA63FF0E43564BD0-6D2BA34116 and existing verification identifiers TEST-0E13FA63FF0E43564BD0-5A1D7819C5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped bounded stream and plan -> deterministic typed batches, checkpoint or explicit incomplete terminal.

Controlling and related design paths: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [source.contract.md](source.contract.md) · [bulk.contract.md](bulk.contract.md).

### Normative behaviour and paired acceptance

**REQ-0E13FA63FF0E43564BD0-R154-01.** Pipeline MUST preserve stable item identities at stage boundaries and MUST refuse reordered replay against pinned source.

**TEST-0E13FA63FF0E43564BD0-R154-01 (NotRun; verifies REQ-0E13FA63FF0E43564BD0-R154-01).** NotRun: Resume checkpoint with source items in altered order but same count; refuse mismatch, not silently relabel item identities.

**REQ-0E13FA63FF0E43564BD0-R154-02.** Pipeline MUST not declare complete before all promised end-of-stream evidence.

**TEST-0E13FA63FF0E43564BD0-R154-02 (NotRun; verifies REQ-0E13FA63FF0E43564BD0-R154-02).** NotRun: Inject source failure after first staged batch; emit incomplete terminal and return private scratch; no total publication success.

### Applicability and remaining decisions

Pipeline stages processing; transaction owner supplies accepted publish receipts.

**Open before D4:** Stream extent, stage accounting and source stability tests remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [154-multimodal-ingestion-and-range-integrity.md](../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [159-media-extract1-job-and-admission.md](../../../docs/implementation/159-media-extract1-job-and-admission.md) · [394-r058-ingestion-time-contract.md](../../../docs/implementation/394-r058-ingestion-time-contract.md).

**REQ-0E13FA63FF0E43564BD0-R165-01.** Pipeline MUST report clean declared input end independently of exhausted resource, source discontinuity and malformed following record; accepted private rows may not make an incomplete pipeline successful.

**TEST-0E13FA63FF0E43564BD0-R165-01 (NotRun; verifies REQ-0E13FA63FF0E43564BD0-R165-01).** NotRun: Process two valid records then abruptly terminate before the declared third; report incomplete with no committed-success claim, even if both staged rows normalize.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Represent progress with a private input coordinate and the exact admitted stage outputs; scheduling may pipeline work but cannot change the ordered owner boundary. A terminal stage rejection at coordinate k leaves k and later coordinates unacknowledged unless a separately qualified mode explicitly records rejected coordinate receipts. Resume begins from last verified durable coordinate, not last byte read.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [validation.contract.md](validation.contract.md) · [bulk.contract.md](bulk.contract.md) · [job_receipts.contract.md](../../samueldb-transaction/src/job_receipts.contract.md).

**REQ-0E13FA63FF0E43564BD0-R193-01.** Pipeline MUST distinguish consumed bytes, accepted rows and durable receipt coverage, and MUST NOT advance durable progress over an unresolved coordinate.

**TEST-0E13FA63FF0E43564BD0-R193-01 (NotRun; verifies REQ-0E13FA63FF0E43564BD0-R193-01).** Read rows A,B,C and validate A,C, reject or lose B result. Even if C stage is valid, contiguous durable coverage stops at A until B disposition is resolved under the declared mode. Zero completion claim from three consumed rows alone.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact ingestion source adapter, parser and durable job/transaction profile selection (including original receipt handling) remain outside completed baseline scope..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Rows-tsv-v1 from exact sealed original bytes; independently expected ordered schema mode (one nullable i128, stable row IDs). First complete parser pass validates every required row grammar and strictly increasing unique numeric row-ID, counts N checked; no skip/quarantine default. Exact EOF zero or final LF; malformed row causes whole candidate refusal. Prehold measured result Vec capacity N (fixed row records), actual capacity bound checked, second identical original pass fills ordered records; no growth or input rebinding. Debit actual per-byte parse/comparison again, refusal mid-pass returns no partial accepted vector; original source owner retained until cleanup. Positive complete owned rows distinct from durable acceptance/receipt count. Source consumed bytes and parsed row count private evidence, no provisionally accepted suffix or row-wise mutation. O(total bytes twice+N), fixed parser scratch+paid output.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [source.contract.md](source.contract.md) · [validation.contract.md](validation.contract.md).

**REQ-0E13FA63FF0E43564BD0-R196-01.** Pipeline MUST produce complete canonical ordered rows from same original sealed input, with exact count/closure and no partial success/resume-as-commit.

**TEST-0E13FA63FF0E43564BD0-R196-01 (NotRun; verifies REQ-0E13FA63FF0E43564BD0-R196-01).** IN-04: three valid ordered rows parsed positive; valid first then malformed later or duplicate/out-of-order row ID rejects whole; grant denied during second pass no returned partial rows. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure synthetic ingestion/stage/workflow fixture scope approval pending; live adapters, actual Schema/Transaction/processor, media trust, persistent receipts/CAS and authorized imports held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-ingestion/src/pipeline.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): INGEST-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-0E13FA63FF0E43564BD0-R197-01.** Preserve exact approved role crates/samueldb-ingestion/src/pipeline.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-0E13FA63FF0E43564BD0-R197-01 (NotRun; verifies REQ-0E13FA63FF0E43564BD0-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-ingestion/src/pipeline.contract.md membership and scope INGEST-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-0E13FA63FF0E43564BD0-R234-FIXTURE-01.** Two complete passes of original source, strict unique increasing row identities, reserve exact measured count before second pass, release partial output on refusal; no partial parse or commit. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-0E13FA63FF0E43564BD0-R234-FIXTURE-01 (NotRun in design; verifies REQ-0E13FA63FF0E43564BD0-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
