---
document_id: "SDB-DOC-D56752A8B25B863D9230"
title: "H1 restore targets, receipts and isolation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 162
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/95-d1c-h1-exact-target-restore"
contract_level: 3
design_path: "docs/implementation/95-d1c-h1-exact-target-restore.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D56752A8B25B863D9230-R160-01","REQ-D56752A8B25B863D9230-R162-01"]
test_ids: ["TEST-D56752A8B25B863D9230-R160-01","TEST-D56752A8B25B863D9230-R162-01"]
referenced_requirement_ids: []
prior_document_sha256: "b58e7e4a06629b2e721020947cc6043138f585a49ab25c674cf81a32a22c59ac"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e4c374c5aa6c3302c4d39b1ce3a6f65b376b8f690435aa4f98873ab280f2d87f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-D56752A8B25B863D9230-R160-01","test":"TEST-D56752A8B25B863D9230-R160-01","status":"NotRun"},{"requirement":"REQ-D56752A8B25B863D9230-R162-01","test":"TEST-D56752A8B25B863D9230-R162-01","status":"NotRun"}]
---

# H1 restore targets, receipts and isolation

**Revision 055:** [Scoped design refinement](370-r055-backup-restore-depth.md); applies only to the named candidate profiles.

**Revision 025 consumer:** [SDL-T1](116-sdl-t1-historical-query-profile.md) uses exactly these selectors through a host-scoped receiver. It does not modify recovery evidence or grant historical write authority.

**Design only.** B1 anchors a complete typed state and original known receipt set; [H1 verified extents](94-d1c-h1-binary-extent.md) add ordered terminal decisions. Profiles remain G2 synthetic local. Historical restored data cannot receive writes in this profile, even when copying it would propose a new WriterID. Writable relocation is only the separate [authorized, final-cut B1 process](79-d1c-restore-and-promotion.md).

## Target selection: exactly one of three kinds

| Target kind | Required evidence | Exact result |
|---|---|---|
| BaseCheckpoint | Expected B1 digest and approved scope; H1 not needed | Original B1 cut including its archived abort coverage. Not a request to advance through available WAL. |
| CommitThrough(n) | n strictly greater than B1 checkpoint position; exactly one verified Commit frame at n in H1 | Include that Commit and all valid terminal frames before it. Do **not** include later aborts at the same committed frontier. A request equal to base position is ambiguous about already captured outcome coverage and must use BaseCheckpoint or an explicit H1 cursor. |
| TerminalThrough(cursor) | Cursor binds expected H1 exact footer, StoreID, WriterID, file ObjectID, ordinal and terminal kind; record exists in that exact verified member | Include selected Commit or TxAbort and all earlier terminal records in the extent. If selecting an abort, committed data frontier does not advance. |

No timestamp mapping, approximate cutoff, latest-file auto-selection, arbitrary byte-offset cut, unsealed source tail or fork merge. EndOfSegment is structural, not a selectable terminal. Reject ambiguous/missing identity, before-base target, unsupported format, policy denial or uncovered target with an explicit class; never return success at a different point. Before exposing any scope or target details, reauthorize caller.

## Replay and publication boundary

- Start from one independently verified B1 state/cut with exact catalog epochs, live rows and eligible receipts. Verify extent entirety in isolation and compute or record the exact requested terminal unit during that validation. All committed units must pass D1C schema/key/policy, full batch/old-version and scoped request digest checks. Reject contradictions with the base and conflicts anywhere in the supplied extent. Later decisions may be checked in private scratch proof state, never exposed through the historical view.
- Build target state separately by applying only full verified terminal units at or before the cutoff, in chain order. Each Commit advances position exactly once; authorized DDL increments catalog epoch as declared; Abort adds only its scoped result. No nonterminal mutations, events, CDC, synchronization or application callbacks. Nothing in the view increments a source retry epoch.
- Maintain a bounded isolated read-only view, with current access policy and scoped receipt lookup. For explicit later decisions beyond cutoff, ordinary lookup must not leak their existence; from target scope their outcome is unknown/not included, not historically NotAdmitted. Included outcomes retain origin identities and exact positions. Logical bytes/versions at target must match independent verifier. Logical view may be discarded and rebuilt; no in-place restore, source change or runtime directory publication.
- Restore result includes base and extent digests (extent absent at base), target kind, effective committed frontier, catalog/policy epochs, exact last included physical terminal evidence (or inherited base coverage), trusted source scope and explicit exclusions. Include independent typed inventory and receipts digest under the existing [B1 state inventory rules](78-d1c-backup-state-and-receipts.md), with coverage prefix set to target terminal for a post-base result. This is provenance/inspection evidence, not a new B1 artifact or writer grant. A failed view construction exposes no ordinary restored data and cleans only its own scratch.

## Continuity/refusal examples

A commit at position 2 followed by a scoped abort has the same visible rows under both CommitThrough(2) and TerminalThrough(abort), but the latter includes extra known abort evidence. A later commit at position 3 is excluded from either, and the file bytes may still include it under a valid full seal. Retrying with the same base, extent and cutoff yields the same typed result (given valid current access); choosing a different extent/footer requires re-verification and an explicitly rebound cursor. Never reuse a historical read-only handle as an ordinary database session.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: literal candidate | Review context |
| Ownership | L24: literal candidate | Review context |
| Does not own | L19: Replay and publication boundary | Review section |
| Requirements | L21: literal candidate | Review context |
| Invariants | L17: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L21: literal candidate | Review context |
| Behaviour | L17: literal candidate | Review context |
| Integration | L17: literal candidate | Review context |
| Concurrency | L1: H1 restore targets, receipts and isolation | Review section |
| Scalability | L23: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | L26: Continuity/refusal examples | Review section |
| Recovery | L22: literal candidate | Review context |
| Serialization | L17: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L21: literal candidate | Review context |
| Traceability | L17: literal candidate | Review context |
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
| Failure/recovery | L27–31, Continuity/refusal examples; L29: A commit at position 2 followed by a scoped abort has the same visible rows under both CommitThrough(2) and TerminalThrough(abort), but the latter includes extra known abort evidence. A later commit at position 3 is excluded from either, and the file bytes may still include it under a valid full seal. Retrying with the same base, extent and cutoff yields the same typed result (given valid current access); choosing a different extent/footer requires re-verification and an explicitly rebound curso […] | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Exact historical cut MUST NOT reopen a comparable StoreID with lower H than independently required allocation frontier; isolated evidence is not promotion. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [79-d1c-restore-and-promotion.md](79-d1c-restore-and-promotion.md) · [57-restart-checkpoint-and-durability-evidence.md](57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-D56752A8B25B863D9230-R160-01.** Exact historical cut MUST NOT reopen a comparable StoreID with lower H than independently required allocation frontier; isolated evidence is not promotion.

**TEST-D56752A8B25B863D9230-R160-01 (NotRun; verifies REQ-D56752A8B25B863D9230-R160-01).** Restore at earlier selected commit when later proven H=4 versus restored H=3; refuse writer promotion rather than issue 04 again.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 design candidate only; current D1C-ID1, G1-V and B1/H1 mode2 remain unchanged. No source authority, reclaim or writable historical promotion.

Controlling design references: [point_in_time.contract.md](../../crates/samueldb-backup/src/point_in_time.contract.md) · [replay.contract.md](../../crates/samueldb-recovery/src/replay.contract.md) · [state.contract.md](../../crates/samueldb-transaction/src/state.contract.md) · [93-d1c-h1-archive-coverage.md](93-d1c-h1-archive-coverage.md).

**REQ-D56752A8B25B863D9230-R162-01.** H1-ID1 MUST implement BaseCheckpoint and exact after-base CommitThrough, TerminalThrough and AllocationThrough. AllocationThrough names matching StoreID, expected ID1 footer, WriterID, file ID, ordinal and 0x0016; it changes H only for that record. Only Commit/TxAbort are terminal selectors; structural sealed end, before-base/resident selectors, wrong mode and approximate fallback refuse. Privately validate full extent, return only selected state and eligible authorized receipts, and never permit promotion.

**TEST-D56752A8B25B863D9230-R162-01 (NotRun; verifies REQ-D56752A8B25B863D9230-R162-01).** NotRun: Base H=2 at reserve R2; R3 then Commit1 then AbortA then R4. Base yields H2. AllocationThrough(R3) yields H3 and unchanged logical base; CommitThrough(1) excludes A; TerminalThrough(A) includes A; both exclude R4. AllocationThrough(R2), seal position, v1.0 request and corrupt R4 full validation independently refuse.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
