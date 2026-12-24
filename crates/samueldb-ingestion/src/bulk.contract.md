---
document_id: "SDB-DOC-854473BB90BF58634784"
title: "Rust contract: crates/samueldb-ingestion/src/bulk.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-ingestion/src/bulk.rs"
contract_level: 4
design_path: "crates/samueldb-ingestion/src/bulk.contract.md"
implementation_path: "crates/samueldb-ingestion/src/bulk.rs"
parent_contract: "docs/implementation/crates/ingestion.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-854473BB90BF58634784-813FFB0E44","REQ-854473BB90BF58634784-6D2BA34116","REQ-854473BB90BF58634784-R154-01","REQ-854473BB90BF58634784-R154-02","REQ-854473BB90BF58634784-R165-01","REQ-854473BB90BF58634784-R193-01","REQ-854473BB90BF58634784-R196-01","REQ-854473BB90BF58634784-R197-01"]
test_ids: ["TEST-854473BB90BF58634784-A2E94225D0","TEST-854473BB90BF58634784-937C5C40E8","TEST-854473BB90BF58634784-5A1D7819C5","TEST-854473BB90BF58634784-R154-01","TEST-854473BB90BF58634784-R154-02","TEST-854473BB90BF58634784-R165-01","TEST-854473BB90BF58634784-R193-01","TEST-854473BB90BF58634784-R196-01","TEST-854473BB90BF58634784-R197-01"]
referenced_requirement_ids: ["F14","F36","F37","F61"]
prior_document_sha256: "7d77ec417252910416e97361e6a815842262452289e684fa3e39edd4743eb074"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "22148dd9c877a0e4c2af92c40c1e054ca9f41af1f8a995600ca12e3e30122b6a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-854473BB90BF58634784-813FFB0E44","REQ-854473BB90BF58634784-6D2BA34116"],"dependency":["TEST-854473BB90BF58634784-5A1D7819C5"],"verification":["TEST-854473BB90BF58634784-5A1D7819C5"]}}
paired_requirement_tests: [{"requirement":"REQ-854473BB90BF58634784-R154-01","test":"TEST-854473BB90BF58634784-R154-01","status":"NotRun"},{"requirement":"REQ-854473BB90BF58634784-R154-02","test":"TEST-854473BB90BF58634784-R154-02","status":"NotRun"},{"requirement":"REQ-854473BB90BF58634784-R165-01","test":"TEST-854473BB90BF58634784-R165-01","status":"NotRun"},{"requirement":"REQ-854473BB90BF58634784-R193-01","test":"TEST-854473BB90BF58634784-R193-01","status":"NotRun"},{"requirement":"REQ-854473BB90BF58634784-R196-01","test":"TEST-854473BB90BF58634784-R196-01","status":"NotRun"},{"requirement":"REQ-854473BB90BF58634784-R197-01","test":"TEST-854473BB90BF58634784-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact ingestion source adapter, parser and durable job/transaction profile selection (including original receipt handling) remain outside completed baseline scope."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure synthetic ingestion/stage/workflow fixture scope approval pending; live adapters, actual Schema/Transaction/processor, media trust, persistent receipts/CAS and authorized imports held."}
approved_design_scopes: ["INGEST-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-ingestion/src/bulk.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-ingestion/src/bulk.rs` · **Owner:** [ingestion authority](../../../docs/implementation/crates/ingestion.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F36](../../../docs/implementation/features/F36.md), [F37](../../../docs/implementation/features/F37.md), [F61](../../../docs/implementation/features/F61.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized staged chunks, declared batch boundaries and durable idempotency evidence → verified resumable batch receipts.

This file operates inside the ingestion boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate ordered bounds and reconcile attempted effects by exact batch ID/digest before retransmission; committed batch evidence comes only from transaction.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
BatchIdentityMismatch or ResourceExhausted cannot publish the unprocessed suffix or repeat committed rows.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Disconnect after batch 3 commit, resume and verify same receipt for batch 3 without reinsertion, then continue batch 4.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Interrupted exact range import (R073)

Bind each range decision to original job generation and planned range ordinal, source span/digest, mapping and schema epoch, precise effect digest/count and committed outcome. Store effects and the matching RangeApplied receipt atomically. A successful upload stage or visible similar target row is not the receipt.

## Source-stable ingest and extraction (R081)

Derive scoped batch identity from admitted source and ordinal interval plus immutable mapping/boundary evidence. If a previously attempted interval has an unresolved disposition, keep it pending rather than generating a new ID. Reusing it with changed canonical rows fails; an authorized exact retry resolves the original receipt.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

SealRanges accepts ordered per-range identity, exact admitted offset/length/digest and verified stage proofs. Compare each next start to previous end and prove complete cover before requesting terminal publication. Two exact replays of range 0–10 count once; overlap 9–20 cannot replace required 10–20. In separately qualified checkpointed mode, already committed ranges retain receipts while overall import may be incomplete.

## Paired interface R090 · F14

[Integration rule F14](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f14) · [Counterpart](../../../crates/samueldb-ingestion/src/import.contract.md).

F14 producer for ingestion/src/import: deliver exact ordered stage coverage, original authorized source identity and one proof per range. A completed exact duplicate reports the original range receipt only; overlap divergence fails, and range success is not completion of the whole source. Fixture [0,5) twice with required [5,10) missing cannot yield a completion witness.

## Implementation acceptance R095-ROOT-26

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-26. Submit certified range [0,8) twice with identical source and canonical digest, then [8,13) under same immutable plan. Expect two effective stage references and exact full cover [0,13), not three effects. Substitute equal-length [7,12) or altered first digest under reused slot and refuse seal. Atomic publication remains absent until separate admissible commit; retain stage evidence as profile requires.

## End-to-end schedule R098-T07-2

[Implementation schedule T07](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t07) · [Step 1](../../../crates/samueldb-ingestion/src/source.contract.md#end-to-end-schedule-r098-t07-1) · [Step 3](../../../crates/samueldb-ingestion/src/import.contract.md#end-to-end-schedule-r098-t07-3). Documentary acceptance only; not executed.

T07 · Step 2 of 3, seal continuous original range list. Positive case both exact ranges verify; halfway retry of first range supports only existing stage receipt with matching digest. Negative altered [2,6) overlap or replaced file's exact byte count must not seal. Do not charge duplicate retained ownership; staging never installs rows or deletes the original source.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R098-T07 independently inspect the private bounded batch against exact span coverage before handing it to publication. Supply a duplicate second span in place of [3,7), not just a gross count mismatch. Reject gap/overlap even if total length or count appears right; verify no receipt is staged for the malformed corpus and the private grants return to the owning operation only.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Bind one exact bounded source inventory and the declared batch identity. Check exact contiguous typed members against their source before reserving or transferring the private staged coverage evidence to import. A missing or duplicate range blocks the complete handoff regardless of matching total byte counts; spill or held storage stays private until actual authorized adoption.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

An exact contiguous source inventory with unique typed members can transfer complete private batch coverage to import, not publication authority. A gap or duplicate refuses completeness despite equal total bytes; cancellation before adoption releases only this batch's spill and reservations. Rebuild from verified source coverage with the declared identity, and check the owning import boundary before replay if adoption may have occurred.

## Master clause reconciliation R120 M05-027

[Pinned master clause M05-027](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L120-L120) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m05-027). Reviewed-partial; design only, runtime NotRun.

Use the resource owner's configured and observable byte, member and spill grants before accepting bulk inventory. Counts are accounting, not proof of membership: compare exact typed positions, uniqueness and contiguous coverage against the pinned source before passing a private batch to import. Missing range or exhausted grant refuses completion without publishing any prefix.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

The optional bounded bulk-ingestion route needs ingestion-owned contiguous source inventory proof and resource-owned byte, member and spill grants before exact typed staging. Equal size with duplicated/missing ranges or a published partial batch blocks release. Keep bulk disabled without changing G1-V typed writes; requalify exact input coverage and original-operation adoption separately before enabling.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use typed model/schema and resource admission alongside the pinned source inventory to bound unique contiguous batch members. Do not add a raw storage or WAL dependency to stage via an unqualified writer or infer publication from spill completion. Transaction authority alone decides adoption; incomplete coverage or unavailable grant blocks the private-stage handoff.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Use approved source revision R with members 1, 2 and 3; feed sequence 1, 1, 3 with the same total bytes in the control. Only exact ordered unique coverage qualifies private batch completion, not target adoption. Retain independent source inventory, received extent and resource/stage disposition, with transaction-owner counters showing no published prefix.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L63: literal candidate | Review context |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R125 | Review section |
| Observability | L59: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: Source-stable ingest and extraction (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-854473BB90BF58634784-813FFB0E44 | 12 | requirement_group |
| REQ-854473BB90BF58634784-6D2BA34116 | 17 | requirement_group |
| TEST-854473BB90BF58634784-A2E94225D0 | 22 | evidence_group |
| TEST-854473BB90BF58634784-937C5C40E8 | 59 | evidence_group |
| TEST-854473BB90BF58634784-5A1D7819C5 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/ingestion.md](../../../docs/implementation/crates/ingestion.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R087; L40: SealRanges accepts ordered per-range identity, exact admitted offset/length/digest and verified stage proofs. Compare each next start to previous end and prove complete cover before requesting terminal publication. Two exact replays of range 0–10 count once; overlap 9–20 cannot replace required 10–20. In separately qualified checkpointed mode, already committed ranges retain receipts while overall import may be incomplete. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate ordered bounds and reconcile attempted effects by exact batch ID/digest before retransmission; committed batch evidence comes only from transaction.; existing IDs REQ-854473BB90BF58634784-813FFB0E44, REQ-854473BB90BF58634784-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R128; L94: Use typed model/schema and resource admission alongside the pinned source inventory to bound unique contiguous batch members. Do not add a raw storage or WAL dependency to stage via an unqualified writer or infer publication from spill completion. Transaction authority alone decides adoption; incomplete coverage or unavailable grant blocks the private-stage handoff.; existing IDs TEST-854473BB90BF58634784-5A1D7819C5 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R116; L76: An exact contiguous source inventory with unique typed members can transfer complete private batch coverage to import, not publication authority. A gap or duplicate refuses completeness despite equal total bytes; cancellation before adoption releases only this batch's spill and reservations. Rebuild from verified source coverage with the declared identity, and check the owning import boundary before replay if adoption may have occurred. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R134; L100: Use approved source revision R with members 1, 2 and 3; feed sequence 1, 1, 3 with the same total bytes in the control. Only exact ordered unique coverage qualifies private batch completion, not target adoption. Retain independent source inventory, received extent and resource/stage disposition, with transaction-owner counters showing no published prefix.; existing IDs TEST-854473BB90BF58634784-5A1D7819C5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-854473BB90BF58634784-813FFB0E44, REQ-854473BB90BF58634784-6D2BA34116 and existing verification identifiers TEST-854473BB90BF58634784-5A1D7819C5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized staged chunks and declared batch boundaries -> durable resumable receipts from transaction owner.

Controlling and related design paths: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [import.contract.md](import.contract.md) · [source.contract.md](source.contract.md).

### Normative behaviour and paired acceptance

**REQ-854473BB90BF58634784-R154-01.** Bulk runner MUST bind durable batch outcome to matching original batch ID and digest.

**TEST-854473BB90BF58634784-R154-01 (NotRun; verifies REQ-854473BB90BF58634784-R154-01).** NotRun: After batch 3 committed, retry ID3 with edited chunk bytes; mismatch refusal and no insertion.

**REQ-854473BB90BF58634784-R154-02.** Bulk runner MUST not publish later suffix beyond qualified boundaries when quota exhausted.

**TEST-854473BB90BF58634784-R154-02 (NotRun; verifies REQ-854473BB90BF58634784-R154-02).** NotRun: Budget permits first two batches only; record only verified receipts for 1–2, batch 3 remains unprocessed and job incomplete.

### Applicability and remaining decisions

Bulk owns resumable orchestration, never transaction commitment.

**Open before D4:** Actual durable receipt lookup and batch-boundary tests remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [154-multimodal-ingestion-and-range-integrity.md](../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [159-media-extract1-job-and-admission.md](../../../docs/implementation/159-media-extract1-job-and-admission.md) · [394-r058-ingestion-time-contract.md](../../../docs/implementation/394-r058-ingestion-time-contract.md).

**REQ-854473BB90BF58634784-R165-01.** Bulk MUST resume only after contiguous exact associated terminal receipts in source ordinal order, and resolve the original outstanding identity before selecting a successor batch; unavailable, divergent or denied receipt is not retry permission.

**TEST-854473BB90BF58634784-R165-01 (NotRun; verifies REQ-854473BB90BF58634784-R165-01).** NotRun: B1 committed, B2 reply lost, B3 staged; verified B1 and syntactically valid B3 cannot authorize B3 publication or B2 reexecution, and only original B2 receipt may resolve.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Keep ordered expected batch boundaries as a private admission inventory; completion advances only through a contiguous prefix of owner-confirmed batch receipts. Pre-admit enough staging and accounting for the next whole boundary before consuming it; do not split a logical batch because storage pressure arrives mid-unit. On interruption, resolve the original batch identity and preserve staged/unknown evidence rather than restart a new job.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [job_receipts.contract.md](../../samueldb-transaction/src/job_receipts.contract.md) · [pipeline.contract.md](pipeline.contract.md).

**REQ-854473BB90BF58634784-R193-01.** Bulk progress MUST advance by exactly the admitted batch boundary whose durable owner receipt resolves, never by record count or visible suffix.

**TEST-854473BB90BF58634784-R193-01 (NotRun; verifies REQ-854473BB90BF58634784-R193-01).** Bounds B1=records 1–3 and B2=4–6; B1 committed and reply lost, B2 quota denied. Resolve B1 using original identity, resume at B2 only after entitlement, and show no split B2, duplicate B1 append, or acknowledged prefix beyond 3.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact ingestion source adapter, parser and durable job/transaction profile selection (including original receipt handling) remain outside completed baseline scope..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Positive pure batch plan over complete validated N-row fixture and caller-admitted batch size K>0, no arbitrary global semantic ceiling. Partition index interval [0,N): start0; next end=start+min(K,N−start) checked; each positive span maps exact original ordered row IDs and immutable source/plan identity. Expected batch count N//K+indicator(N%K!=0), zero N produces zero batch descriptors only on verified empty source. Prehold measured descriptor count Vec, deterministic fill; no partial batch beyond admitted cardinality. Separate closed supplied synthetic job receipts may reconcile contiguous confirmed progress via exact batch identity, digest/coordinate binding independently provided (no real receipt creation); until durable owner receipt, descriptor is staged plan only. No source mutation, transaction call or silent splitting due quota.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [pipeline.contract.md](pipeline.contract.md).

**REQ-854473BB90BF58634784-R196-01.** Bulk planner MUST create deterministic complete nonoverlapping batch boundaries under exact original parsed input and no implied durable acceptance.

**TEST-854473BB90BF58634784-R196-01 (NotRun; verifies REQ-854473BB90BF58634784-R196-01).** IN-05: N7,K3→[0,3),[3,6),[6,7), N0 zero; K0 refusal, resource denial on later descriptor no complete batch plan. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure synthetic ingestion/stage/workflow fixture scope approval pending; live adapters, actual Schema/Transaction/processor, media trust, persistent receipts/CAS and authorized imports held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-ingestion/src/bulk.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): INGEST-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-854473BB90BF58634784-R197-01.** Preserve exact approved role crates/samueldb-ingestion/src/bulk.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-854473BB90BF58634784-R197-01 (NotRun; verifies REQ-854473BB90BF58634784-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-ingestion/src/bulk.contract.md membership and scope INGEST-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-854473BB90BF58634784-R234-FIXTURE-01.** Produce complete checked contiguous fixed batch boundaries, admit K>0, zero complete input valid; scope synthetic receipt reconciliation to exact complete prefix with independent expected original records and increasing coordinates, no actual receipt. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-854473BB90BF58634784-R234-FIXTURE-01 (NotRun in design; verifies REQ-854473BB90BF58634784-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
