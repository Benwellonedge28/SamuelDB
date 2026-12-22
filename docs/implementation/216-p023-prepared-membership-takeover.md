---
document_id: "SDB-DOC-97CEB0DCF46172884C72"
title: "P023: membership takeover of prepared work"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/216-p023-prepared-membership-takeover"
contract_level: 3
design_path: "docs/implementation/216-p023-prepared-membership-takeover.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-97CEB0DCF46172884C72-R195-01"]
test_ids: ["TEST-97CEB0DCF46172884C72-R195-01"]
referenced_requirement_ids: ["F30","F33","P023"]
prior_document_sha256: "3c2a28a74a1b3cd730708d3e29cd11adae939d053912a1291c231cc494439489"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b7a87c3ccd9318d6a4760554726045b2531eeeae084b79b4c2b0e19e2543fc64"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-97CEB0DCF46172884C72-R195-01","test":"TEST-97CEB0DCF46172884C72-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# P023: membership takeover of prepared work

**F30/F33 candidate.** TakeoverProof binds group identity, old/new membership configuration and authority epochs, consensus-certified transition frontier, unresolved prepared-intent and durable terminal/dedupe digests, and retained verified coordinator references. Prepared records retain original TxID, participant-set/request/effects digest and original prepare position. New membership does not rewrite identity or mint a replacement prepare receipt.

Within one qualified consensus group, use its admitted transition rule. Cross-group handoff requires separately qualified atomic writer fencing/transfer, not directory copy. Verify snapshot and ordered certified log through accepted frontier and check full unresolved membership, locks/intent evidence and dedupe fences before any affected admission. Old owner is publication-fenced and new owner reconstructs protection before serving conflicting work. Resolve exact original coordinator through verified config lineage; validate decision against its historical enrollment, then apply once under new local ownership with durable receipt. Lost quorum/history, absent coordinator evidence and elapsed lease do not authorize unilateral abort. Where evidence is unavailable, defer transfer or expose PreparedInDoubt without hiding preexisting commitments.

Test joint-config transition during prepare, late valid commit to fenced owner, lost local apply response, and missing transferred intent. Exactly one owner applies; no accepted writes when obligations lost. Scope status/receipts independently. Do not claim general cross-region liveness.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | L5: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | L5: literal candidate | Review context |
| Integration | L5: literal candidate | Review context |
| Concurrency | L5: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L3: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L5: literal candidate | Review context |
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

### Proposed JOINT-COUNT0: Joint membership vote-set classification and exact topology/identity comparison fixtures
Use native fixture NodeKey {id:[u8;16],incarnation:u64}, lexicographic full key, GroupKey[16], epoch u64 and term u64. Immutable old/new voter lists strictly ascending by full NodeKey and one voter ID per list (reject same NodeId with different incarnation within one list); nonempty. Candidate transition requires a joint epoch and group and term supplied by fixture; no independent membership inference. PeerDescriptor has NodeKey/address label as opaque scalar (not URL); observer role separate. Compare exact generation/incarnation, classify same node display/address with changed key as nonmatching. Accept only prefiltered synthetic evidence records with GroupKey,epoch,term,NodeKey and vote yes/no; no authentication or actual consensus. Input list sorted strictly by NodeKey so duplicate key (even different vote) is invalid; require one voter ID per evidence list, outsider/observer does not count. Evidence stale group, epoch, term or member incarnation is ignored, not authority. Validate all lists before counting. Merge old with sorted votes, new separately with same votes; if equal NodeKey and current binding and yes increment checked count, each key at most once per list. A member in both sets may count once in each. Strict majority condition count > len/2 (no 2*count overflow); return {old_yes,old_count,new_yes,new_count,both} only when complete. Same applied group/epoch across views, topology descriptors unique and complete flag supplied by fixture; compare topology equality as immutable epoch/group/node-key ordered set, mismatched generation/absent completeness → not comparable. This model neither proposes placement nor modifies topology/membership, and positive both=true is only arithmetic classification. Linear merge O(old+new+votes); use live Resource grant, check every compared fixed-width element. No allocation, hold input immutably, record bounded scalar output.

### Selected roles and dependency closure
The proposed selector joint-count0-reference is default off; exact selected cluster roles: lib.rs, membership.rs, node.rs, topology.rs. Normal direct edges cluster→Resource and cluster→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 19 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun.

### Independent fixture acceptance
JC-01 old A,B,C and new C,D,E with current affirmative A,B,D yields counts (2/3,1/3) false; A,C,D -> (2/3,2/3) true. JC-02 delayed C/inc0 when both have C/inc1 never counts; same NodeId with two incarnations in one list invalid; duplicate A evidence invalid. JC-03 same endpoint label with NodeKey change classifies replacement and old ready evidence incomparable. JC-04 topology E8 and E9 mixed or incomplete evidence must not compare as same complete topology. Empty old/new invalid, work stop after first merge gives no result.

No authority is transferred by this model. A positive fixture output is a deterministic expected observation or candidate transition; actual owner permission, custody, publication or proof must be independently acquired in the broader profile, not constructed from supplied booleans or hashes. Applicability limited to this selected fixture graph. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [cluster.md](crates/cluster.md) · [Cargo.toml.contract.md](../../crates/samueldb-cluster/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-cluster/src/lib.contract.md) · [membership.contract.md](../../crates/samueldb-cluster/src/membership.contract.md) · [node.contract.md](../../crates/samueldb-cluster/src/node.contract.md) · [topology.contract.md](../../crates/samueldb-cluster/src/topology.contract.md) · [12-replication-and-placement.md](12-replication-and-placement.md) · [376-r056-follower-depth-contract.md](376-r056-follower-depth-contract.md) · [admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../crates/samueldb-error/src/error_code.contract.md).

**REQ-97CEB0DCF46172884C72-R195-01.** JOINT-COUNT0 MUST implement precisely the selected bounded reference algorithm and preserve the separation from actual live authorities.

**TEST-97CEB0DCF46172884C72-R195-01 (NotRun; verifies REQ-97CEB0DCF46172884C72-R195-01).** JOINT-COUNT0: all independent fixture vectors defined above must match expected outputs and negative controls, with no forbidden owner/provider invocation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
