---
document_id: "SDB-DOC-7C414B5415C80D80BFD8"
title: "P021: local serializable predicate validation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 197
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/205-p021-serializable-predicate-conflicts"
contract_level: 3
design_path: "docs/implementation/205-p021-serializable-predicate-conflicts.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7C414B5415C80D80BFD8-R197-01"]
test_ids: ["TEST-7C414B5415C80D80BFD8-R197-01"]
referenced_requirement_ids: ["F13","P021"]
prior_document_sha256: "ffc429bfb786cf6ebce5f805db7943ee45f62a5a2352fdcdf9677f900a279ec9"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "01872901588e3794699fabfd4ed4b5b64d91bce87038cbda7015d308f3d8d0ba"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-7C414B5415C80D80BFD8-R197-01","test":"TEST-7C414B5415C80D80BFD8-R197-01","status":"NotRun"}]
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of the independent P021 exact fixture conflict evaluator/verification selector. Actual LOCAL-OCC1 multiwriter reservation, retained real journal, serialized decision, WAL/recovery and typed comparator activation remain unqualified."}
---

# P021: local serializable predicate validation

**Revision 062:** [Exact admission, validation and retry](403-r062-native-concurrent-writer-profile.md); separately named optional profile, no baseline D1C capability change.

**Revision 047:** [Scoped design refinement](315-r047-transaction-recovery-contract.md); this takes precedence for its named first profiles only.

**Restricted F13 candidate.** One fenced commit coordinator and one MVCC snapshot per transaction. Record all result-relevant typed point, range, or conservative whole-object dependencies; no remote read, untracked UDF effect or distributed serializability claim. If whole-object provenance also cannot be proved, refuse Serializable.

A read fence records tenant, exact object/schema/comparator generation, snapshot S and typed footprint. Record absence as well as presence, entire predicates including empty ranges and gaps, order/limit dependencies and constraint reads. LIMIT does not shrink scope absent explicit equivalent-proof rules. Savepoint rollback may discard writes, but must retain proof-relevant read dependencies. The committed change journal covers old and new keys for row changes, including non-key writes affecting results and metadata schema changes. A read of catalog-backed constraints also fences affected metadata. Pin retained evidence under declared budget and duration; expired pins and unavailable coverage refuse rather than assume no conflicting change.

At serialized decision under the writer fence, freeze private staging, recheck scope, epochs and ordinary write-write/constraint obligations. Compare complete changes in (S,current frontier] against read footprints. Old OR new range intersection conflicts, including key movement in/out. Intersections on typed half-open ranges use exact registered comparators. If safe, admit authoritative WAL decision. If conflicting or unprovable before any decision, return SerializationRetry (or explicit unavailable/budget reason) and require fresh cut. If a prior decision becomes ambiguous, resolve original scoped operation; never turn unknown durability into a safe retry or false abort. Denied/hidden row effects cannot produce unscoped failure detail.

Acceptance: empty [20,30) and insert 25 conflicts; insert 30 alone does not. 19→21, 29→30 and result-affecting in-range non-key changes conflict. In a disjoint-write guard test at most one overlapping read/write transaction commits write skew. Independently enumerate legal serial histories for small fixtures. Missing journal or changing comparator rejects before marker. Lost durable success returns original outcome when authorized.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | L7: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L9: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L9: literal candidate | Review context |
| Testing | L13: literal candidate | Review context |
| Acceptance criteria | L13: literal candidate | Review context |
| Traceability | L9: literal candidate | Review context |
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

### PREDICATE-FENCE0 independent exact conflict reference and verification cell
This is a genuine deterministic owner-side comparison algorithm, not the live LOCAL-OCC1 engine or a test-only duplicate. Use immutable fixture Scope {tenant[16], object[16], schema/comparator generation u64}, captured S u64 and decision frontier H u64 (H≥S), frozen list of point/range/whole-object read footprints. Native signed i64 keys only (mathematical comparison in this fixture), Point(k) includes exact k even absent; Range[lo,hi) requires lo≤hi, equality empty domain, not confused with nonempty range yielding zero rows; WholeObject covers all keys. Capture range read footprint regardless LIMIT or closed cursor; explicit fixture flag denotes complete sealed footprint. Any changed schema/comparator/tenant, missing read coverage or unproved scope is Unavailable/Refused, not safe validation. Metadata dependencies represented explicitly by fixture metadata-dependency marker; whole-object/typed range interpretation fences schema/comparator changes even if no row hit.
Input complete ordered per-commit journal of exact contiguous frontiers S+1 through H (empty when H=S); validate no skips/duplicates, use checked next only when successor needed, allow H=u64::MAX when final reached. Each commit holds immutable exact-scope list of changed rows old/new Option<i64> (at least one present, update equal keys permitted), non-key changes conservatively treated result-affecting, and metadata-change marker; empty changed-row list allowed only with explicit complete no-effect-at-scope fixture marker. Per-commit proof marker means supplied synthetic record completeness only, not actual retained evidence. Each record must match exact captured scope/generation, and complete input coverage proven before returning EligibleCandidate or conclusive Conflict (missing/journal invalid -> Unavailable/Refused; no partial conclusion). Compare every old OR new key against every sealed footprint: point equality; Range lo≤key<hi; WholeObject true. A row change hits if either endpoint matches (insert/delete/move/non-key effect included). Metadata change affecting captured dependency/comparator/schema conservatively Conflict. Do not reduce LIMIT footprints, compare only final values or treat missing old/new automatically as absence if provenance marker missing. Out-of-range change alone no conflict. Complete no-hit returns EligibleCandidate (not actual commit); any hit returns Conflict without public key contents; unavailable footprint/commit data refuses. No authoritative write decision, retry/receipt mint, actual chronology/provider. Resource grant charged before each length/element/record/comparison; no hidden allocation or buffer, immutable references and scalar boolean output. Worst-case O(f*c) comparisons for f footprints and c changed endpoints, plus actual journal validation; no arbitrary semantic cap on counts, checked work exhaustion no positive result.
Separate predicate-fence0-reference selector on samueldb-mvcc default off; exactly lib.rs and conflict.rs, normal direct Resource/g1-v and Error/g1-v only (defaults off), Resource→Error/Error→none; no Core/Types, actual MVCC provider or normal g1-v feature union. Test target serializable_predicate_fences at ../../tests/fault/serializable_predicate_fences.rs from crates/samueldb-mvcc with required selector; no new files, dev/build/external dependency or extra target. Exact 18 selected source paths 2 MVCC+15 inherited+1 test, x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.
PFV-01 captured [20,30) returned zero rows or LIMIT1 at27; scope same, S=10,H=11 exact insert25 conflicts, insert30 only eligible, insert19 only eligible. Existing point15 observed absent plus later insert15 conflict. PFV-02 old19→new21 and old29→new30 both conflict; non-key update (old,new=25) conflicts. PFV-03 S10,H12 insert25 then delete25, final absence unchanged; Conflict. Missing commit11, duplicate12 or changed comparator makes Unavailable, not no-conflict; record at S excluded and must not be supplied as eligible journal, H=S empty positive when source scope sealed. PFV-04 conflicting A/B declared read sets and writes under simulated ordered validation: A reads B range and commits first marker, B later original S validates A change intersecting B footprint -> Conflict; reverse symmetric; no actual dual commit claim. PFV-05 grant exhaust after first good record, complete negative or positive never emitted; unknown durable effect handling outside model. Independent expected intersections hand-computed; actual test runs owner evaluator only, no mock/parallel validation engine. All actual Rust tests NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [serializable_predicate_fences.contract.md](../../tests/fault/serializable_predicate_fences.contract.md) · [mvcc.md](crates/mvcc.md) · [Cargo.toml.contract.md](../../crates/samueldb-mvcc/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-mvcc/src/lib.contract.md) · [conflict.contract.md](../../crates/samueldb-mvcc/src/conflict.contract.md) · [403-r062-native-concurrent-writer-profile.md](403-r062-native-concurrent-writer-profile.md).

**REQ-7C414B5415C80D80BFD8-R197-01.** Predicate reference MUST compare complete original-snapshot footprints against every exact committed old/new change before returning conflict or eligible candidate, never equate that with actual serializable publication.

**TEST-7C414B5415C80D80BFD8-R197-01 (NotRun; verifies REQ-7C414B5415C80D80BFD8-R197-01).** PFV-01–05: independent interval/point expected outcomes, exact ABA and missing-journal refusal, synthetic ordered write-skew validation and grant stop; actual tests NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of the independent P021 exact fixture conflict evaluator/verification selector. Actual LOCAL-OCC1 multiwriter reservation, retained real journal, serialized decision, WAL/recovery and typed comparator activation remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
