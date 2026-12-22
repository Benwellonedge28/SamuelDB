---
document_id: "SDB-DOC-B4AADE1CE8D1F0F83213"
title: "Follower catch-up, comparable divergence and staged rejoin"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/376-r056-follower-depth-contract"
contract_level: 3
design_path: "docs/implementation/376-r056-follower-depth-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B4AADE1CE8D1F0F83213-R195-01"]
test_ids: ["TEST-B4AADE1CE8D1F0F83213-R195-01"]
referenced_requirement_ids: ["F29","F30","F31","F75"]
prior_document_sha256: "86c033b809a2c84188d71d95d3c881257dc8e0f9d283befeb392a8e5a9850ffd"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c7411b1f6689c69b15fe3dd3feaf62377a7e4e3ffbf127a46a6be5d829076dfc"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-B4AADE1CE8D1F0F83213-R195-01","test":"TEST-B4AADE1CE8D1F0F83213-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# Follower catch-up, comparable divergence and staged rejoin

**Revision 056 candidate · F29/F30/F31/F75.** Refines [replicated group](12-replication-and-placement.md), [repair evidence](253-p017-replica-repair-evidence.md), [group membership](315-r047-transaction-recovery-contract.md) and [regional resilience](40-resilience-scrub-repair-and-dr.md).

## One in-flight prefix probe per peer

Scope the first catch-up append to leader term/configuration, target peer incarnation, nonce, preceding index/term and greatest sent index. A matching durable ACK can raise verified match only monotonically and within that attempt's actual sent bound. Stale ACK/NACK or negative hints cannot certify durable match. Search only retained predecessors; if repair requires earlier compacted history, stage verified snapshot instead. A conflicting committed prefix is PrefixIntegrityFault, not permission to truncate. Fixture old nonce claiming index 52 after replacement probe is ignored; current proof capped at 49 advances only to 49; request crossing retained boundary 40 uses snapshot.

## Distinguish noncomparison from corruption

Verification binds same scope/incarnation/configuration, logical profile, exact committed cut, coverage and authenticated challenge identity. Stale or different coordinate yields NotComparable rather than divergence. Comparable matching logical evidence yields LogicalMatch even where valid protected physical bytes differ; check physical validity separately. Comparable complete authenticated logical mismatch quarantines affected copy. Do not select authoritative truth by voting on arbitrary bytes; repair needs independently established same-cut source meeting recovery/placement requirements. At cuts 40 and 41 differing digests are noncomparable; equal cut/logical root with differing valid envelopes still matches; differing qualified root at 40 blocks repair unless a proven source exists.

## Re-enrollment never comes from an old receipt

Record quarantined/learning state with fresh attempt identity before staging. Verify exact target peer and current group/configuration, qualify compatibility/placement, then atomically install full staged snapshot and required log/intents/outcome state. CatchUpVerified binds installed manifest and attempt; it grants no serving or vote rights by itself. Removed peer still requires separately authorized enrollment under current membership rules. Fixture fully staged at E, reboot under E+1: old install receipt cannot enable serving/vote; requalify preserved staged bytes under a new attempt or discard them.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L15: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L11: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | L15: literal candidate | Review context |
| Traceability | L11: literal candidate | Review context |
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


## Revision 195 — Candidate design closure

### Proposed REPL-MODEL0: Pure fixed-size append-evidence, applied-cursor, replication comparison and rejoin transition model
Native fixture all identifiers opaque fixed 16-byte arrays or D32 hashes, counters u64, exact stand-alone records only (no unbounded lists). For Probe state bind group,leader incarnation,configuration,term,peer incarnation,nonce,previous,highest sent; verified_match<=highest_sent; previous<=highest_sent. Receive synthetic durable-ACK tuple+index: mismatched identity/nonce→IgnoredUnchanged; matching claim below previous or above sent→InvalidUnchanged; matching valid durable proof marker false→UnprovedUnchanged; true→raise max(old match,claim), no additional authority. NACK never reduces verified_match. Need predecessor <retained floor→StageSnapshot, else ProbeRetained. Committed conflicting prefix marker→IntegrityFault, no truncation. Apply state binds exact group/incarnation, last applied cursor and last digest; input committed stamp with matching group/incarnation, index,digest and committed marker. Exact duplicate at current cursor + matching digest→Existing; differing duplicate→IntegrityFault; older-than-current input lacking exact authority evidence→Unresolved, do not infer identity from index; checked next index=cursor+1 only, if no successor Exhausted; gap fails. Next committed stamp maps CandidateApply only, never actually change cursor until supplied synthetic completed local atomic decision event matching candidate. On successful fixture event apply cursor once and retain exact digest, on interrupted event unchanged/unknown. Lag compares exact group/config/incarnation and frontiers, require applied≤commit≤durable for local scoped fixture and compare only like frontiers; derive checked durable/apply gap relative leader cut only if comparable and local ≤ same leader frontier, else NotComparable. Logical verification compare same scope/incarnation/config/profile/cut/coverage/challenge and explicit completeness/authenticated-synthetic evidence marker (not actual proof); missing marker or mismatched coordinate → NotComparable; equal logical roots→LogicalMatch even if different physical digest, unequal roots→LogicalMismatch. Rejoin transition Quarantined→Stage(attempt), complete matching installed evidence+current group/config→CatchUpVerified, any stale config/attempt→remain held; never Serving/Voter. Replica term/vote model takes scalar old term and optional voted candidate, requested term/candidate, proof marker for observed durable transition, log eligibility marker. Request smaller term rejects; equal term allows same vote idempotently or no prior vote, other candidate refused; greater term needs positive fixture durable term-update evidence before vote consideration and clears prior vote. Unknown durability fences. A vote-accept candidate only becomes recorded when synthetic vote-barrier proof exact bound term/candidate provided. None of these events authorizes actual storage/membership. Every function deterministic fixed O(1), no variable-size collection or real evidence validation.

### Selected roles and dependency closure
The proposed selector repl-model0-reference is default off; exact selected replication roles: lib.rs, acknowledgement.rs, stream.rs, apply.rs, lag.rs, verification.rs, repair.rs, replica.rs. Zero direct normal/dev/build/external/proc-macro dependencies or executable targets; no new source role. Use native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo1.97.1. The cell is a fixed-size scalar transition/reference model accepting a by-value fixture record and one event (or two fixed-size comparison records), no heap, variable-length sequence, clock, I/O, callback, synchronization, credential, actual grant or owner/provider. Constant work per invocation; caller owns test iteration and bounds. Domain-local fixture statuses are not public error codes and never replace Error owner in real deployment. Actual selected normal/test unit graph and P-SAFE/runtime evidence remain NotRun.

### Independent fixture acceptance
RM-01 probe N2 previous40,max49,current match41: old N1 ACK52 ignored; N2 ACK52 invalid; N2 ACK49 true ->49; duplicate ->49; NACK30 doesn't lower; predecessor39 below floor40→StageSnapshot. RM-02 current cursor8,digestX, receive 9/D committed then fixture barrier true ->9/D, repeat existing; altered D' index9 integrity fault; index11 gap; marker false cannot apply. RM-03 same group incarnation cut40 roots A and B mismatch; different cut41 NotComparable; logical A with different physical envelope same cut matches. RM-04 leader commit50, follower durable50, applied48 same scope -> durable gap0, applied gap2; same counters old incarnation not comparable. RM-05 stage attempt7/E, deliver completion E+1 or attempt6 -> held; exact attempt7/E complete -> CatchUpVerified not voter. RM-06 term9 voteA, B at term9 refused; term10 B with no confirmed term update fenced; confirmed term transition and then confirmed vote B permits synthetic recorded vote; never real election.

No authority is transferred by this model. A positive fixture output is a deterministic expected observation or candidate transition; actual owner permission, custody, publication or proof must be independently acquired in the broader profile, not constructed from supplied booleans or hashes. Applicability limited to this selected fixture graph. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [replication.md](crates/replication.md) · [Cargo.toml.contract.md](../../crates/samueldb-replication/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-replication/src/lib.contract.md) · [acknowledgement.contract.md](../../crates/samueldb-replication/src/acknowledgement.contract.md) · [stream.contract.md](../../crates/samueldb-replication/src/stream.contract.md) · [apply.contract.md](../../crates/samueldb-replication/src/apply.contract.md) · [lag.contract.md](../../crates/samueldb-replication/src/lag.contract.md) · [verification.contract.md](../../crates/samueldb-replication/src/verification.contract.md) · [repair.contract.md](../../crates/samueldb-replication/src/repair.contract.md) · [replica.contract.md](../../crates/samueldb-replication/src/replica.contract.md) · [12-replication-and-placement.md](12-replication-and-placement.md) · [379-r056-replicated-authority-contract.md](379-r056-replicated-authority-contract.md) · [253-p017-replica-repair-evidence.md](253-p017-replica-repair-evidence.md).

**REQ-B4AADE1CE8D1F0F83213-R195-01.** REPL-MODEL0 MUST implement precisely the selected bounded reference algorithm and preserve the separation from actual live authorities.

**TEST-B4AADE1CE8D1F0F83213-R195-01 (NotRun; verifies REQ-B4AADE1CE8D1F0F83213-R195-01).** REPL-MODEL0: all independent fixture vectors defined above must match expected outputs and negative controls, with no forbidden owner/provider invocation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
