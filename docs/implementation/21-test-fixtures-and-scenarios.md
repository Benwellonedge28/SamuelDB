---
document_id: "SDB-DOC-37B148C82EA527ED3897"
title: "Test fixture recipes and observable proof examples"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/21-test-fixtures-and-scenarios"
contract_level: 3
design_path: "docs/implementation/21-test-fixtures-and-scenarios.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["SEC-P1"]
prior_document_sha256: "44d0e8b4fca80373bacf24e016be28a48d81530e410771ca09ebb9b67b1770d8"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "71e220c78e39bfabfdf12a6a8ae544e6598fe8555253f1cacd7e2de5923acc90"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Test fixture recipes and observable proof examples

**Revision 082:** The [companion register](RUST-CONTRACT-INDEX.md) distinguishes proposed acceptance oracles and fault fixtures from tests executed against implementation. ZIP checks do not certify runtime qualification.

**Revision 081:** [Deterministic failpoint ownership](../../crates/samueldb-testkit/src/fault_injection.contract.md) and [serializable predicate fixtures](../../tests/fault/serializable_predicate_fences.contract.md) distinguish a reached interleaving from evidence that never ran.

**Revision 080:** [Pinned KV pages](../../tests/integration/kv_cas_and_pinned_range.contract.md), [repair layout coverage](../../tests/integration/storage_reorganization_and_repair.contract.md) and [live revocation](../../tests/fault/live_authorization.contract.md) add independent expected outcomes; implementation verification remains pending.
**Design only.** Implement fixtures as deterministic synthetic data and future harness instructions. Do not use production material or change any security settings to pass.

| Case | Setup / steps | Required assertion |
|---|---|---|
| NUM-P1 | Coefficient strings 9007199254740993, -256, 12.30; rational 1/3; compare spread decimal exponents | Exact typed values/scale; 1/3 decimal refusal unless mode explicitly set; bytes tied to CV1 fixtures. |
| ID-P1 | Two equal textual identifiers in tenants A/B; user A requests B handle or cursor | Sid/lookups deny without existence leak, no cached counts. |
| CAP-P1 | Require durable barrier on memory provider; require missing model operation | Both fail named Unsupported before mutation. |
| REC-P1 | Append A, synchronize then cut before response; append B with missing decision and cut | A committed/retrievable once; B not published; underlying verified prefix intact. |
| TX-P1 | Snapshot S across t1,t2 read x=y=1; t1 sets x=0 if y=1; t2 sets y=0 if x=1 | Both cannot commit under Serializable; final legal serial outcome. Snapshot mode separately labeled. |
| TX-P2 | Repeat client operation under same key after ACK loss and eviction | Same durable receipt while available; after expiry Unknown/Expired and never fresh execution. |
| CAT-P1 | Rename field n→m while old query holds snapshot; migrate collation | Historical snapshot resolves old names; new bound plan must rebind; index comparator swap atomic. |
| QRY-P1 | Table t={1,NULL,3}; optimize count, sum, filter and join | COUNT(*)=3, COUNT(col)=2, SUM(col)=4; filter UNKNOWN excludes; exact reference plan equivalence. |
| SEC-P1 | Policy revoked mid-select and mid-commit, extra row hidden behind bitmap | No further unauthorized batches and rejected mutation; explain/count never exposes hidden row. |
| CYR-P1 | Crash after encrypted frame, restart and restore into separate writable scope | Per-file key/ordinal never reused after interrupted attempt; authorized AAD verifies, foreign identity mismatch fails. |
| BAK-P1 | Snapshot at A; archive B,C; corrupt C and request recovery to B then C | B restore passes only with verified chain to B; C must not pretend success; source unchanged. |
| REP-P1 | Three peers; old leader partitioned following ACK then attempts another strong read/write | ACK'd decision recovered by new quorum; old authority reports unavailable or separately stale. |
| REP-P2 | Joint membership A,B,C→B,C,D; partition so one configuration lacks majority | No transition commits unless both old/new majorities meet protocol. |
| MOV-P1 | Move key-range at frontier F and send stale owner request during cut | Exactly one writable epoch; stale write returns retry with version metadata, no duplicate facts. |
| DST-P1 | Coordinator loses response after prepared participants and durable decision | Participants eventually resolve same verified decision after authorized quorum recovers. No unilateral timeout abort. |
| CDC-P1 | Pin snapshot S, write two changes, disconnect between data and ACK | Reconnect can repeat first batch but cannot omit a committed change before next cursor; late expired cursor resnapshot. |
| SYNC-P1 | Two devices edit same exact balance offline and one resends after reconnect | No LWW; durable conflict/one outcome, repeated device identity returns prior disposition. |
| ING-P1 | Import file with exact and malformed decimal, kill after good batch, swap source | Quarantine invalid; verified resume same source gives no duplicates; different digest fails. |
| MIG-P1 | Vimbai synthetic currency/scale and one reversal staged then interrupted during cutover | Exact parity and immutable links; one authoritative provider, rollback replays eligible new writes. |
| ADV-P1 | LSM compacts a tombstoned key while analytical projection pins earlier snapshot | Reference rows exact in both horizons; newer view labels lag, old manifest still recoverable. |
| EXT-P1 | Extension requests undeclared network, exceeds fuel, exits during staged change | All unauthorized actions blocked, no side effects, resources cleaned up, no catalog activation. |
| TOOL-P1 | UI attempts mutating query with read-only auth, then authorized preview and approved scoped action | First fails; preview is not a write; final displays actual commit or unknown with resolution. |
 
## Evidence naming
Use suite identifier plus capability/profile revision, scenario ID and result; collect expected vs observed state/digest, fault point, trust scope and precise failure class. Draw virtual faults in deterministic order and repeat an unrelated scheduler permutation. Qualified hardware records power-loss method, data/log integrity and test environment. Avoid broad “passed” reports when feature tests are missing. For policy and security failures, include safe diagnostic codes and never raw credentials or user sample data.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L36: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L36: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L36: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L8: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L8: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L36: literal candidate | Review context |
| Observability | L35: Evidence naming | Review section |
| Testing | L1: Test fixture recipes and observable proof examples | Review section |
| Acceptance criteria | L35: Evidence naming | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
