---
document_id: "SDB-DOC-CA42C0EE890762E3AE49"
title: "Durable embedded release: exact acceptance fixtures"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 159
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/59-durable-release-fixture-matrix"
contract_level: 3
design_path: "docs/implementation/59-durable-release-fixture-matrix.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CA42C0EE890762E3AE49-R159-01"]
test_ids: ["TEST-CA42C0EE890762E3AE49-R159-01"]
referenced_requirement_ids: []
prior_document_sha256: "aaf0bf16e97ff82167ce9c406dbda6cf8be74033c6e47f93019a14410abdf2e9"
source_revision: "Rev145"
coverage_status: "R159 G2-D1/D1C scoped durable reconciliation; D4 remains held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "afa83dcf01dc087dd92d334f25c73f3a660c50d067f876f6232c8194d1b6ef46"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-CA42C0EE890762E3AE49-R159-01","test":"TEST-CA42C0EE890762E3AE49-R159-01","status":"NotRun"}]
---

# Durable embedded release: exact acceptance fixtures
**Design-only matrix.** Inputs are synthetic and independent of Vimbai production data. Each scenario records source/profile/digest, fault schedule and exact outcome evidence. Use [identity](02-core-api-identities.md), [WAL decision reconciliation](56-terminal-outcome-and-wal-decision-format.md) and [recovery assumptions](57-restart-checkpoint-and-durability-evidence.md).
 
| ID | Setup / action | Exact required assertion |
|---|---|---|
| R11-01 | Open reference memory store and request durable profile; then open qualified disk fixture without host durability fact | Both refuse durable claim. Explicit volatile can return volatile outcome only under new allowed configuration before mutation. |
| R11-02 | Write scope A with wide int 9007199254740993, decimal 12.30 and exact rational 1/3 under permitted fields. Restore exact snapshot into new scoped target. | Coefficient/exponent and presentation scale, typed rational parts and receipt coverage match the approved equivalent scope. New writer ID distinct; original source unchanged. |
| R11-03 | Accept replayable Tx, sync complete Commit then cut connection before reply; re-open under qualified provider. | One verified visible mutation batch and authorized original outcome. Same key+digest returns same result, changed digest conflicts. No duplicate external dispatch or new commit. |
| R11-04 | Validation proves conflict, TxAbort record written but sync uncertain; crash before reply. | No data mutation. External result is Unknown until recovery confirms physical abort evidence. If verified, return same abort; if absent, not fresh admission on ambiguous retry. |
| R11-05 | Purge old resolved receipt after explicit retry-window closure while retaining expiry fence; caller repeats its former key. | Return Expired/Unknown as declared, never run a new operation in expired window. |
| R11-06 | Insert empty-range Serializable read in A then B inserts matching row during A; race a unique constraint. | Conflict or legal serialization; no both-commit history that violates the claimed predicate/constraint. Snapshot-mode behavior labeled separately. |
| R11-07 | New checkpoint/descriptor publication is interrupted; previous authority is intact and eligible retained log is present. | Readiness uses only verified authority + retained committed history. Bad highest valid descriptor or unknown required prefix stays not Ready. |
| R11-08 | Simulate a corrupted sealed log and known authenticated receipt ahead of last proven position. | Fail closed, preserve evidence; do not skip to a later marker or claim current/ready at earlier frontier. |
| R11-09 | Protect old snapshot/backup/outcome leases; pressure forces compaction attempt. | No reclaim past any necessary frontier. Explicit budget failure, no weakened durability or evicted unacknowledged outcome in recovery. |
| R11-10 | Begin staged backup, kill copy, then attempt restore without full logs/keys/matching scope. | No published verified backup, no mutation of source, target remains isolated/quarantined with specific reason. |
| R11-11 | Policy/session changes between bind, read, stage and commit; wrong tenant asks to resolve key. | Auth never rides cached template or leak-shaped error. No unauthorized visible rows, counts, receipts, side effects. |
| R11-12 | New or renamed Rust source path has no companion, dependency graph feature introduces unverified unsafe/native path. | Design gate blocks feature/release. No lowering lint or production security promise to get a build. |
| R11-13 | Earlier reader opens WAL requiring AbortEvidenceV1; qualified reader opens unknown protected file type. | Clearly reject unsupported required header/kind before modifying bytes. Do not guess compatible negotiation. |
| R11-14 | Interrupt authorized large exact numerical expansion, spill unavailable or canceled. | No falsely complete or truncated exact output, finite grants released, original data unchanged. |
 
Validate reference arithmetic/golden examples without claiming engine execution, then in future run unit and integrative tests on the named hardware/OS/provider profile. Inject deterministic process/POSIX-like storage errors separately from device power-cut tests. Report unsupported cases, incomplete observations and distinguishing test authority, not arbitrary blanket “100%”. Link [dossier](61-release-readiness-and-open-provider-gates.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L21: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L21: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L21: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L21: literal candidate | Review context |
| Recovery | L2: literal candidate | Review context |
| Serialization | L2: literal candidate | Review context |
| Compatibility | L2: literal candidate | Review context |
| Observability | L2: literal candidate | Review context |
| Testing | L1: Durable embedded release: exact acceptance fixtures | Review section |
| Acceptance criteria | L1: Durable embedded release: exact acceptance fixtures | Review section |
| Traceability | L2: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L2–24, Durable embedded release: exact acceptance fixtures; L3: **Design-only matrix.** Inputs are synthetic and independent of Vimbai production data. Each scenario records source/profile/digest, fault schedule and exact outcome evidence. Use [identity](02-core-api-identities.md), [WAL decision reconciliation](56-terminal-outcome-and-wal-decision-format.md) and [recovery assumptions](57-restart-checkpoint-and-durability-evidence.md). | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Bind matrix rows to exact profile/mode, selected target identity, provider tuple when applicable, source and fixture digest. Independent expected result is not actual observed result. Mode-1 D1 vectors may remain golden-only while mode-2 D1C runtime is blocked.

Controlling design references: [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](75-d1c-implementation-gates.md) · [92-d1c-provider-qualification-dossier.md](92-d1c-provider-qualification-dossier.md).

**REQ-CA42C0EE890762E3AE49-R159-01.** MUST prevent pooling matrix rows across mode, build or observation classes.

**TEST-CA42C0EE890762E3AE49-R159-01 (NotRun; verifies REQ-CA42C0EE890762E3AE49-R159-01).** Proposed NotRun: attach one model trace and one process fault observation from different cells to a D1C matrix row; neither qualifies a missing same-cell physical observation.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.
