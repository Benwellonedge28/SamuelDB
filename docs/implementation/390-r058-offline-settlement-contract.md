---
document_id: "SDB-DOC-4FDB2729EAA178851851"
title: "Replay under historical schema and one atomic group outcome"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/390-r058-offline-settlement-contract"
contract_level: 3
design_path: "docs/implementation/390-r058-offline-settlement-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4FDB2729EAA178851851-R195-01"]
test_ids: ["TEST-4FDB2729EAA178851851-R195-01"]
referenced_requirement_ids: ["F14","F27","F34","F35","F56"]
prior_document_sha256: "d300f0dbad6e130f85df6809b285cb5df8bb1fb690fef26c36d46cd13182023e"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "58ae790862deb143f6cc6a220403d28ddc9a5046754a52466e3c320e38b2ae94"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-4FDB2729EAA178851851-R195-01","test":"TEST-4FDB2729EAA178851851-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# Replay under historical schema and one atomic group outcome

**Revision 079:** [Typed independent checkpoints](../../crates/samueldb-sync/src/checkpoint.contract.md) and [projection-specific delivery identities](../../crates/samueldb-cdc/src/change_record.contract.md) protect resume and settlement without widening STREAM2.

**Revision 066:** [Cutover fences and prior outcomes](408-r066-offline-schema-cutover.md) govern receipt access after codec retirement and fresh effect admission.

**Revision 058 candidate · F14/F27/F34/F35/F56.** Refines [provisional groups](200-offline-provisional-batches.md), [bounded reconnect](201-offline-bounded-reconnect.md), [conflict reviews](226-p082-offline-conflict-resolution.md) and [offline inbox](323-r048-offline-change-contract.md).

## Translate authority-approved shape, not historical identity

Authenticate envelope and decode exact original declared schema before deriving target intent. Hold the original operation identity and historical canonical digest stable. First compatibility permits only authority-published rename/metadata proof whose referenced stable IDs, exact types/comparators, keys/defaults/constraints, policy and base/effect meaning are unchanged. Bind new effect digest separately to original envelope, both descriptor generations and approved transform. If any dependency is unknown or changed, return SchemaReviewRequired without side effects or implicit resubmission; reviewed replacement uses a linked new identity. Fixture balance→amount with unchanged FieldID and shape replays once after lost reply. Changed scale or comparison returns review-required instead of interpreting old bytes as new.

## Settle the group, not a subset

Freeze ordered membership and member digests at original seal. Authority commits all accepted effects plus one group terminal receipt, or no effects plus a definitive whole-group conflict/refusal. Member diagnostic references do not grant independent acceptance or retries. Device verifies the complete scoped atomic receipt and applies provisional overlay removal, exact dedupe and delivery prefix advance in one local transaction. Partial/lost/unsigned response leaves the original group provisional. Review may produce a fresh linked group only; it never commits a subset under the old ID. Fixture debit and credit, stale credit plus truncated debit-only response: neither applies or clears provisional state. After an approved corrected group commits and response is lost, resolve that whole group without replay.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L9: Translate authority-approved shape, not historical identity | Review section |
| Does not own | L9: Translate authority-approved shape, not historical identity | Review section |
| Requirements | L11: literal candidate | Review context |
| Invariants | L15: literal candidate | Review context |
| Dependencies | L11: literal candidate | Review context |
| Data model | L1: Replay under historical schema and one atomic group outcome | Review section |
| Interfaces | L15: literal candidate | Review context |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L11: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L15: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L11: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | L15: literal candidate | Review context |
| Testing | L11: literal candidate | Review context |
| Acceptance criteria | L15: literal candidate | Review context |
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


## Revision 195 — Candidate design closure

### Proposed OFF1-SETTLE0: Pure OFF1 ordered-group settlement and nonfinancial grow-only set merge reference
Fixed immutable operation identity includes tenant/device IDs [16], device incarnation u64, sequence u64, operation key[16], request digest D32, historical schema digest D32, expected base version u64, original semantic class. Group fixture contains group ID[16], sealed digest D32 and borrowed ordered contiguous increasing sequence entries (strict +1 checked, overflow only before a successor necessary). Reject empty group, duplicate key (compare each key against all prior entries under charged comparisons), digest substitution and noncontiguous sequence; preserve original membership and historical digest; no actual signing or canonical digest computation. A matching group applies only from complete received evidence list of identical membership/identities and digests in exact order, one complete synthetic owner terminal decision covering same group scope and digest. Represent local state Provisional, Submitted, Unknown or terminal Accepted/Rejected/Conflict with decision identity. Transfer-only acknowledgement transitions Provisional→Submitted, EOF/unknown response→Unknown; complete matching decision can settle once from provisional/submitted/unknown. Reject partial/mismatched terminal without altering old state. Exact repeated terminal returns Existing; conflicting terminal evidence→ConflictEvidence unchanged. In Accepted settlement candidate, suggest atomic local removal of entire provisional overlay and dedupe + applied frontier advance to group last only when expected previous checkpoint immediately precedes first sequence and all earlier group coverage known; checked predecessor+1, leave gap unresolved. Rejected/conflict can record terminal group disposition but no accepted effects; release scope/progress only under separately supplied applicable existing local owner proof. This cell returns candidate transition, never writes checkpoint, overlay or receipt.
Nonfinancial grow-only set fixture: explicit existing stable ObjectID/FieldID, same eligible historical and current exact types/comparator, live object and approved grow-only/add-only markers, original base/effect identity; elements fixed 16-byte opaque raw ordered test labels. Sorted strict unique borrowed old set A and additions B; two-pointer sorted union comparison emits unique labels into caller-owned private fixed-capacity output slice only after complete dry-run count and input validation/work check. Since output might be caller-visible mutable borrow, choose instead compute UnionNth and cardinality via repeated independent grant-metered pass returning one copied label and total count; no partial output list, missing ordinal explicit None with proved cardinality. Compare byte-lexicographically, on equal consume both once. Inputs frozen exact snapshots via borrowed immutability. Default reject deleted/recreated object, wrong/financial semantics, changed comparator/schema type, deletion operation, base proof unavailable. A type-approved metadata-only rename may pass eligibility if all stable referenced ID/type/key/default/constraint/comparator/policy/effect fingerprints exactly equal; original schema/digest retained and separately supplied derived effect binding remains inert, not automatic translation. Complexity O(n+m) per set count/ordinal; group validation O(g²) worst case for duplicate identity without allocation, ordered receipt match O(g); grant work checked and no prefix output if incomplete. Scope supports pure review/settlement of synthetic evidence, no real OFF1 credentials, store, migration, transport, mutation or arbitrary typed set codecs.

### Selected roles and dependency closure
The proposed selector off1-settle0-reference is default off; exact selected sync roles: lib.rs, change.rs, checkpoint.rs, conflict.rs, offline.rs, reconciliation.rs, schema_sync.rs, synchronizer.rs. Normal direct edges sync→Resource and sync→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 23 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun.

### Independent fixture acceptance
OF0-01 group G sequences 8,9 with checkpoint7, send staged -> Submitted; lose result -> Unknown unchanged overlay; partial A-only -> no settlement; exact complete Accepted G with matching digest and expected checkpoint -> candidate whole removal and checkpoint9; duplicate Existing. Alter membership under same group ID -> ConflictEvidence, no apply. OF0-02 same group matching decision but checkpoint6 -> Gap no advance or removal; changed historical schema/digest no silent rewrite. OF0-03 old set [A,C], additions [B,C] → cardinality3, ordinal0=A,1=B,2=C,3=None. Replaying B additions over [A,B,C] yields same count/list. Deleted/recreated ObjectID or financial field denied. OF0-04 rename same FieldID and matching shape fingerprints -> fixture-compatible, changed scale/key/default/policy -> ReviewRequired. OF0-05 Rejected whole group records only disposition, no accepted operation; missing terminal proof leaves provisional/Unknown.

No authority is transferred by this model. A positive fixture output is a deterministic expected observation or candidate transition; actual owner permission, custody, publication or proof must be independently acquired in the broader profile, not constructed from supplied booleans or hashes. Applicability limited to this selected fixture graph. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [sync.md](crates/sync.md) · [Cargo.toml.contract.md](../../crates/samueldb-sync/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-sync/src/lib.contract.md) · [change.contract.md](../../crates/samueldb-sync/src/change.contract.md) · [checkpoint.contract.md](../../crates/samueldb-sync/src/checkpoint.contract.md) · [conflict.contract.md](../../crates/samueldb-sync/src/conflict.contract.md) · [offline.contract.md](../../crates/samueldb-sync/src/offline.contract.md) · [reconciliation.contract.md](../../crates/samueldb-sync/src/reconciliation.contract.md) · [schema_sync.contract.md](../../crates/samueldb-sync/src/schema_sync.contract.md) · [synchronizer.contract.md](../../crates/samueldb-sync/src/synchronizer.contract.md) · [200-offline-provisional-batches.md](200-offline-provisional-batches.md) · [201-offline-bounded-reconnect.md](201-offline-bounded-reconnect.md) · [408-r066-offline-schema-cutover.md](408-r066-offline-schema-cutover.md) · [admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../crates/samueldb-error/src/error_code.contract.md).

**REQ-4FDB2729EAA178851851-R195-01.** OFF1-SETTLE0 MUST implement precisely the selected bounded reference algorithm and preserve the separation from actual live authorities.

**TEST-4FDB2729EAA178851851-R195-01 (NotRun; verifies REQ-4FDB2729EAA178851851-R195-01).** OFF1-SETTLE0: all independent fixture vectors defined above must match expected outputs and negative controls, with no forbidden owner/provider invocation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
