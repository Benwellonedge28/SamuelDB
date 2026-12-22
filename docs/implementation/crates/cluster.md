---
document_id: "SDB-DOC-D99CE9943DDEB3AA468B"
title: "Implementation contract: samueldb-cluster"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "cluster"
contract_level: 2
design_path: "docs/implementation/crates/cluster.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","platform","protocol","security","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-D99CE9943DDEB3AA468B-R154-01","REQ-D99CE9943DDEB3AA468B-R154-02","REQ-D99CE9943DDEB3AA468B-R195-01"]
test_ids: ["TEST-D99CE9943DDEB3AA468B-EFF5EF978D","TEST-D99CE9943DDEB3AA468B-R154-01","TEST-D99CE9943DDEB3AA468B-R154-02","TEST-D99CE9943DDEB3AA468B-R195-01"]
referenced_requirement_ids: ["F29","F30","F32"]
prior_document_sha256: "72da51f1d35648b96a6dabb40609e8a3577395bc58dcb47adb0f2ac4ba49dda8"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e014f963eafdd868f56d6119e4752b18c1f42ee4b2309d8ff1cb5116ea3f038d"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-D99CE9943DDEB3AA468B-EFF5EF978D"],"dependency":["TEST-D99CE9943DDEB3AA468B-EFF5EF978D"],"failure":["TEST-D99CE9943DDEB3AA468B-EFF5EF978D"],"verification":["TEST-D99CE9943DDEB3AA468B-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-D99CE9943DDEB3AA468B-R154-01","test":"TEST-D99CE9943DDEB3AA468B-R154-01","status":"NotRun"},{"requirement":"REQ-D99CE9943DDEB3AA468B-R154-02","test":"TEST-D99CE9943DDEB3AA468B-R154-02","status":"NotRun"},{"requirement":"REQ-D99CE9943DDEB3AA468B-R195-01","test":"TEST-D99CE9943DDEB3AA468B-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# Implementation contract: samueldb-cluster

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** GroupId,NodeDescriptor,MembershipConfig,PeerIdentity.
**Behavior:** Own trusted membership descriptors and topology, not durable follower state; stage authorized membership changes.
**Allowed direct internal dependencies:** [core](core.md), [platform](platform.md), [protocol](protocol.md), [security](security.md), [resource](resource.md), [error](error.md).
**Feature work:** [F29](../FEATURE-REGISTER.md#f29), [F30](../FEATURE-REGISTER.md#f30), [F32](../FEATURE-REGISTER.md#f32).
**Authority contracts:** [12-replication-and-placement](../12-replication-and-placement.md).

## Acceptance and failure handling
Reject unrelated peers/stale scope; verify joint config rule and metadata version folds.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-cluster/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-cluster/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-cluster/src/node.rs` | **node:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-cluster/src/membership.rs` | **membership:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-cluster/src/topology.rs` | **topology:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-cluster/src/discovery.rs` | **discovery:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-cluster/src/health.rs` | **health:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-cluster/src/placement.rs` | **placement:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-cluster/src/rebalancing.rs` | **rebalancing:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | L13: literal candidate | Review context |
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
| Behaviour | L13: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Extensibility | L14: literal candidate | Review context |
| Configuration | L13: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| TEST-D99CE9943DDEB3AA468B-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `platform`, `protocol`, `security`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** GroupId,NodeDescriptor,MembershipConfig,PeerIdentity.; existing IDs TEST-D99CE9943DDEB3AA468B-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** GroupId,NodeDescriptor,MembershipConfig,PeerIdentity.; existing IDs TEST-D99CE9943DDEB3AA468B-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Reject unrelated peers/stale scope; verify joint config rule and metadata version folds.; existing IDs TEST-D99CE9943DDEB3AA468B-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Reject unrelated peers/stale scope; verify joint config rule and metadata version folds.; existing IDs TEST-D99CE9943DDEB3AA468B-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Trusted peer membership and topology authority, distinct from follower durability.

Controlling and related design paths: [12-replication-and-placement.md](../12-replication-and-placement.md) · [lib.contract.md](../../../crates/samueldb-cluster/src/lib.contract.md).

### Normative behaviour and paired acceptance

**REQ-D99CE9943DDEB3AA468B-R154-01.** Cluster owner MUST certify scope, role and joint membership transition before new voting eligibility.

**TEST-D99CE9943DDEB3AA468B-R154-01 (NotRun; verifies REQ-D99CE9943DDEB3AA468B-R154-01).** NotRun — Simulate approved candidate U with registry role observer and old-side vote only; cannot become voter.

**REQ-D99CE9943DDEB3AA468B-R154-02.** Cluster owner MUST keep topology proposal stage distinct from committed writer authority.

**TEST-D99CE9943DDEB3AA468B-R154-02 (NotRun; verifies REQ-D99CE9943DDEB3AA468B-R154-02).** NotRun — Propose eligible node move then withhold committed change; no new node writer identity.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

JOINT-COUNT0 proposed independently gated Joint membership vote-set classification and exact topology/identity comparison fixtures. The proposed selector joint-count0-reference is default off; exact selected cluster roles: lib.rs, membership.rs, node.rs, topology.rs. Normal direct edges cluster→Resource and cluster→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 19 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The owner-level interface/algorithm and complete fixtures are in the designated anchor. Real capability remains unsupported until separately qualified; no architectural authority or version change.

PLACE-FIX0 proposed independently gated Deterministic eligible-node placement proposal and discovery/health/replacement observations. The proposed selector place-fix0-reference is default off; exact selected cluster roles: lib.rs, discovery.rs, health.rs, placement.rs, rebalancing.rs. Normal direct edges cluster→Resource and cluster→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 20 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The owner-level interface/algorithm and complete fixtures are in the designated anchor. Real capability remains unsupported until separately qualified; no architectural authority or version change.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [216-p023-prepared-membership-takeover.md](../216-p023-prepared-membership-takeover.md) · [Cargo.toml.contract.md](../../../crates/samueldb-cluster/Cargo.toml.contract.md) · [12-replication-and-placement.md](../12-replication-and-placement.md) · [376-r056-follower-depth-contract.md](../376-r056-follower-depth-contract.md) · [276-p029-geo-placement-enforcement.md](../276-p029-geo-placement-enforcement.md) · [334-r049-replication-recovery-evidence.md](../334-r049-replication-recovery-evidence.md).

**REQ-D99CE9943DDEB3AA468B-R195-01.** JOINT-COUNT0 design MUST keep this exact selected local scope separate from broader cluster runtime. Additionally: PLACE-FIX0 design MUST keep this exact selected local scope separate from broader cluster runtime.

**TEST-D99CE9943DDEB3AA468B-R195-01 (NotRun; verifies REQ-D99CE9943DDEB3AA468B-R195-01).** JOINT-COUNT0: try to treat candidate fixture result as actual authority; prohibited. Check exact role and dependency closure, no provider or runtime activation. Additionally: PLACE-FIX0: try to treat candidate fixture result as actual authority; prohibited. Check exact role and dependency closure, no provider or runtime activation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
