---
document_id: "SDB-DOC-7BF9362E92F1A31E5F4C"
title: "DT1: distributed durable decision fencing"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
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
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F33"]
prior_document_sha256: "f1c86eae716b76c3fea00199f80feb8e8bc2bc6adf0c28e300beff7ef78a0d94"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5a5a8228aea4401257fb8512b326cfe488c4c12c8474c51adea50a39546de528"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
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
