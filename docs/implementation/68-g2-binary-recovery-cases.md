---
document_id: "SDB-DOC-5D33A5A3A5E63DFDA0AF"
title: "D1 recovery decisions at concrete byte cut points"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/68-g2-binary-recovery-cases"
contract_level: 3
design_path: "docs/implementation/68-g2-binary-recovery-cases.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5D33A5A3A5E63DFDA0AF-R159-01","REQ-5D33A5A3A5E63DFDA0AF-R160-01"]
test_ids: ["TEST-5D33A5A3A5E63DFDA0AF-R159-01","TEST-5D33A5A3A5E63DFDA0AF-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "49471aa01268adb8a7b93dff699b50b90f84737371a7768cf9646f25b473a872"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ce6fa61d0e3b9969d61cd7a28cfb01b231e4fe280eae1c4940af3fe8c373ec69"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-5D33A5A3A5E63DFDA0AF-R159-01","test":"TEST-5D33A5A3A5E63DFDA0AF-R159-01","status":"NotRun"},{"requirement":"REQ-5D33A5A3A5E63DFDA0AF-R160-01","test":"TEST-5D33A5A3A5E63DFDA0AF-R160-01","status":"NotRun"}]
---

# D1 recovery decisions at concrete byte cut points

**Revision 019 follow-on:** [crash evidence](91-d1c-crash-evidence-matrix.md) distinguishes verified active-prefix recovery from writable resumption. First provider profile does not qualify truncating a partial active frame in place.
Use qualified [authority selection](64-store-bootstrap-and-authority-slots.md), [WAL registry](65-wal-payload-and-chain-encoding.md), and [checked design vectors](67-g2-durable-golden-vectors.md). These are design oracles for a future engine. Do not infer what was persisted from a delivery acknowledgment unless authoritative evidence applies.
 
| Test | Controlled scenario | Expected model result |
|---|---|---|
| Byte cut A | Stop after 63 header bytes of an unpublished candidate WAL object; old manifest still valid and does not reference it | Reject candidate as incomplete; previous authority can be selected only with verified required WAL chain. Never expose candidate effects. |
| Byte cut B | Persist verified TxBegin/Mutation and then partial frame at first candidate Commit's CRC in the unsealed active suffix | No batch delivery. If conclusively uncommitted and outside required data, ignore incomplete suffix; if required frontier or evidence covers it, quarantine. Never scan past damage to find another magic. |
| Byte cut C | Entire valid Commit + verified batch and correct chain exist at next position, caller ACK lost | Apply once; Resolve yields committed original receipt if identity recorded. Does not imply a comparable external side effect completed. |
| Byte cut D | Entire valid outcome-only TxAbort; no committed position change and lost ACK | Persist authorized abort outcome when verified; any known abort-only sealed object has explicit empty commit range and retained physical coverage. |
| Byte cut E | Same scoped request records both a Commit and TxAbort | Contradiction: quiesce/quarantine (no guessed last-write-wins). |
| Byte cut F | Corrupt one byte of sealed End prefix proof, data happens to still query from a cache | Required verification fails, no ordinary readiness. Caches are not authority. |
| Byte cut G | Candidate CURRENT.B is torn/invalid; prior valid A and retained old authoritative WAL verified | Retain A only when available trusted proof covers required frontier and candidate wasn't independently established as authoritative; do not decide from highest filename. |
| Byte cut H | Valid, higher B descriptor references missing object/outcome checkpoint | Quarantine, not ordinary fallback to A. Surface scoped diagnostics and require authorized verified recovery evidence. |
| Byte cut I | OutcomeRoot mentions coverage ordinal beyond verified inclusive prefix, or lacks proven receipt | Reject outcome checkpoint as incompatible/corrupt. Do not retire needed WAL nor allow first-use retry. |
| Byte cut J | Resume expired key whose outcome no longer retained after contiguous closed-window fence | Explicit Expired/Unknown per profile, no new mutation. |
| Byte cut K | Newer manifest introduces required bit 2; older decoder can't read it | Reject format before modifying files or marking Ready. |
| Byte cut L | Disk claims durable completion then loses a required byte outside actually certified failure model | Stop ordinary readiness and disclose unavailable or unproven required history. Byte vectors cannot prove a device never lies. |
 
Run against future harness with snapshot taken immediately before and after physical file/fsync/event, paired with recorded authority and source coordinates. A malformed object is fixture data; archive verifies no executable reproduction. Repeat replay twice under same input and compare typed frontier and receipt identity. Use independently anchored receipt evidence where available and record when unavailable. Qualification requires separate device/OS/power-loss tests; process-kill alone is not equivalent. Compare reported reason/operation scope to declared contract, not exact free-text error. 


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L21: literal candidate | Review context |
| Ownership | L4: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L21: literal candidate | Review context |
| Interfaces | L21: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L21: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L21: literal candidate | Review context |
| Errors | L21: literal candidate | Review context |
| Recovery | L1: D1 recovery decisions at concrete byte cut points | Review section |
| Serialization | L4: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L4: literal candidate | Review context |
| Testing | L21: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L4: literal candidate | Review context |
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
| Failure/recovery | L2–24, D1 recovery decisions at concrete byte cut points; L5: Use qualified [authority selection](64-store-bootstrap-and-authority-slots.md), [WAL registry](65-wal-payload-and-chain-encoding.md), and [checked design vectors](67-g2-durable-golden-vectors.md). These are design oracles for a future engine. Do not infer what was persisted from a delivery acknowledgment unless authoritative evidence applies. | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Recovery byte fixtures MUST distinguish completely readable terminal frame from newly barrier-qualified durable decision. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md) · [57-restart-checkpoint-and-durability-evidence.md](57-restart-checkpoint-and-durability-evidence.md).

**REQ-5D33A5A3A5E63DFDA0AF-R159-01.** Recovery byte fixtures MUST distinguish completely readable terminal frame from newly barrier-qualified durable decision.

**TEST-5D33A5A3A5E63DFDA0AF-R159-01 (NotRun; verifies REQ-5D33A5A3A5E63DFDA0AF-R159-01).** For cut C compare same bytes with and without matching recovery barrier; only the barrier-qualified case may recover original durable receipt after successful apply.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Mode-3 byte fixtures MUST separate known reserve durability from terminal outcome and partial-suffix diagnostics; mode 1/2 vectors remain unchanged. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md) · [57-restart-checkpoint-and-durability-evidence.md](57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md).

**REQ-5D33A5A3A5E63DFDA0AF-R160-01.** Mode-3 byte fixtures MUST separate known reserve durability from terminal outcome and partial-suffix diagnostics; mode 1/2 vectors remain unchanged.

**TEST-5D33A5A3A5E63DFDA0AF-R160-01 (NotRun; verifies REQ-5D33A5A3A5E63DFDA0AF-R160-01).** At the reserve CRC cut refuse ordinary append; complete reachable barrier-qualified 02 burns without terminal result.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
