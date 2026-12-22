---
document_id: "SDB-DOC-7BF9362E92F1A31E5F4C"
title: "DT1: distributed durable decision fencing"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/192-distributed-durable-decision-fencing"
contract_level: 3
design_path: "docs/implementation/192-distributed-durable-decision-fencing.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7BF9362E92F1A31E5F4C-R195-01"]
test_ids: ["TEST-7BF9362E92F1A31E5F4C-R195-01"]
referenced_requirement_ids: ["F33"]
prior_document_sha256: "f1c86eae716b76c3fea00199f80feb8e8bc2bc6adf0c28e300beff7ef78a0d94"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e9ac890d6df4bbc83eb531e20938f446e789a9cfd0583da9b1afa3f1c6312bfc"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-7BF9362E92F1A31E5F4C-R195-01","test":"TEST-7BF9362E92F1A31E5F4C-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# DT1: distributed durable decision fencing

**Revision 057:** [Scoped design refinement](382-r057-cross-shard-transaction-contract.md); applies only to the named candidate profiles.

**Revision 047:** [Scoped design refinement](315-r047-transaction-recovery-contract.md); this takes precedence for its named first profiles only.

**Revision 046 refinement:** [Exact scoped decision](311-distributed-and-science-evidence-reconciliation.md). Where this applies, it takes precedence over the prior candidate wording; all unspecified profiles remain separate.

**Proposed F33 profile.** One transaction coordinator decides through its qualified consensus-backed log; participants own local intents and apply an authenticated proof, not independent outcomes. This is atomic outcome, not a proof of serializable isolation or progress during quorum failure. [Gray and Lamport's transaction commit paper](https://www.microsoft.com/en-us/research/publication/consensus-on-transaction-commit/) separates classic commit from its consensus refinements; DT1 does not claim to implement Paxos Commit.

Begin binds scope, TxID, canonical request digest, immutable participant-set digest and topology epoch in the durable coordinator record before issuing prepare. Prepare binds coordinator reference, participant identity/incarnation, write effect digest, serializable validation dependency (when promised) and local prepare position. Receipt requires replicated durable intents, locks and sufficient participant evidence under current ownership. Decide accepts verified durable receipts for all enrolled participants. Commit additionally requires applicable read/predicate validation and authoritative current authorization at the serialization point; atomicity is not authority to bypass the qualified isolation gate. Abort means terminal decision in the same log, not absence of a commit nor timer expiration.

Coordinator Enrolled → Preparing → Commit or Abort. Terminal is immutable. Proof binds transaction/request, participant-set digest, actual configuration and term, decision and committed log position. A recovering leader must establish current fencing and replay the same log; reject stale-term proposals, conflicting digest and participant-set drift. A timeout may only initiate a guarded abort proposal when no terminal outcome is known; no participant release without authoritative proof. Minority cannot decide. Bind success response to the exact named milestone: durable decision may precede individual application. Readers asking for atomic visibility wait for a qualified coordinated read frontier or refuse; no visibility obtained from independently latest shard reads.

Test stale leader proposing commit after new authority writes abort; final prepare before failover; lost commit response resolves exact original receipt; missing/unverified participant evidence refuses; partition with no decision quorum yields Unavailable/InDoubt, not a fabricated abort. Keep effect, decision and read-visibility evidence separate and scope-redact operational errors.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L13: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L11: literal candidate | Review context |
| Data model | L11: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: DT1: distributed durable decision fencing | Review section |
| Scalability | L15: literal candidate | Review context |
| Determinism | L11: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L9: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L11: literal candidate | Review context |
| Compatibility | L9: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L15: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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

### Proposed DT1-LEDGER0: Inert DT1 coordinator decision/application evidence and exact range-route closure model
Reference only: fixed immutable fixture operation key = (scope[16],TxID[16],request D32,coordinator logical home[16],home incarnation u64,participant-set D32,topology epoch u64). Enrolled participant list strictly sorted by participant[16], no duplicate logical ID, each participant entry includes exact incarnation, range generation, effect digest D32. Take immutable borrowed prepare evidence list keyed by participant, sorted unique, each receipt binds full operation key and same participant fields and synthetic durable-prepare marker. No receiver authenticity or digest recomputation. Validate expected participant list nonempty, ordering, receipt list order before merge. Compare with two-pointer exact-key merge: any foreign/extra/missing participant or stale/mismatched fields/marker makes commit candidate Incomplete/Conflict, never decisive abort. Complete exact prepare set incl current scope/authorization and required validation marker permits CommitCandidate only (not terminal); one independently supplied exact coordinator terminal event with current-term/config/log proof marker transitions to immutable Commit or Abort in fixture; conflicting terminal event => IntegrityFault unchanged; repeated identical event => Existing. Event group/home and immutable participant set must match even when term changes. Owner retained home remains unchanged across endpoint hints. For participant apply, input local Prepared with matching effect digest and exact terminal event; Commit candidate applies only with matching prepare, Abort may tombstone Unseen; exact subsequent proof yields Existing; conflicting decision/digest → IntegrityFault; unreachable/unknown preserves prepared. No actual effects. Track application receipts separately from terminal decision, require exact full enrolled set for completed application; do not conflate proven commit with all-applied. Partial application count only within explicit complete input slice; no strong atomic visibility claim.
Partition and routing reference uses signed i64 fixture keys and half-open [lo,hi) with lo<hi (no claim universal comparator). Borrow sorted complete map of unique range IDs, adjacent intervals exactly touch across supplied covered extent, each location group, generation and current scope. Validate all rows before selecting (no prefix result hiding overlap); operation span [a,b) fully covered iff exact contiguous range witnesses cover both ends, including crossing boundaries; return contiguous row-index interval not copied participant list. Split map generation or gap/overlap→Invalid/NotCovered. Route hint validates expected same logical coordinator identity/incarnation and exact generation; new operation route map differs may refuse, existing operation home never rewritten. Shard fixture writer eligibility checks current owner group, epoch and affirmative current fence; staged target and stale source never qualified (fixture predicate only). No actual migration, rebalance or global query. O(n+m) ordered exact participant-list validation/merge; O(r²) worst-case fixture range identity uniqueness by comparing each range ID against all prior IDs under same grant, plus O(r) coverage scan; no allocations, no arithmetic adding endpoints, Resource metering and immutable inputs.

### Selected roles and dependency closure
The proposed selector dt1-ledger0-reference is default off; exact selected distributed roles: lib.rs, consensus.rs, coordinator.rs, partition.rs, routing.rs, shard.rs, transaction.rs, recovery.rs. Normal direct edges distributed→Resource and distributed→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 23 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun.

### Independent fixture acceptance
DTM-01 enroll P,Q,R, receive P,Q only or duplicate P instead of R → Incomplete/Invalid, no CommitCandidate. Exact P,Q,R with matching digests, authorization/validation markers -> CommitCandidate, no terminal until matching coordinator outcome marker. DTM-02 committed original K, conflicting Abort or stale redirect to other home → IntegrityFault/Unresolved; same terminal event → Existing. Commit without local prepare invalid, Abort before delayed prepare records fixture tombstone. DTM-03 known global Commit and P applied,Q/R missing: decision Commit retained, complete application=false. DTM-04 exact map [0,100) A and [100,200) B, op [99,101) -> row interval [0,2); overlap, gap, stale gen refuse; op [200,201) NotCovered. DTM-05 staged target B matching bytes while old source A writer E remains stage-only; at committed E+1 old A stale refusal and B fixture fence true eligible predicate. DTM-06 unavailable home after possible prepare remains unresolved, no retry as fresh Begin or new coordinator.

No authority is transferred by this model. A positive fixture output is a deterministic expected observation or candidate transition; actual owner permission, custody, publication or proof must be independently acquired in the broader profile, not constructed from supplied booleans or hashes. Applicability limited to this selected fixture graph. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [distributed.md](crates/distributed.md) · [Cargo.toml.contract.md](../../crates/samueldb-distributed/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-distributed/src/lib.contract.md) · [consensus.contract.md](../../crates/samueldb-distributed/src/consensus.contract.md) · [coordinator.contract.md](../../crates/samueldb-distributed/src/coordinator.contract.md) · [partition.contract.md](../../crates/samueldb-distributed/src/partition.contract.md) · [routing.contract.md](../../crates/samueldb-distributed/src/routing.contract.md) · [shard.contract.md](../../crates/samueldb-distributed/src/shard.contract.md) · [transaction.contract.md](../../crates/samueldb-distributed/src/transaction.contract.md) · [recovery.contract.md](../../crates/samueldb-distributed/src/recovery.contract.md) · [193-distributed-participant-outcome-recovery.md](193-distributed-participant-outcome-recovery.md) · [382-r057-cross-shard-transaction-contract.md](382-r057-cross-shard-transaction-contract.md) · [275-p028-shard-split-merge.md](275-p028-shard-split-merge.md) · [admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../crates/samueldb-error/src/error_code.contract.md).

**REQ-7BF9362E92F1A31E5F4C-R195-01.** DT1-LEDGER0 MUST implement precisely the selected bounded reference algorithm and preserve the separation from actual live authorities.

**TEST-7BF9362E92F1A31E5F4C-R195-01 (NotRun; verifies REQ-7BF9362E92F1A31E5F4C-R195-01).** DT1-LEDGER0: all independent fixture vectors defined above must match expected outputs and negative controls, with no forbidden owner/provider invocation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
