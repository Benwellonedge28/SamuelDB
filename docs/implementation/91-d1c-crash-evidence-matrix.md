---
document_id: "SDB-DOC-F73FA9D6123121B1A455"
title: "D1C crash and acknowledgement evidence matrix"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/91-d1c-crash-evidence-matrix"
contract_level: 3
design_path: "docs/implementation/91-d1c-crash-evidence-matrix.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F73FA9D6123121B1A455-R159-01","REQ-F73FA9D6123121B1A455-R160-01"]
test_ids: ["TEST-F73FA9D6123121B1A455-R159-01","TEST-F73FA9D6123121B1A455-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "60fee996ed07b4506b9bea0e44ba9f311348c2e357db2d798bd0b7b25dd87025"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "03ca36e5b3c091378d0a6c0dff6a07c6f9a98b6adbce80e2be37b1e644291b37"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-F73FA9D6123121B1A455-R159-01","test":"TEST-F73FA9D6123121B1A455-R159-01","status":"NotRun"},{"requirement":"REQ-F73FA9D6123121B1A455-R160-01","test":"TEST-F73FA9D6123121B1A455-R160-01","status":"NotRun"}]
---

# D1C crash and acknowledgement evidence matrix

**Revision 052:** [Scoped design refinement](355-r052-durable-implementation-handoff.md); applies only to the named first profiles.

**Design oracle, not a tested engine or filesystem.** This matrix separates known caller receipt, physical persistence and ordinary readiness. Its abstract fault enumeration checks monotonic invariants only; bit-level examples stay in [D1 fixtures](67-g2-durable-golden-vectors.md) and [typed D1C fixtures](74-d1c-semantic-vectors.md).

## State dimensions

- **Terminal bytes:** absent, partial uncommitted, complete validated, or corrupt/ambiguous required history. A complete record may exist before any success acknowledgment. Missing bytes cannot prove non-admission. A verified abort applies only to its authorized retry scope and never changes data position.
- **Slot authority:** older selected, newer selected+complete, newer independently established but missing required data, or selection unprovable. An older valid slot does not license a fallback that would lose required history. Staged candidates not referenced by either authority do not become authoritative by existing.
- **Terminal response:** not sent, UnknownOutcome, or known scoped result after verified barrier and ordinary publication. Response transport is not the transaction authority.
- **Fence and reopen:** exclusive provider admission before any file mutation; complete-but-not-proven bytes require recovery barrier before reporting durable Resolve; partial physical suffix remains quarantined for ordinary append in this candidate. Refusal does not destroy evidence.

## Controlled fault cases

| Case | Inject at | Expected outcome |
|---|---|---|
| P01 | Immediately before terminal-frame submission | No terminal effects. Prior durable decisions remain; first-call NotAdmitted requires positive proof no accepted retry reservation/effect happened. |
| P02 | After a short write of terminal frame, before known barrier | Unknown if admitted. Required frontier absence/mismatch refuses Ready. Definitively nonterminal partial suffix can be described as incomplete, but does not qualify ordinary append resumption here. |
| P03 | After complete Commit bytes become readable, sync fails/returns uncertain | Return UnknownOutcome and fence. If bytes survive and recovered persistence/identity is verified, apply once and Resolve committed. Readable cache without a re-established barrier is not durable proof. |
| P04 | After verified file barrier, before operation state or response publication | On reopen recover complete decision exactly once; old caller may see timeout. No abort may contradict a persisted commit. |
| P05 | After known abort publication, before abort-only WAL retirement | Retry resolves definitely aborted in scope after restart; physical coverage contains it while logical commit position is unchanged. |
| P06 | After sealing old WAL, before valid successor slot exists | Only a qualified older authority with intact chain may be selected. Its active file is terminally sealed and must never be appended to. Re-publish verified successor before write admission. |
| P07 | After creating new active header and file sync but before WAL parent barrier | No acknowledged append in new file. Do not select a manifest referencing a file whose required reachability cannot be established. |
| P08 | After slot replacement but before the root directory barrier | Captured state may yield older or newer authority if qualified/preserved. Never acknowledge a new writer admitted through uncertain slot publication. |
| P09 | Valid higher slot but missing referenced manifest, catalog record or retained outcome | Quarantine, no fallback to superficially older clean root. Keep files unchanged for diagnostics. |
| P10 | After newer checkpoint barrier, old backup/reader pin still live | Keep old anchors and outcome coverage until last blocking pin releases; deferred reclaim is not a lost recovery guarantee. |
| P11 | Two opens race; lock owner terminates with I/O in flight | At most one qualified mutator. Do not create a second writer until the provider proves prior I/O can no longer change the root. |
| P12 | Independently known acknowledged commit or abort fails media verification after loss | Refuse ordinary readiness. Report missing required evidence or provider-contract failure, not successful rollback or verified loss-free recovery. |

## Enumerated abstract oracle

The documentary check enumerates two small spaces with booleans for barrier, recovery barrier, acknowledgement, required evidence, verified predecessor, valid successor and referenced-object completeness. Counts describe abstract logical combinations, not real experiments. Inadmissible states include success without required prior barrier or without a complete/readable terminal at receipt issuance. “Provider violation” is an explicit post-restart state when acknowledged required history is missing or damaged; it is never counted as qualified readiness.

| Abstract result category | Combinations |
|---|---:|
| No new decision proven; no historical absence claim | 6 |
| Prior-state combination excluded | 38 |
| Required or incomplete evidence; no ordinary append | 8 |
| Readable terminal without persistence proof; remain unknown | 1 |
| Verified decision recoverable | 5 |
| Known result has missing/damaged required evidence; quarantine | 6 |
| Unresolved authority; no ordinary readiness | 6 |
| Required successor unavailable or unproven; quarantine | 14 |
| Valid higher descriptor with missing required contents; quarantine | 4 |
| Verified successor with required reachable objects | 4 |
| Older authority only with proven required retained chain | 4 |

Future engine tests cut before/after every physical write/counted byte, file barrier, atomic namespace replace, metadata barrier and state publication. Repeat under independently modeled loss of process memory and then measured power-loss scenarios on an approved test host. A CRC can detect accidental corruption; it does not establish authenticity, previous unacknowledged state, or an intact durability contract.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L10: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L5: literal candidate | Review context |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L9: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L9: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L1: D1C crash and acknowledgement evidence matrix | Review section |
| Testing | L1: D1C crash and acknowledgement evidence matrix | Review section |
| Acceptance criteria | L1: D1C crash and acknowledgement evidence matrix | Review section |
| Traceability | L12: literal candidate | Review context |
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
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Crash matrix MUST record qualified fence and outstanding old I/O independently from lock reacquisition or new WriterID. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](89-d1c-safe-provider-and-fencing.md) · [57-restart-checkpoint-and-durability-evidence.md](57-restart-checkpoint-and-durability-evidence.md).

**REQ-F73FA9D6123121B1A455-R159-01.** Crash matrix MUST record qualified fence and outstanding old I/O independently from lock reacquisition or new WriterID.

**TEST-F73FA9D6123121B1A455-R159-01 (NotRun; verifies REQ-F73FA9D6123121B1A455-R159-01).** P11 new handle gets new WriterID while old I/O may still reach root; deny mutator admission.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Fault matrix MUST cut before reservation submission, during partial write, after readable bytes with lost barrier, after verified barrier before TxBegin, and after terminal barrier before response. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](89-d1c-safe-provider-and-fencing.md) · [57-restart-checkpoint-and-durability-evidence.md](57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md).

**REQ-F73FA9D6123121B1A455-R160-01.** Fault matrix MUST cut before reservation submission, during partial write, after readable bytes with lost barrier, after verified barrier before TxBegin, and after terminal barrier before response.

**TEST-F73FA9D6123121B1A455-R160-01 (NotRun; verifies REQ-F73FA9D6123121B1A455-R160-01).** For same key exercise each ordered cut; only positive no-submission admits NotAdmitted, each known verified reserve must be retained, and lost terminal acknowledgment cannot cause another allocation.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
