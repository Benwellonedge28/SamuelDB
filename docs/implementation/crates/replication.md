---
document_id: "SDB-DOC-20F1636311416F2EC0ED"
title: "Implementation contract: samueldb-replication"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "replication"
contract_level: 2
design_path: "docs/implementation/crates/replication.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["cluster","wal","transaction","storage-api","platform","protocol","core","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-20F1636311416F2EC0ED-R154-01","REQ-20F1636311416F2EC0ED-R154-02","REQ-20F1636311416F2EC0ED-R195-01"]
test_ids: ["TEST-20F1636311416F2EC0ED-EFF5EF978D","TEST-20F1636311416F2EC0ED-R154-01","TEST-20F1636311416F2EC0ED-R154-02","TEST-20F1636311416F2EC0ED-R195-01"]
referenced_requirement_ids: ["F29","F30","F31"]
prior_document_sha256: "39949c1053692a6c7471ffd5ff941c239557891c0eaf9a1c614118a859d9d81d"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4fa4ac45084c747011208725e1a6eddbf263fad98eaaf73fc756bb78884b37b8"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-20F1636311416F2EC0ED-EFF5EF978D"],"dependency":["TEST-20F1636311416F2EC0ED-EFF5EF978D"],"failure":["TEST-20F1636311416F2EC0ED-EFF5EF978D"],"verification":["TEST-20F1636311416F2EC0ED-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-20F1636311416F2EC0ED-R154-01","test":"TEST-20F1636311416F2EC0ED-R154-01","status":"NotRun"},{"requirement":"REQ-20F1636311416F2EC0ED-R154-02","test":"TEST-20F1636311416F2EC0ED-R154-02","status":"NotRun"},{"requirement":"REQ-20F1636311416F2EC0ED-R195-01","test":"TEST-20F1636311416F2EC0ED-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# Implementation contract: samueldb-replication

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** Term,LogIndex,ReplicaState,AppendEntries,InstallSnapshot.
**Behavior:** Implement persisted votes/logs and leader/follower decisions, confirming replica ACK only after barriers.
**Allowed direct internal dependencies:** [cluster](cluster.md), [wal](wal.md), [transaction](transaction.md), [storage-api](storage-api.md), [platform](platform.md), [protocol](protocol.md), [core](core.md), [error](error.md).
**Feature work:** [F29](../FEATURE-REGISTER.md#f29), [F30](../FEATURE-REGISTER.md#f30), [F31](../FEATURE-REGISTER.md#f31).
**Authority contracts:** [12-replication-and-placement](../12-replication-and-placement.md).

## Acceptance and failure handling
Lost leader after quorum, stale term, snapshot install and strong read index safety.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-replication/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-replication/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-replication/src/replica.rs` | **replica:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-replication/src/stream.rs` | **stream:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-replication/src/apply.rs` | **apply:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-replication/src/acknowledgement.rs` | **acknowledgement:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-replication/src/lag.rs` | **lag:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-replication/src/verification.rs` | **verification:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L8: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | L7: literal candidate | Review context |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-20F1636311416F2EC0ED-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `cluster`, `wal`, `transaction`, `storage-api`, `platform`, `protocol`, `core`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** Term,LogIndex,ReplicaState,AppendEntries,InstallSnapshot.; existing IDs TEST-20F1636311416F2EC0ED-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** Term,LogIndex,ReplicaState,AppendEntries,InstallSnapshot.; existing IDs TEST-20F1636311416F2EC0ED-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Lost leader after quorum, stale term, snapshot install and strong read index safety.; existing IDs TEST-20F1636311416F2EC0ED-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Lost leader after quorum, stale term, snapshot install and strong read index safety.; existing IDs TEST-20F1636311416F2EC0ED-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Durable term/vote/log, qualified append and snapshot evidence; no business transaction authority.

Controlling and related design paths: [12-replication-and-placement.md](../12-replication-and-placement.md) · [lib.contract.md](../../../crates/samueldb-replication/src/lib.contract.md).

### Normative behaviour and paired acceptance

**REQ-20F1636311416F2EC0ED-R154-01.** Replication owner MUST gate ACK on qualified persistent evidence and local apply for client success.

**TEST-20F1636311416F2EC0ED-R154-01 (NotRun; verifies REQ-20F1636311416F2EC0ED-R154-01).** NotRun — Quorum durable through 91 but local apply 90; no successful client receipt.

**REQ-20F1636311416F2EC0ED-R154-02.** Replication owner MUST preserve vote/log invariants under restart and qualified snapshot handoff.

**TEST-20F1636311416F2EC0ED-R154-02 (NotRun; verifies REQ-20F1636311416F2EC0ED-R154-02).** NotRun — Vote A in term 40 then restart, snapshot staged but unsealed; cannot vote B or install unsealed snapshot.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

REPL-MODEL0 proposed independently gated Pure fixed-size append-evidence, applied-cursor, replication comparison and rejoin transition model. The proposed selector repl-model0-reference is default off; exact selected replication roles: lib.rs, acknowledgement.rs, stream.rs, apply.rs, lag.rs, verification.rs, repair.rs, replica.rs. Zero direct normal/dev/build/external/proc-macro dependencies or executable targets; no new source role. Use native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo1.97.1. The cell is a fixed-size scalar transition/reference model accepting a by-value fixture record and one event (or two fixed-size comparison records), no heap, variable-length sequence, clock, I/O, callback, synchronization, credential, actual grant or owner/provider. Constant work per invocation; caller owns test iteration and bounds. Domain-local fixture statuses are not public error codes and never replace Error owner in real deployment. Actual selected normal/test unit graph and P-SAFE/runtime evidence remain NotRun. The owner-level interface/algorithm and complete fixtures are in the designated anchor. Real capability remains unsupported until separately qualified; no architectural authority or version change.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [376-r056-follower-depth-contract.md](../376-r056-follower-depth-contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-replication/Cargo.toml.contract.md) · [12-replication-and-placement.md](../12-replication-and-placement.md) · [379-r056-replicated-authority-contract.md](../379-r056-replicated-authority-contract.md) · [253-p017-replica-repair-evidence.md](../253-p017-replica-repair-evidence.md).

**REQ-20F1636311416F2EC0ED-R195-01.** REPL-MODEL0 design MUST keep this exact selected local scope separate from broader replication runtime.

**TEST-20F1636311416F2EC0ED-R195-01 (NotRun; verifies REQ-20F1636311416F2EC0ED-R195-01).** REPL-MODEL0: try to treat candidate fixture result as actual authority; prohibited. Check exact role and dependency closure, no provider or runtime activation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
