---
document_id: "SDB-DOC-CAE80613D5E29DC05A6A"
title: "Elastic sharding, placement and distributed query"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 197
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/42-elastic-sharding-and-distributed-query"
contract_level: 3
design_path: "docs/implementation/42-elastic-sharding-and-distributed-query.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CAE80613D5E29DC05A6A-R197-01"]
test_ids: ["TEST-CAE80613D5E29DC05A6A-R197-01"]
referenced_requirement_ids: ["F29","F33","F75","F77"]
prior_document_sha256: "137dfe541ebceeb1fcaa61c527d9603e519a73de0ba2d06044bd222f6dd7a912"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2540b12fcc15e83087a093ebde5dfabfa5ef0e0707dfed0955b2bf8f09800750"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-CAE80613D5E29DC05A6A-R197-01","test":"TEST-CAE80613D5E29DC05A6A-R197-01","status":"NotRun"}]
r197_review: {"disposition":"Positive exact narrowly scoped private design candidate, not live authority or build evidence","remaining_gate":"Owner approval of exact QUERY-DIST1-fragment-merge-fixture private positive typed fixture role; Actual participant cut authority, transport/fanout, verified real fragment coverage and synchronized policy/result publication remain separately held; DIST-CUT0 fixture cannot certify them. Actual source/build/runtime NotRun."}
---

# Elastic sharding, placement and distributed query

**Revision 057:** [Scoped design refinement](383-r057-fragment-and-merge-contract.md); applies only to the named candidate profiles.

**Revision 053:** [Scoped design refinement](360-r053-distributed-depth-contract.md); applies only to the named candidate profiles.
**F77; G6 after F29–F33 and F75.** Existing contracts define consensus, epoch fencing and distributed decisions. This profile adds automatic plans, split/merge operations and qualified parallel query. Do not conflate node discovery with membership; new nodes are untrusted until scoped authentication, allowed placement, verified snapshot/log and authorized introduction.
 
## Control plane and topology
ShardMap metadata identifies disjoint typed key intervals [low,high), tenant/key/placement context, group+epoch, qualified consistency class and authoritative owner. Plan split/merge/move after measured load/skew, policy constraints, expected key distribution, capacity and reversible target feasibility. Decide only with matching topology/placement epochs. In first automatic mode enable independently per tenant/profile, bounds/hysteresis/cooldowns, one controlled transition per intersecting range and manual override. Dry-run estimates copy bytes, latency/quorum impact and potential outage; no hidden global throughput promise. Split: take verified snapshot, copy each candidate range, replay both relevant progress streams through common F, pin all required history, fence old ranges and publish destination mapping transactionally. Merge: require contiguous equal-policy ranges with compatible membership/keys/snapshot; validate coverage no overlap/gap, resolve outstanding prepared work and fence sources before one new map epoch. Movement/scale down never removes the last qualified copy. Abort only before commit or via verified newer migration, never by re-enabling old authority behind stale map.
 
Read program carries requested topology, versioned typed plan, source/shard frontiers, precision/collation/security and declared aggregation scope. Coordinator pushes only equivalent authorized fragments, tracks anti-dup replay identity and applies exact merge by stable key or profile ordering. Strong distributed reads require qualified coherent common frontier; otherwise state per-shard snapshots explicitly or reject. Partial results are terminally marked and off for money/integrity workflows. Cross-region writes use declared F33 interface only; partitions don't switch automatically to eventual semantics for authorized writes. Region choices apply to replicas, spill, backup and staging, not just home shard. Logical schema and driver contracts persist when moving qualified profiles; report unsupported provider capabilities.
 
**C-77:** hotspot transient vs sustained trigger, split two queues with commit at fence, merge preserving exact contiguous keys, stale routed mutation refusal, region/residency denial, node discovery not authorization, parallel aggregate parity and loss of required shard cannot look complete. Test elastic downsize cannot violate quorum or backup pins.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L6: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L11: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L6: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L6: literal candidate | Review context |
| Observability | L6: literal candidate | Review context |
| Testing | L13: literal candidate | Review context |
| Acceptance criteria | L9: literal candidate | Review context |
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


## Revision 197 — Candidate design closure

QUERY-DIST1-fragment-merge-fixture: This narrow positive role is a real deterministic private typed operation on an admitted complete synthetic fixture; not mocked EnginePort, actual network, history archive, live source, provider proof, policy grant, clock, receipt or publicly authorized database result. Fixture authority freezes expected identity/type/use context independently of arrived material. Hold original input immutable until complete semantic result or refusal; use original admitted Resource-owned grant, RetainedTicket and ChargedBuffer for exact logical backing, checked host conversions only after extent admission, measured fallible allocation, prepay output/copy/scratch and exact comparison/numeric limb work. No implicit fallback, partial success, provider activation, I/O or secret disclosure. Candidate/result remains fixture-owned and local. Actual implementation, selected build graph and runtime NotRun; live authority independently held.

Positive private fragment coordinator merge consuming complete independently frozen synthetic fragment expectations and arrived immutable typed fragment contents. Prior owner-approved DIST-CUT0 is fixture coverage classification only; the Query consumer validates and merges row payload without linking distributed implementation. Input expected plan identifies one authorized synthetic fixture scope, explicit shared fixture-cut tag (not live certified cut), nonzero local attempt identity, exactly one bound Relation descriptor/epoch, projected scalar fields and their exact types, primary Integer typed-key comparator and finite exact half-open disjoint role spans [lo,hi). Each role has unique expected source/partition ID and owner generation, required exact list of immutable expected input keys within its span (fixture inventory independently frozen before arrivals; no claimed row count alone), exact allowed fixture field-use and declared complete source extent. Reject missing input expectation, overlapping/gapped role span within requested range, role duplication, reversed/empty role span (empty row set for valid nonempty role allowed), or inconsistent descriptor/cut before admitting result. Role arrivals may be permuted. Each arrived fragment contains that role identity, original attempt/source/cut/owner generation, matching immutable span and typed result descriptor, strictly ascending exact unique key rows and explicit completion plus drained fixture ownership marker. Verify actual key membership sequence exactly equals independently expected keys, every key in span, row types/required presence and projected field eligibility; same key/different descriptor, count-only, missing tail or false terminal is failure. Store one checked held result per role. Exact replay allowed only if the same frozen identity and exact full typed row equality/extent match (not hash alone); replay does not increment accepted coverage. Contradictory replay or unexpected role fails whole attempt. Merge once when every role complete and all admitted fixture charges accounted: spans already sorted by lo, append each fragment's rows in its ascending key order to private output using checked staged capacity, verify global ascending unique keys and exact sum of expected lengths independently. No stable key projected unless explicitly admitted, no top-k, partial result, provider discovery or RPC. Output local fixture result with declared synthetic common-cut label only and exact ordered projection; cannot call it consensus-certified or global visibility evidence. If a sibling or cleanup proof missing, no complete result; no new query-owner distributed release. Actual certified topology/decision log, source transport/authentication/coverage and common real-cut final release held.

Default-off query-dist1-fragment-merge-fixture selector uses exact existing 146 normal-library paths from owner-approved QUERY-REPRO1-semantic-fixture excluding only reproducibility.rs and selects only additional Query execution/distributed.rs. Query direct normal edges unchanged catalog/types/numeric/model/transaction/security/resource/error; same inherited G1-V normal source closure, no optional neutral/parser, distributed/client/backup implementation edge, storage-memory/provider, executable host, testkit or new external/build/dev dependency. Shared exact Q0 reference source roles available internally but live Query/Transaction/EnginePort route not invoked. Existing Model/Types/Resource owner types unchanged. Exact selected source roles in scope inventory; no actual selected build claim.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [distributed.contract.md](../../crates/samueldb-query/src/execution/distributed.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-query/src/lib.contract.md) · [361-r053-query-implementation-handoff.md](361-r053-query-implementation-handoff.md) · [query.contract.md](../../crates/samueldb-distributed/src/query.contract.md) · [358-r053-model-depth-contract.md](358-r053-model-depth-contract.md) · [382-r057-cross-shard-transaction-contract.md](382-r057-cross-shard-transaction-contract.md).

**REQ-CAE80613D5E29DC05A6A-R197-01.** The QUERY-DIST1-fragment-merge-fixture private role MUST implement the positive exact typed algorithm and demonstrate complete scoped fixture evidence without claiming a live provider or broader authority.

**TEST-CAE80613D5E29DC05A6A-R197-01 (NotRun; verifies REQ-CAE80613D5E29DC05A6A-R197-01).** Expected [0,10) role A keys [1,8], [10,20) role B keys [11], shared fixture cut c7. A rows [(1,X),(8,Y)] B [(11,Z)], arriving B,A yields X,Y,Z exact ascending key. Duplicate identical A remains one role, missing B does not complete; A twice plus absent B fails. B cut c8, owner generation drift, B terminal lacking key11, overlap span, untyped cell or cleanup unproved each refuse. B expected empty set with valid role and complete drained empty fragment legitimately qualifies. Governing acceptance checks all semantic/custody negative controls; actual runtime NotRun.

**Design handoff disposition:** Positive exact narrowly scoped private design candidate, not live authority or build evidence.

**Remaining gate:** Owner approval of exact QUERY-DIST1-fragment-merge-fixture private positive typed fixture role; Actual participant cut authority, transport/fanout, verified real fragment coverage and synchronized policy/result publication remain separately held; DIST-CUT0 fixture cannot certify them. Actual source/build/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
