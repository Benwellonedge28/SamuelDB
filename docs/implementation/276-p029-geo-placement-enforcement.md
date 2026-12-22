---
document_id: "SDB-DOC-08D9358B6F143E7DC656"
title: "P029 · Geo-placement enforcement (DIST-PLACE1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/276-p029-geo-placement-enforcement"
contract_level: 3
design_path: "docs/implementation/276-p029-geo-placement-enforcement.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-08D9358B6F143E7DC656-R195-01"]
test_ids: ["TEST-08D9358B6F143E7DC656-881FD940F9","TEST-08D9358B6F143E7DC656-R195-01"]
referenced_requirement_ids: ["F28","F32","P029"]
prior_document_sha256: "c409d016b5d1249456cc458d99303471822b93a1d9ceb04549c7c8c2c88c0cd2"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "55c6e63400c3a1764efe0706c9e75976a721e4c504605013b3b426918c6d6c6a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-08D9358B6F143E7DC656-881FD940F9"],"verification":["TEST-08D9358B6F143E7DC656-881FD940F9"]}}
paired_requirement_tests: [{"requirement":"REQ-08D9358B6F143E7DC656-R195-01","test":"TEST-08D9358B6F143E7DC656-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# P029 · Geo-placement enforcement (DIST-PLACE1)

**Revision 057:** [Scoped design refinement](385-r057-distributed-policy-contract.md); applies only to the named candidate profiles.

**Revision 055:** [Scoped design refinement](373-r055-transfer-governance-contract.md); applies only to the named candidate profiles.

**Revision 049:** [Scoped design refinement](334-r049-replication-recovery-evidence.md); this takes precedence for its named first profiles only.

**Revision 045 · candidate design, not an implementation.** [F28](features/F28.md) · [F32](features/F32.md) · [Existing owner contract](../../crates/samueldb-governance/src/residency.contract.md).

## Scope, authority and contract

An authenticated placement decision binds current policy generation, object, artifact class, eligible region/fault-domain identity and key domain. Verify before transmission or allocation at any persistent intermediary, covering base bytes, WAL, indexes, backups, spills and staging. Promotion requires normal quorum, applied frontier and fresh authorized placement. Journal destination verification, authority transfer and retirement. A new prohibition fences affected read/write and copy paths at activation; legacy copies awaiting purge are tracked separately and neither a logical fence nor cancellation certifies physical compliance. Recover by rechecking current policy before continuing any transfer.

## Acceptance evidence

Fixture: voters A/B/C are eligible and D is not. Isolate A and C from B. B cannot promote alone and sends no WAL to D; restoring eligible B–C quorum can resume under the same policy.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Scope, authority and contract | Review section |
| Ownership | L11: Scope, authority and contract | Review section |
| Does not own | L11: Scope, authority and contract | Review section |
| Requirements | L19: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L13: literal candidate | Review context |
| Security | L13: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L19: literal candidate | Review context |
| Observability | L15: Acceptance evidence | Review section |
| Testing | L15: Acceptance evidence | Review section |
| Acceptance criteria | L15: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-08D9358B6F143E7DC656-881FD940F9 | 15 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L12–15, Scope, authority and contract; L14: An authenticated placement decision binds current policy generation, object, artifact class, eligible region/fault-domain identity and key domain. Verify before transmission or allocation at any persistent intermediary, covering base bytes, WAL, indexes, backups, spills and staging. Promotion requires normal quorum, applied frontier and fresh authorized placement. Journal destination verification, authority transfer and retirement. A new prohibition fences affected read/write and copy paths at a […]; existing IDs TEST-08D9358B6F143E7DC656-881FD940F9 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L16–22, Acceptance evidence; L18: Fixture: voters A/B/C are eligible and D is not. Isolate A and C from B. B cannot promote alone and sends no WAL to D; restoring eligible B–C quorum can resume under the same policy.; existing IDs TEST-08D9358B6F143E7DC656-881FD940F9 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

### Proposed PLACE-FIX0: Deterministic eligible-node placement proposal and discovery/health/replacement observations
Inert immutable fixture policy includes group/object ID[16], policy generation u64, eligible region and fault-domain labels [16], requested number of replicas u64, specific allowed placement-class/key-domain D32, exact candidate topology epoch. Borrow strictly ascending unique NodeID descriptors, each incarnation u64, endpoint label[16], region/domain[16], topology epoch, placement/key class, role Observer/Learner/Voter fixture, capability and authorized-placement markers, health observation state and validity expiry u64. No real permissions, address lookup, peer connection or topology mutation. Discovery descriptor is candidate only; compare exact authenticated-fixture identity marker+incarnation+generation to expected to classify same binding or replacement, never issue vote grant. Health classification uses explicit now u64, observed tick≤now and now<expiry, matching incarnation/config; invalid observation or expiry → Unknown, no eviction. Placement candidate must independently satisfy all policy constraints, matching current topology and markers; no unknown evidence treated as eligible. Prefer deterministic ascending NodeID among eligible candidates (fixture-specific tie rule, not optimizer); for requested replica count k, compute number eligible checked and kth eligible index by complete scan. For k=0 invalid request; insufficient count → Infeasible with no selected set; on enough, return nth eligible candidate for n<k under exact frozen input. If distinct fault domains required, choose first eligible NodeID in each new domain; determine prior eligible distinct domain by rescanning earlier eligible candidates before count; O(n²) no allocation, no mixed policy. No actual copy or placement, output candidate only. Rebalance planning record binds exact original range/target and topology generation, stage Planned vs possibly HandedOff, newer topology prior to handoff invalidates plan, after handoff unknown retains original move identity; reconciliation only exact original move terminal fixture marker, not substitute destination. Return advisory state not dispatch action. Resource metering under existing grant; no external providers, network, allocation or credentials.

### Selected roles and dependency closure
The proposed selector place-fix0-reference is default off; exact selected cluster roles: lib.rs, discovery.rs, health.rs, placement.rs, rebalancing.rs. Normal direct edges cluster→Resource and cluster→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 20 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun.

### Independent fixture acceptance
PF0-01 policy region R, key K, distinct failure domains requires 2; sorted A eligible R/domain1, B eligible R/domain1, C eligible R/domain2, D prohibited outside R; proposed A,C, never B+D. If C expiry/unknown/constraint mismatch, infeasible; no weaker policy fallback. PF0-02 endpoint reused by changed incarnation: discovery candidate replacement, old health expired Unknown, no voter removal. PF0-03 plan target C under E, before handoff E+1 -> obsolete; after possible handoff E+1 removing C -> unresolved original, exact matching terminal C result only. PF0-04 invalid topology duplicate IDs or partial work before full eligibility count returns failure no selected candidates.

No authority is transferred by this model. A positive fixture output is a deterministic expected observation or candidate transition; actual owner permission, custody, publication or proof must be independently acquired in the broader profile, not constructed from supplied booleans or hashes. Applicability limited to this selected fixture graph. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [cluster.md](crates/cluster.md) · [Cargo.toml.contract.md](../../crates/samueldb-cluster/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-cluster/src/lib.contract.md) · [discovery.contract.md](../../crates/samueldb-cluster/src/discovery.contract.md) · [health.contract.md](../../crates/samueldb-cluster/src/health.contract.md) · [placement.contract.md](../../crates/samueldb-cluster/src/placement.contract.md) · [rebalancing.contract.md](../../crates/samueldb-cluster/src/rebalancing.contract.md) · [12-replication-and-placement.md](12-replication-and-placement.md) · [334-r049-replication-recovery-evidence.md](334-r049-replication-recovery-evidence.md) · [admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../crates/samueldb-error/src/error_code.contract.md).

**REQ-08D9358B6F143E7DC656-R195-01.** PLACE-FIX0 MUST implement precisely the selected bounded reference algorithm and preserve the separation from actual live authorities.

**TEST-08D9358B6F143E7DC656-R195-01 (NotRun; verifies REQ-08D9358B6F143E7DC656-R195-01).** PLACE-FIX0: all independent fixture vectors defined above must match expected outputs and negative controls, with no forbidden owner/provider invocation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
