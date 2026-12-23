---
document_id: "SDB-DOC-87E145077448B535435E"
title: "Rust contract: crates/samueldb-ingestion/src/import.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-ingestion/src/import.rs"
contract_level: 4
design_path: "crates/samueldb-ingestion/src/import.contract.md"
implementation_path: "crates/samueldb-ingestion/src/import.rs"
parent_contract: "docs/implementation/crates/ingestion.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-87E145077448B535435E-C6867AC191","REQ-87E145077448B535435E-7DB322AFFE","REQ-87E145077448B535435E-R154-01","REQ-87E145077448B535435E-R154-02","REQ-87E145077448B535435E-R165-01","REQ-87E145077448B535435E-R193-01","REQ-87E145077448B535435E-R196-01","REQ-87E145077448B535435E-R197-01"]
test_ids: ["TEST-87E145077448B535435E-1190F25CA0","TEST-87E145077448B535435E-82B97136A0","TEST-87E145077448B535435E-F61641013B","TEST-87E145077448B535435E-R154-01","TEST-87E145077448B535435E-R154-02","TEST-87E145077448B535435E-R165-01","TEST-87E145077448B535435E-R193-01","TEST-87E145077448B535435E-R196-01","TEST-87E145077448B535435E-R197-01"]
referenced_requirement_ids: ["F14","F36","F37","F61","P086","P088"]
prior_document_sha256: "aeb8062c697e026cfac04176a823f7c33faeee424409d543db0ac8153f258acf"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b592ca84a76030fc29a61dba26be172f41fcb658af6328c104561edef034ac7d"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-87E145077448B535435E-C6867AC191","REQ-87E145077448B535435E-7DB322AFFE"],"dependency":["TEST-87E145077448B535435E-F61641013B"],"verification":["TEST-87E145077448B535435E-F61641013B"]}}
paired_requirement_tests: [{"requirement":"REQ-87E145077448B535435E-R154-01","test":"TEST-87E145077448B535435E-R154-01","status":"NotRun"},{"requirement":"REQ-87E145077448B535435E-R154-02","test":"TEST-87E145077448B535435E-R154-02","status":"NotRun"},{"requirement":"REQ-87E145077448B535435E-R165-01","test":"TEST-87E145077448B535435E-R165-01","status":"NotRun"},{"requirement":"REQ-87E145077448B535435E-R193-01","test":"TEST-87E145077448B535435E-R193-01","status":"NotRun"},{"requirement":"REQ-87E145077448B535435E-R196-01","test":"TEST-87E145077448B535435E-R196-01","status":"NotRun"},{"requirement":"REQ-87E145077448B535435E-R197-01","test":"TEST-87E145077448B535435E-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact ingestion source adapter, parser and durable job/transaction profile selection (including original receipt handling) remain outside completed baseline scope."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure synthetic ingestion/stage/workflow fixture scope approval pending; live adapters, actual Schema/Transaction/processor, media trust, persistent receipts/CAS and authorized imports held."}
approved_design_scopes: ["INGEST-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-ingestion/src/import.rs

**Revision 044 P088:** [Candidate refinement](../../../docs/implementation/264-p088-import-replay-and-receipts.md). Existing authority remains controlling.

**Revision 043 P086:** [Candidate refinement](../../../docs/implementation/246-p086-versioned-interchange.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-ingestion/src/import.rs` · **Owner:** [ingestion authority](../../../docs/implementation/crates/ingestion.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F36](../../../docs/implementation/features/F36.md), [F37](../../../docs/implementation/features/F37.md), [F61](../../../docs/implementation/features/F61.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified source manifest, approved schema mapping and scoped import identity → staged plan and durable publication disposition.

This file operates inside the ingestion boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind mapping/version/digest, distinguish transaction-wide staged namespace publication from per-batch streaming ownership, and replay only matching prior receipt.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
MappingUnapproved or OutcomeUnknown leaves job visibly incomplete and does not claim all-or-nothing batch-mode publication.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Choose batch mode, fail second batch and verify first recorded success plus explicit job incompleteness; choose atomic staging and verify no visible partial namespace.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Interrupted exact range import (R073)

Resolve a lost range response through authorized lookup of its original identity; no resegmentation or new key. Final verdict proves all required receipt identities and digests in plan order, not summed counts. Checkpointed mode may retain visible completed ranges after cancellation; report only verified authorized applied coverage, never claim whole-job rollback or completion.

## Source-stable ingest and extraction (R081)

Choose the documented atomic staged-namespace mode or independently committed streaming batch mode at admission. A missing final range blocks atomic success and publication; in streaming mode preserve prior batch receipts but do not label the entire source complete. Destination manifest/profile changes require re-admission, not silent coercion.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenImport accepts target scope, authorized exact manifest/map/epoch and named atomic versus qualified checkpointed mode. Freeze these into scoped original import identity; equal replay resolves prior stage/effect and divergent mode or digest conflicts. Closing processing while a required range is absent cannot produce successful completion; keep remaining ranges and terminal evidence separate.

## Paired interface R090 · F14

[Integration rule F14](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f14) · [Counterpart](../../../crates/samueldb-ingestion/src/bulk.contract.md).

F14 consumer of ingestion/src/bulk: verify complete scope-bound expected cover before atomic whole-job sealing under owning transaction; separately document checkpointed range receipts for that qualified mode. Missing final range refuses atomic activation even when record counts match a prior import. In checkpointed mode already-authorized prior effects and receipts stand without implying all-or-nothing rollback.

## Implementation acceptance R094-ROOT-23

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-23. Given declared exact required ranges [0,10) and [10,20), first stage both and verify continuous original cover. Repeat first range with same identity; count it once and prove still not ready until second arrives. Substituting [9,19) does not qualify despite matching byte counts. Atomic import publishes nothing before complete validation; the separately qualified checkpointed case can retain an original per-range receipt without declaring whole-job success.

## End-to-end schedule R098-T07-3

[Implementation schedule T07](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t07) · [Step 1](../../../crates/samueldb-ingestion/src/source.contract.md#end-to-end-schedule-r098-t07-1) · [Step 2](../../../crates/samueldb-ingestion/src/bulk.contract.md#end-to-end-schedule-r098-t07-2). Documentary acceptance only; not executed.

T07 · Step 3 of 3, publish under authorized original plan. Compare exact source coverage, target scope/epoch and frozen mode before effect. Positive atomic terminal and rows publish together; interruption after durable decision resolves original import identity. Negative missing last range leaves no active result/receipt; separately specified checkpointed mode can retain prior range receipts but cannot label whole-source success.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

In R098-T07 stage the covered source and suspend before publication; change the bound target epoch after all bytes otherwise validate. Observe authoritative target rows and original source binding separately from importer status. Positive emits once under matched authority; stale case must not publish a prefix, retag the source or advance its resume marker.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Take the sealed complete source coverage, authorized target mapping/fence and bounded batch from their owners. Verify source revision and target epoch before opening the encompassing publication operation. Return only authoritative scoped terminal disposition; on stale mapping or incomplete coverage refuse rather than committing a prefix in atomic mode or reporting completion from staged bytes.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

An exact complete authorized stage may submit one expected publication; stale target epoch or invalid source member proof refuses before effect and releases only private staging. If handoff may already have reached the effect owner but confirmation is missing, preserve original intent/lineage for scoped lookup. An automatic resubmit, prefix commit or source checkpoint update cannot pretend known success.

## Master clause reconciliation R120 M26-003

[Pinned master clause M26-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1183-L1183) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m26-003). Reviewed-partial; design only, runtime NotRun.

For schema migrations, bind the approved mapping and exact source member proof to the target catalog generation before offering a complete private stage for publication. A changed target schema refuses before target effects; compare-through success cannot be asserted until the authoritative migration/transaction owner confirms the original scoped operation.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

The independently scoped logical import route, including the P086/P088 candidates only if separately qualified, needs exact artifact/mapping and pinned target catalog plus original terminal receipt evidence. Stale mapping or replay that writes twice blocks release. Keep import inactive and the target untouched on refusal; requalify the exact target and resolve uncertain original publication before retrying.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the allowed schema/catalog and security seams to verify the approved mapping, target epoch and operation scope before invoking transaction-owned publication. No direct backup restore, storage engine or WAL dependency may reinterpret logical intake as physical installation. If verification or original effect proof is missing, refuse or preserve uncertainty rather than retry as a different install.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Offer a complete scoped logical import of two typed members against target schema generation 5; advance it to 6 before authorized handoff in a control. Require no stage publication from stale proof and no source checkpoint change. Retain immutable mapping and target epoch evidence plus transaction owner's original receipt/attempt counters separately from intake reports.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R128 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R110 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-ingestion/src/import.rs | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R087 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | L73: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L75: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R125 | Review section |
| Observability | L63: Implementation sign-off evidence R105 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L35: Source-stable ingest and extraction (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-87E145077448B535435E-C6867AC191 | 16 | requirement_group |
| REQ-87E145077448B535435E-7DB322AFFE | 21 | requirement_group |
| TEST-87E145077448B535435E-1190F25CA0 | 26 | evidence_group |
| TEST-87E145077448B535435E-82B97136A0 | 63 | evidence_group |
| TEST-87E145077448B535435E-F61641013B | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/ingestion.md](../../../docs/implementation/crates/ingestion.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R087; L44: OpenImport accepts target scope, authorized exact manifest/map/epoch and named atomic versus qualified checkpointed mode. Freeze these into scoped original import identity; equal replay resolves prior stage/effect and divergent mode or digest conflicts. Closing processing while a required range is absent cannot produce successful completion; keep remaining ranges and terminal evidence separate. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Bind mapping/version/digest, distinguish transaction-wide staged namespace publication from per-batch streaming ownership, and replay only matching prior receipt.; existing IDs REQ-87E145077448B535435E-C6867AC191, REQ-87E145077448B535435E-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R128; L98: Use the allowed schema/catalog and security seams to verify the approved mapping, target epoch and operation scope before invoking transaction-owned publication. No direct backup restore, storage engine or WAL dependency may reinterpret logical intake as physical installation. If verification or original effect proof is missing, refuse or preserve uncertainty rather than retry as a different install.; existing IDs TEST-87E145077448B535435E-F61641013B | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R114; L80: An exact complete authorized stage may submit one expected publication; stale target epoch or invalid source member proof refuses before effect and releases only private staging. If handoff may already have reached the effect owner but confirmation is missing, preserve original intent/lineage for scoped lookup. An automatic resubmit, prefix commit or source checkpoint update cannot pretend known success. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R134; L104: Offer a complete scoped logical import of two typed members against target schema generation 5; advance it to 6 before authorized handoff in a control. Require no stage publication from stale proof and no source checkpoint change. Retain immutable mapping and target epoch evidence plus transaction owner's original receipt/attempt counters separately from intake reports.; existing IDs TEST-87E145077448B535435E-F61641013B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-87E145077448B535435E-C6867AC191, REQ-87E145077448B535435E-7DB322AFFE and existing verification identifiers TEST-87E145077448B535435E-F61641013B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Verified source and approved mapping plus scoped operation identity -> staged atomic or per-batch import publication disposition.

Controlling and related design paths: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [bulk.contract.md](bulk.contract.md) · [validation.contract.md](validation.contract.md).

### Normative behaviour and paired acceptance

**REQ-87E145077448B535435E-R154-01.** Import MUST preserve distinction between namespace atomic publication and streaming batch visibility.

**TEST-87E145077448B535435E-R154-01 (NotRun; verifies REQ-87E145077448B535435E-R154-01).** NotRun: Abort atomic stage before its single publication; no destination rows visible, compared with batch mode where accepted first batch remains.

**REQ-87E145077448B535435E-R154-02.** Import MUST refuse stale mapping identity on resume before applying additional data.

**TEST-87E145077448B535435E-R154-02 (NotRun; verifies REQ-87E145077448B535435E-R154-02).** NotRun: After first acknowledged batch, replace mapping version while keeping source bytes fixed; resume same operation refuses, first receipt unchanged.

### Applicability and remaining decisions

Ingestion owns plan and staged disposition; transaction/catalog own durable publication.

**Open before D4:** Idempotency and mode-specific fault evidence remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [154-multimodal-ingestion-and-range-integrity.md](../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [159-media-extract1-job-and-admission.md](../../../docs/implementation/159-media-extract1-job-and-admission.md) · [394-r058-ingestion-time-contract.md](../../../docs/implementation/394-r058-ingestion-time-contract.md).

**REQ-87E145077448B535435E-R165-01.** Import MUST bind the original job, source manifest, mapping and mode through resolution. A whole-import completion requires positively verified expected end and exact durable publication; per-batch mode can report only exact receipt-bearing prefix plus unresolved suffix.

**TEST-87E145077448B535435E-R165-01 (NotRun; verifies REQ-87E145077448B535435E-R165-01).** NotRun: Input declares three rows, first two are valid, third revised source appears after unknown B2; neither whole-import completion nor resumed source substitution occurs, prior verified receipt still intact.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Partition import authority into source capture, approved mapping plan, stable operation identity, and publication owner receipt. A mapping produced in preview remains inert until the exact source and target bindings and mode are re-admitted. If the source changes after preview, retain original plan for diagnosis but require a new approved identity before staging; a lost publication reply must resolve the old identity first.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [source.contract.md](source.contract.md) · [validation.contract.md](validation.contract.md) · [job_receipts.contract.md](../../samueldb-transaction/src/job_receipts.contract.md).

**REQ-87E145077448B535435E-R193-01.** Import MUST refuse changed source or mapping identity before new staging, and distinguish unresolved prior publication from a new authorized job.

**TEST-87E145077448B535435E-R193-01 (NotRun; verifies REQ-87E145077448B535435E-R193-01).** Preview source S epoch 3 mapping M target T. Change source to epoch 4 without changing schema or row count, then request Apply under old approval. Zero new stage/commit. For matching epoch 3 with lost reply, query original operation owner; do not submit new work.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact ingestion source adapter, parser and durable job/transaction profile selection (including original receipt handling) remain outside completed baseline scope..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Pure import preparation accepts exact complete parsed-row fixture with stable source capture identity and generation, explicit independently admitted target fixture schema (one nullable i128), target identity and plan/batch mode. Validate exact matching source/target/mapping context; build complete batch plan and return immutable ImportCandidate with original source and fixed copied row/batch evidence, not real target rows. Complete typed fixture conversion is identity; unknown field/type/mapping mode refuses before staging. Same source identity cannot silently rebind after preview; independent target fixture changed means fresh plan required. Zero rows closed result valid. No actual writer, publication, job receipt or durable progress; actual migration/transaction owner outside. Separate charged buffers and terminal cleanup.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [pipeline.contract.md](pipeline.contract.md) · [bulk.contract.md](bulk.contract.md).

**REQ-87E145077448B535435E-R196-01.** Pure import preparation MUST positively construct exact matching complete fixture candidate without acquiring/claiming target write or durable receipt.

**TEST-87E145077448B535435E-R196-01 (NotRun; verifies REQ-87E145077448B535435E-R196-01).** IN-06: same-source valid 3 rows and matching schema yields 3-row candidate; changed generation or extra mapped field refuses, no target mutation. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure synthetic ingestion/stage/workflow fixture scope approval pending; live adapters, actual Schema/Transaction/processor, media trust, persistent receipts/CAS and authorized imports held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-ingestion/src/import.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): INGEST-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-87E145077448B535435E-R197-01.** Preserve exact approved role crates/samueldb-ingestion/src/import.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-87E145077448B535435E-R197-01 (NotRun; verifies REQ-87E145077448B535435E-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-ingestion/src/import.contract.md membership and scope INGEST-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-87E145077448B535435E-R234-FIXTURE-01.** Exact complete parsed-source identity and independently supplied target mapping context, stage copied rows and batches under charged grant; target-generation mismatch/unknown mapping refuses, no target writer. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-87E145077448B535435E-R234-FIXTURE-01 (NotRun in design; verifies REQ-87E145077448B535435E-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
