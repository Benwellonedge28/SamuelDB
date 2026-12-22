---
document_id: "SDB-DOC-36E0F427512E81A63BF9"
title: "Implementation contract: samueldb-distributed"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "distributed"
contract_level: 2
design_path: "docs/implementation/crates/distributed.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["cluster","replication","transaction","security","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-36E0F427512E81A63BF9-R154-01","REQ-36E0F427512E81A63BF9-R154-02","REQ-36E0F427512E81A63BF9-R195-01"]
test_ids: ["TEST-36E0F427512E81A63BF9-EFF5EF978D","TEST-36E0F427512E81A63BF9-R154-01","TEST-36E0F427512E81A63BF9-R154-02","TEST-36E0F427512E81A63BF9-R195-01"]
referenced_requirement_ids: ["F31","F32","F33"]
prior_document_sha256: "de6c10c1d27112401619ef63f15f66f548de12cea9f5aa57ed934f79c829cc04"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "677d5b4d8bf0a85aece99f57cb9a73b0cdad871758a43337c753cccb551562ab"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-36E0F427512E81A63BF9-EFF5EF978D"],"dependency":["TEST-36E0F427512E81A63BF9-EFF5EF978D"],"failure":["TEST-36E0F427512E81A63BF9-EFF5EF978D"],"verification":["TEST-36E0F427512E81A63BF9-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-36E0F427512E81A63BF9-R154-01","test":"TEST-36E0F427512E81A63BF9-R154-01","status":"NotRun"},{"requirement":"REQ-36E0F427512E81A63BF9-R154-02","test":"TEST-36E0F427512E81A63BF9-R154-02","status":"NotRun"},{"requirement":"REQ-36E0F427512E81A63BF9-R195-01","test":"TEST-36E0F427512E81A63BF9-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# Implementation contract: samueldb-distributed

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** ShardMap,RoutingEpoch,MovePlan,CoordinatorRecord.
**Behavior:** Own multi-group routing, fence migration and durable distributed decision. Reject unsupported globally consistent modes.
**Allowed direct internal dependencies:** [cluster](cluster.md), [replication](replication.md), [transaction](transaction.md), [security](security.md), [core](core.md), [resource](resource.md), [error](error.md).
**Feature work:** [F31](../FEATURE-REGISTER.md#f31), [F32](../FEATURE-REGISTER.md#f32), [F33](../FEATURE-REGISTER.md#f33).
**Authority contracts:** [12-replication-and-placement](../12-replication-and-placement.md).

## Acceptance and failure handling
Move cannot leave dual writers; coordinator retry and prepared participant recovery provide one result.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-distributed/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-distributed/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-distributed/src/coordinator.rs` | Consensus-bound participant register and prepare receipts -> one durable decision, never decided by timeout. | Uncertain coordinator outcome must be looked up after restart. |
| `crates/samueldb-distributed/src/partition.rs` | **partition:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-distributed/src/shard.rs` | **shard:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-distributed/src/consensus.rs` | **consensus:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-distributed/src/transaction.rs` | **transaction:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-distributed/src/query.rs` | **query:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-distributed/src/routing.rs` | **routing:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-distributed/src/recovery.rs` | **recovery:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L13: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L8: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | L13: literal candidate | Review context |
| Persistence | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | L7: literal candidate | Review context |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L7: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-36E0F427512E81A63BF9-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `cluster`, `replication`, `transaction`, `security`, `core`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** ShardMap,RoutingEpoch,MovePlan,CoordinatorRecord.; existing IDs TEST-36E0F427512E81A63BF9-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** ShardMap,RoutingEpoch,MovePlan,CoordinatorRecord.; existing IDs TEST-36E0F427512E81A63BF9-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Move cannot leave dual writers; coordinator retry and prepared participant recovery provide one result.; existing IDs TEST-36E0F427512E81A63BF9-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Move cannot leave dual writers; coordinator retry and prepared participant recovery provide one result.; existing IDs TEST-36E0F427512E81A63BF9-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Multi-group routing, writer fencing and durable distributed coordinator decision under qualified profile.

Controlling and related design paths: [12-replication-and-placement.md](../12-replication-and-placement.md) · [lib.contract.md](../../../crates/samueldb-distributed/src/lib.contract.md).

### Normative behaviour and paired acceptance

**REQ-36E0F427512E81A63BF9-R154-01.** Distributed owner MUST require coherent global cut and exact participant closure for strong result.

**TEST-36E0F427512E81A63BF9-R154-01 (NotRun; verifies REQ-36E0F427512E81A63BF9-R154-01).** NotRun — Two shards report locally complete indexes but one lacks required transaction apply; no strong result.

**REQ-36E0F427512E81A63BF9-R154-02.** Distributed owner MUST preserve original unresolved operation identity across owner movement.

**TEST-36E0F427512E81A63BF9-R154-02 (NotRun; verifies REQ-36E0F427512E81A63BF9-R154-02).** NotRun — Prepare T on G1 then perform qualified handoff to G2; retry T with lost outcome cannot create replacement transaction.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

DT1-LEDGER0 proposed independently gated Inert DT1 coordinator decision/application evidence and exact range-route closure model. The proposed selector dt1-ledger0-reference is default off; exact selected distributed roles: lib.rs, consensus.rs, coordinator.rs, partition.rs, routing.rs, shard.rs, transaction.rs, recovery.rs. Normal direct edges distributed→Resource and distributed→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 23 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The owner-level interface/algorithm and complete fixtures are in the designated anchor. Real capability remains unsupported until separately qualified; no architectural authority or version change.

DIST-CUT0 proposed independently gated Fixture exact range reshaping phase and coherent query coverage classification. The proposed selector dist-cut0-reference is default off; exact selected distributed roles: lib.rs, rebalance.rs, query.rs. Normal direct edges distributed→Resource and distributed→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 18 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The owner-level interface/algorithm and complete fixtures are in the designated anchor. Real capability remains unsupported until separately qualified; no architectural authority or version change.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [192-distributed-durable-decision-fencing.md](../192-distributed-durable-decision-fencing.md) · [Cargo.toml.contract.md](../../../crates/samueldb-distributed/Cargo.toml.contract.md) · [193-distributed-participant-outcome-recovery.md](../193-distributed-participant-outcome-recovery.md) · [382-r057-cross-shard-transaction-contract.md](../382-r057-cross-shard-transaction-contract.md) · [275-p028-shard-split-merge.md](../275-p028-shard-split-merge.md) · [42-elastic-sharding-and-distributed-query.md](../42-elastic-sharding-and-distributed-query.md).

**REQ-36E0F427512E81A63BF9-R195-01.** DT1-LEDGER0 design MUST keep this exact selected local scope separate from broader distributed runtime. Additionally: DIST-CUT0 design MUST keep this exact selected local scope separate from broader distributed runtime.

**TEST-36E0F427512E81A63BF9-R195-01 (NotRun; verifies REQ-36E0F427512E81A63BF9-R195-01).** DT1-LEDGER0: try to treat candidate fixture result as actual authority; prohibited. Check exact role and dependency closure, no provider or runtime activation. Additionally: DIST-CUT0: try to treat candidate fixture result as actual authority; prohibited. Check exact role and dependency closure, no provider or runtime activation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
