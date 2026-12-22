---
document_id: "SDB-DOC-653374C1DF396B8256A7"
title: "Implementation contract: samueldb-stream"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "stream"
contract_level: 2
design_path: "docs/implementation/crates/stream.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["protocol","core","resource","security","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-653374C1DF396B8256A7-R154-01","REQ-653374C1DF396B8256A7-R154-02","REQ-653374C1DF396B8256A7-R195-01"]
test_ids: ["TEST-653374C1DF396B8256A7-EFF5EF978D","TEST-653374C1DF396B8256A7-R154-01","TEST-653374C1DF396B8256A7-R154-02","TEST-653374C1DF396B8256A7-R195-01"]
referenced_requirement_ids: ["F24","F34","F40"]
prior_document_sha256: "aa881645e771a18e0aec491b42c4ab6bdf747448c11002642a466d3363ee7f04"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e880e3e0a390a9a1844d109211addc4923d167e60ddf20ef4df1102741a63440"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-653374C1DF396B8256A7-EFF5EF978D"],"dependency":["TEST-653374C1DF396B8256A7-EFF5EF978D"],"failure":["TEST-653374C1DF396B8256A7-EFF5EF978D"],"verification":["TEST-653374C1DF396B8256A7-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-653374C1DF396B8256A7-R154-01","test":"TEST-653374C1DF396B8256A7-R154-01","status":"NotRun"},{"requirement":"REQ-653374C1DF396B8256A7-R154-02","test":"TEST-653374C1DF396B8256A7-R154-02","status":"NotRun"},{"requirement":"REQ-653374C1DF396B8256A7-R195-01","test":"TEST-653374C1DF396B8256A7-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# Implementation contract: samueldb-stream

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** StreamId,CreditGrant,StreamBatch,TerminalStatus.
**Behavior:** Provide bounded flow control and transport result/cleanup; not a CDC or mutation authority.
**Allowed direct internal dependencies:** [protocol](protocol.md), [core](core.md), [resource](resource.md), [security](security.md), [error](error.md).
**Feature work:** [F24](../FEATURE-REGISTER.md#f24), [F34](../FEATURE-REGISTER.md#f34), [F40](../FEATURE-REGISTER.md#f40).
**Authority contracts:** [10-wire-sdk-and-studio](../10-wire-sdk-and-studio.md), [13-sync-cdc-and-ingestion](../13-sync-cdc-and-ingestion.md).

## Acceptance and failure handling
Only credited frames; cancel release and terminal status once.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-stream/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-stream/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-stream/src/publisher.rs` | **publisher:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-stream/src/subscriber.rs` | **subscriber:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-stream/src/stream.rs` | **stream:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-stream/src/checkpoint.rs` | **checkpoint:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-stream/src/delivery.rs` | **delivery:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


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
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L7: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | L8: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | L13: literal candidate | Review context |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L10: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | L10: literal candidate | Review context |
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
| TEST-653374C1DF396B8256A7-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `protocol`, `core`, `resource`, `security`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** StreamId,CreditGrant,StreamBatch,TerminalStatus.; existing IDs TEST-653374C1DF396B8256A7-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** StreamId,CreditGrant,StreamBatch,TerminalStatus.; existing IDs TEST-653374C1DF396B8256A7-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Only credited frames; cancel release and terminal status once.; existing IDs TEST-653374C1DF396B8256A7-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Only credited frames; cancel release and terminal status once.; existing IDs TEST-653374C1DF396B8256A7-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped transport sessions and bounded credits -> ordered frames and explicit terminal/resume disposition.

Controlling and related design paths: [Cargo.toml.contract.md](../../../crates/samueldb-stream/Cargo.toml.contract.md) · [delivery.contract.md](../../../crates/samueldb-stream/src/delivery.contract.md) · [restart_resume.contract.md](../../../crates/samueldb-stream/src/restart_resume.contract.md).

### Normative behaviour and paired acceptance

**REQ-653374C1DF396B8256A7-R154-01.** Stream crate MUST enforce row and byte grants and preserve stable frame identity across authorized retry.

**TEST-653374C1DF396B8256A7-R154-01 (NotRun; verifies REQ-653374C1DF396B8256A7-R154-01).** NotRun: Grant one row with smaller-than-frame byte budget; no emission, then increase qualified grant and emit same queued ID only.

**REQ-653374C1DF396B8256A7-R154-02.** Stream crate MUST separate transport terminal/ACK from transaction commit, source or external effects.

**TEST-653374C1DF396B8256A7-R154-02 (NotRun; verifies REQ-653374C1DF396B8256A7-R154-02).** NotRun: Complete transport frame send then lose ACK; terminal status retains ambiguity and no source cursor advancement claimed by stream.

### Applicability and remaining decisions

Stream reusable transport, not CDC source projection or WAL, commit or external-effect authority.

**Open before D4:** Actual protocol builds, flow control and cancellation traces remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

STREAM1-STEP0 proposed independently gated Process-local single-outstanding-batch stream credit, delivery, acknowledgement and lifecycle reference transitions. The proposed selector stream1-step0-reference is default off; exact selected stream roles: lib.rs, stream.rs, publisher.rs, delivery.rs, subscriber.rs, checkpoint.rs, restart_resume.rs. Normal direct edges stream→Resource and stream→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 22 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The owner-level interface/algorithm and complete fixtures are in the designated anchor. Real capability remains unsupported until separately qualified; no architectural authority or version change.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [126-sdl-stream1-credit-resume-and-gaps.md](../126-sdl-stream1-credit-resume-and-gaps.md) · [Cargo.toml.contract.md](../../../crates/samueldb-stream/Cargo.toml.contract.md) · [124-sdl-stream1-profile.md](../124-sdl-stream1-profile.md) · [125-sdl-stream1-change-semantics.md](../125-sdl-stream1-change-semantics.md) · [128-sdl-stream2-restart-resume.md](../128-sdl-stream2-restart-resume.md).

**REQ-653374C1DF396B8256A7-R195-01.** STREAM1-STEP0 design MUST keep this exact selected local scope separate from broader stream runtime.

**TEST-653374C1DF396B8256A7-R195-01 (NotRun; verifies REQ-653374C1DF396B8256A7-R195-01).** STREAM1-STEP0: try to treat candidate fixture result as actual authority; prohibited. Check exact role and dependency closure, no provider or runtime activation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
