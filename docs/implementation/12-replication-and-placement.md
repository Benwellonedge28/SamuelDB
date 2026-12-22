---
document_id: "SDB-DOC-1B276F4AE4280AC8E227"
title: "Replicated group, membership, relocation and distributed transactions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/12-replication-and-placement"
contract_level: 3
design_path: "docs/implementation/12-replication-and-placement.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-1B276F4AE4280AC8E227-1E71C31223"]
referenced_requirement_ids: []
prior_document_sha256: "088c4505b0f955f6c90c2a2ab0249e10d2a59dc1480814f6ed19a32ae7e1a2f2"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f83316084515f555575d98223bac75c80acd290a5a75870d6c19e0f197ecbf46"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-1B276F4AE4280AC8E227-1E71C31223"]}}
---

# Replicated group, membership, relocation and distributed transactions

**Revision 057:** [Scoped design refinement](384-r057-cross-region-recovery-contract.md); applies only to the named candidate profiles.

**Revision 056:** [Scoped design refinement](376-r056-follower-depth-contract.md); applies only to the named candidate profiles.
**Owners:** cluster, replication, distributed. **G4 one shard; G5 relocation/multi-shard.** Burn in with [Raft design](https://web.stanford.edu/~ouster/cgi-bin/papers/raft-extended.pdf). Crash-stop/byzantine assumptions differ: malicious quorum is out of scope.
 
Replica durable state: group ID, node ID/epoch, term, votedFor, indexed ordered log(term,index, command digest/payload), membership config, known committed/applied indices and snapshot metadata. Messages RequestVote, AppendEntries, InstallSnapshot carry trusted peer role, term/config, preceding position/term and digest. On higher term persist update before processing; accept vote only once per term and only to at-least-as-up-to-date log per last term/index. On conflict reject previous mismatch or truncate only uncommitted conflicting suffix according to consensus rules. Response counts durable persistence of entries, not processing into cache. Leader initially establishes current-term decision; majority commit advances only through a current-term index, then includes prior entries; ordered local apply and receipt before ACK. Election/heartbeat jitter from injectable scheduler; dev defaults range 350–650 ms election, 100 ms heartbeat, configurable and qualification on measured RTT/jitter required. Wall clock carries no authority. Heartbeats alone cannot promise a strong response; obtain quorum read-index under current term/config and wait local applied position. Without quorum return Unavailable or explicitly stale under named profile.
 
Membership G4: learners stage verified snapshots, catch up, then controlled joint consensus; one reconfiguration in flight, require majority in both sets during transition; disallow in flight shard move. Term/config fence old authorization and member routing. Snapshot carries last included term/index, machine-defined digest and membership; verify before install, match suffix when warranted, never truncate required backup/CDC. Op tuples include tenant and holder scopes; deterministic state apply avoids host timestamps/entropy, capture necessary decisions in entries.
 
Shard move G5: plan target complying residency; pin source at S; stage replica; apply ordered deltas; close admission/wait prepared resolution; obtain source fence and target caught up through F; publish new epoch in metadata consensus; validate both reject old epoch; unpin source only after references retired safely. Redirect is versioned, not authority by itself. Cross-shard Tx initial G5 methodology: conservative deterministic lock order over declared shard/object ranges, replicated per-shard prepare with a replicated coordinator decision, authorize/persist before participant ACK. Unknown affected spans widen to whole shard or reject. No participant aborts after prepared merely on timeout; retries resolve decision. Do not offer strict external real-time ordering across groups until independently certified with an appropriate protocol; explicit projected stale or single-shard response is not a global read.
 
## Acceptance
Crash after majority before ACK, isolate leader from quorum, stale term/epoch, racing votes, joint config with one set losing majority, partial snapshot, duplicate entries, shard metadata/exclusive writer/no stale frontier, coordinator crash in every prepared branch. Simulator plus real deployment drills. Block each advertised guarantee until independent evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L8: literal candidate | Review context |
| Does not own | L8: literal candidate | Review context |
| Requirements | L8: literal candidate | Review context |
| Invariants | L10: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L8: literal candidate | Review context |
| Behaviour | L8: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L12: literal candidate | Review context |
| Security | L6: literal candidate | Review context |
| Errors | L8: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L8: literal candidate | Review context |
| Observability | L8: literal candidate | Review context |
| Testing | L14: Acceptance | Review section |
| Acceptance criteria | L14: Acceptance | Review section |
| Traceability | L12: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-1B276F4AE4280AC8E227-1E71C31223 | 14 | evidence_group |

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
| Acceptance evidence | L15–18, Acceptance; L16: Crash after majority before ACK, isolate leader from quorum, stale term/epoch, racing votes, joint config with one set losing majority, partial snapshot, duplicate entries, shard metadata/exclusive writer/no stale frontier, coordinator crash in every prepared branch. Simulator plus real deployment drills. Block each advertised guarantee until independent evidence.; existing IDs TEST-1B276F4AE4280AC8E227-1E71C31223 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
