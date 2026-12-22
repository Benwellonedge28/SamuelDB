---
document_id: "SDB-DOC-074825D2C387528EEF5A"
title: "P028 · Shard split or merge cutover (DIST-RANGE1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/275-p028-shard-split-merge"
contract_level: 3
design_path: "docs/implementation/275-p028-shard-split-merge.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-074825D2C387528EEF5A-R195-01"]
test_ids: ["TEST-074825D2C387528EEF5A-29125E7532","TEST-074825D2C387528EEF5A-R195-01"]
referenced_requirement_ids: ["F32","F33","P028"]
prior_document_sha256: "781f2f394299417cb5dcd2c1b143419e5ca8fad651eea1c95c5f22de8836cba0"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fe0c6505c10f4de90cd79eb0b65e80ba85fafe2556ae041761f598916c4afbd6"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-074825D2C387528EEF5A-29125E7532"],"verification":["TEST-074825D2C387528EEF5A-29125E7532"]}}
paired_requirement_tests: [{"requirement":"REQ-074825D2C387528EEF5A-R195-01","test":"TEST-074825D2C387528EEF5A-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# P028 · Shard split or merge cutover (DIST-RANGE1)

**Revision 077:** [Per-source convergence](../../crates/samueldb-distributed/src/rebalance.contract.md) verifies separate source frontiers and [authenticated no-effect spans](../../crates/samueldb-replication/src/stream.contract.md) before topology publication.

**Revision 057:** [Scoped design refinement](382-r057-cross-shard-transaction-contract.md); applies only to the named candidate profiles.

**Revision 053:** [Scoped design refinement](360-r053-distributed-depth-contract.md); applies only to the named candidate profiles.

**Revision 046 refinement:** [Exact scoped decision](311-distributed-and-science-evidence-reconciliation.md). Where this applies, it takes precedence over the prior candidate wording; all unspecified profiles remain separate.

**Revision 045 · candidate design, not an implementation.** [F32](features/F32.md) · [F33](features/F33.md) · [Existing owner contract](../../crates/samueldb-distributed/src/rebalance.contract.md).

## Scope, authority and contract

PlanReshape compares source generations and defines canonical half-open replacement coverage. Merge requires adjacent inputs in the same table, placement class and compatibility epoch. Journal Planned → Copying → CatchingUp → Fenced → Published → Retired. Copy frontier F and protected history, tombstones, index/constraint state and durable receipts; apply later changes in order and verify coverage through a final write fence. Settle existing prepares through transaction authority before atomic catalog publication of new maps and owner generations. Destinations reject prepublication writes and former owners reject postpublication writes. Pin old reader history or explicitly invalidate resumptions. Before publication cancellation may clean staging and restore admission after confirming no publication; after publication reversal is a new plan.

## Acceptance evidence

Fixture: split [0,100) at 50, crash after publication. Recovery routes 49 left and 50 right, returns prior idempotent receipts and never reopens the obsolete writer.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: Scope, authority and contract | Review section |
| Ownership | L13: Scope, authority and contract | Review section |
| Does not own | L13: Scope, authority and contract | Review section |
| Requirements | L21: literal candidate | Review context |
| Invariants | L19: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L15: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L15: literal candidate | Review context |
| Resource safety | L15: literal candidate | Review context |
| Security | L21: literal candidate | Review context |
| Errors | L15: literal candidate | Review context |
| Recovery | L19: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L15: literal candidate | Review context |
| Observability | L17: Acceptance evidence | Review section |
| Testing | L17: Acceptance evidence | Review section |
| Acceptance criteria | L17: Acceptance evidence | Review section |
| Traceability | L15: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-074825D2C387528EEF5A-29125E7532 | 17 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L14–17, Scope, authority and contract; L16: PlanReshape compares source generations and defines canonical half-open replacement coverage. Merge requires adjacent inputs in the same table, placement class and compatibility epoch. Journal Planned → Copying → CatchingUp → Fenced → Published → Retired. Copy frontier F and protected history, tombstones, index/constraint state and durable receipts; apply later changes in order and verify coverage through a final write fence. Settle existing prepares through transaction authority before atomic c […]; existing IDs TEST-074825D2C387528EEF5A-29125E7532 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L18–24, Acceptance evidence; L20: Fixture: split [0,100) at 50, crash after publication. Recovery routes 49 left and 50 right, returns prior idempotent receipts and never reopens the obsolete writer.; existing IDs TEST-074825D2C387528EEF5A-29125E7532 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

### Proposed DIST-CUT0: Fixture exact range reshaping phase and coherent query coverage classification
Shape fixture signed i64 half-open boundaries and immutable operation scope/range map generation. Split requires old [lo,hi) and strict interior split m lo<m<hi; propose two adjacent ranges [lo,m),[m,hi), distinct target IDs and qualified placement markers. Merge requires same object/class/compatibility, adjacent [a,b),[b,c) with distinct sources; propose exact [a,c) and fresh target identity marker. No movement/copy. Pure phase record Planned, Copying, CatchingUp, Fenced, Published, Retired, Unknown with original plan identity D32, map epoch, per-source expected frontier and target progress entries (borrowed sorted list). Forward transitions only with exact plan/generation evidence marker; verify all expected source IDs and exact completed bounded frontiers, target caught through each final fence, old-generation enrollment drained marker, placement and committed next map marker before Published. Checked map epoch successor; prior cancellation pre-Published and definitely no publication may propose staging disposal; uncertain handoff remains Unknown/recover original, after Published no rollback (reverse new plan). Retired only all old-reader/writer cleanup and retention release markers. Distinct source frontiers not collapsed into max; missing/duplicate/mismatched evidence blocks candidate.
Strong query coverage check consumes frozen expected participant list sorted unique IDs under same requested scope/coherent cut descriptor D32, per-participant expected cut/epoch, and returned ordered completion markers with exact matching participant, cut and authorization. Validate all IDs and contents including no duplicate, then exact merge; every participant must have complete authorized current-cut result marker. Return WholeCoverageCandidate if all match; absent/partial/other cut/refusal gives Incomplete/Gap without merged user data, hidden missing IDs, or inferred empty result. No actual query engine, result merge algorithm, global ordering, consensus or strong consistency proof; real strong query needs separately qualified coherent cut. Both reusable pure validators over exact immutable fixture records with Resource work meter and no heap. Movement phase has fixed scalar output; borrowed lists merged once after validation.

### Selected roles and dependency closure
The proposed selector dist-cut0-reference is default off; exact selected distributed roles: lib.rs, rebalance.rs, query.rs. Normal direct edges distributed→Resource and distributed→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 18 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun.

### Independent fixture acceptance
DC0-01 split [0,100) at50 -> [0,50),[50,100), key49 left/50 right under fixture range comparison; split at0 invalid. Merge adjacent verified same-object [0,50),[50,100) -> [0,100), gap refutes. DC0-02 per-source A expected40, B expected60; target evidence A40,B59 -> cannot Fenced/Published; exact A40,B60 plus all independent drain/fence/publish markers required. After Published cancel no reversal; Unknown resolves same plan. DC0-03 query expected shards A,B,C at frozen cut, A/B complete and C absent -> incomplete, no result; C different cut -> Gap; all exact complete → coverage candidate only. Work stop before full scan no positive.

No authority is transferred by this model. A positive fixture output is a deterministic expected observation or candidate transition; actual owner permission, custody, publication or proof must be independently acquired in the broader profile, not constructed from supplied booleans or hashes. Applicability limited to this selected fixture graph. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [distributed.md](crates/distributed.md) · [Cargo.toml.contract.md](../../crates/samueldb-distributed/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-distributed/src/lib.contract.md) · [rebalance.contract.md](../../crates/samueldb-distributed/src/rebalance.contract.md) · [query.contract.md](../../crates/samueldb-distributed/src/query.contract.md) · [382-r057-cross-shard-transaction-contract.md](382-r057-cross-shard-transaction-contract.md) · [42-elastic-sharding-and-distributed-query.md](42-elastic-sharding-and-distributed-query.md) · [admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../crates/samueldb-error/src/error_code.contract.md).

**REQ-074825D2C387528EEF5A-R195-01.** DIST-CUT0 MUST implement precisely the selected bounded reference algorithm and preserve the separation from actual live authorities.

**TEST-074825D2C387528EEF5A-R195-01 (NotRun; verifies REQ-074825D2C387528EEF5A-R195-01).** DIST-CUT0: all independent fixture vectors defined above must match expected outputs and negative controls, with no forbidden owner/provider invocation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
