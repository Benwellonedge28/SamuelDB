---
document_id: "SDB-DOC-22EF67FF3B92EC649CFB"
title: "Implementation contract: samueldb-cdc"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "cdc"
contract_level: 2
design_path: "docs/implementation/crates/cdc.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["transaction","wal","security","stream","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-22EF67FF3B92EC649CFB-R154-01","REQ-22EF67FF3B92EC649CFB-R154-02","REQ-22EF67FF3B92EC649CFB-R195-01"]
test_ids: ["TEST-22EF67FF3B92EC649CFB-EFF5EF978D","TEST-22EF67FF3B92EC649CFB-R154-01","TEST-22EF67FF3B92EC649CFB-R154-02","TEST-22EF67FF3B92EC649CFB-R195-01"]
referenced_requirement_ids: ["F34"]
prior_document_sha256: "a2951e9474d95e12473f78c608408d7852046ee812e20821d264f82fcd3ede96"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4a8d7b05e170d7a2d77012c748db0b06bdd8233361883a881dfe2f2a57069ca5"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-22EF67FF3B92EC649CFB-EFF5EF978D"],"dependency":["TEST-22EF67FF3B92EC649CFB-EFF5EF978D"],"failure":["TEST-22EF67FF3B92EC649CFB-EFF5EF978D"],"verification":["TEST-22EF67FF3B92EC649CFB-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-22EF67FF3B92EC649CFB-R154-01","test":"TEST-22EF67FF3B92EC649CFB-R154-01","status":"NotRun"},{"requirement":"REQ-22EF67FF3B92EC649CFB-R154-02","test":"TEST-22EF67FF3B92EC649CFB-R154-02","status":"NotRun"},{"requirement":"REQ-22EF67FF3B92EC649CFB-R195-01","test":"TEST-22EF67FF3B92EC649CFB-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# Implementation contract: samueldb-cdc

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** Subscription,ScopedCursor,ChangeEnvelope,SnapshotFrontier.
**Behavior:** Consume published decisions with scoped filtering; checkpoint stable cursor and enforce retention cutoff.
**Allowed direct internal dependencies:** [transaction](transaction.md), [wal](wal.md), [security](security.md), [stream](stream.md), [core](core.md), [resource](resource.md), [error](error.md).
**Feature work:** [F34](../FEATURE-REGISTER.md#f34).
**Authority contracts:** [13-sync-cdc-and-ingestion](../13-sync-cdc-and-ingestion.md).

## Acceptance and failure handling
Duplicate replay permitted; no skipped authorized changes at snapshot/log crossover; resnapshot on gap.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-cdc/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-cdc/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-cdc/src/change_feed.rs` | **change feed:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-cdc/src/change_record.rs` | **change record:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-cdc/src/cursor.rs` | Authorized scoped cursor bytes -> validated epoch/position/resnapshot disposition. | Expired or wrong tenant never resumes; ACK cannot move ahead of delivered frontier. |
| `crates/samueldb-cdc/src/retention.rs` | **retention:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |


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
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L8: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L13: literal candidate | Review context |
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
| TEST-22EF67FF3B92EC649CFB-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `transaction`, `wal`, `security`, `stream`, `core`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** Subscription,ScopedCursor,ChangeEnvelope,SnapshotFrontier.; existing IDs TEST-22EF67FF3B92EC649CFB-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** Subscription,ScopedCursor,ChangeEnvelope,SnapshotFrontier.; existing IDs TEST-22EF67FF3B92EC649CFB-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Duplicate replay permitted; no skipped authorized changes at snapshot/log crossover; resnapshot on gap.; existing IDs TEST-22EF67FF3B92EC649CFB-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Duplicate replay permitted; no skipped authorized changes at snapshot/log crossover; resnapshot on gap.; existing IDs TEST-22EF67FF3B92EC649CFB-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized committed projection and frozen snapshot/log cut -> scoped changes, retention lease and monotone cursor.

Controlling and related design paths: [Cargo.toml.contract.md](../../../crates/samueldb-cdc/Cargo.toml.contract.md) · [change_feed.contract.md](../../../crates/samueldb-cdc/src/change_feed.contract.md) · [cursor.contract.md](../../../crates/samueldb-cdc/src/cursor.contract.md).

### Normative behaviour and paired acceptance

**REQ-22EF67FF3B92EC649CFB-R154-01.** CDC crate MUST never skip authorized change at snapshot/log crossover or disguise missing history as continuous.

**TEST-22EF67FF3B92EC649CFB-R154-01 (NotRun; verifies REQ-22EF67FF3B92EC649CFB-R154-01).** NotRun: Insert one committed visible update during snapshot and remove its suffix evidence; require explicit resnapshot.

**REQ-22EF67FF3B92EC649CFB-R154-02.** CDC crate MUST permit qualified stable replay without claiming a transport ACK proves committed source or external consumption.

**TEST-22EF67FF3B92EC649CFB-R154-02 (NotRun; verifies REQ-22EF67FF3B92EC649CFB-R154-02).** NotRun: Disconnect after frame delivery but before ACK; replay same record identity under valid cursor, no fabricated commit or external receipt.

### Applicability and remaining decisions

CDC owns committed change/cursor semantics; stream owns transport and WAL owns retention floor authority.

**Open before D4:** Snapshot/log integration and runtime trace evidence remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

C1-STRUCT0 proposed independently gated Single-slot, read-only exact C1 fixed-record structural codec (no C1 slot authority). The proposed selector c1-struct0-reference is default off; exact selected cdc roles: lib.rs, checkpoint_format.rs. Normal direct edges cdc→Resource and cdc→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 17 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The owner-level interface/algorithm and complete fixtures are in the designated anchor. Real capability remains unsupported until separately qualified; no architectural authority or version change.

CDC-FRONTIER0 proposed independently gated Pure committed row-membership projection, private/public frontier and conservative pin/slot-reference classification. The proposed selector cdc-frontier0-reference is default off; exact selected cdc roles: lib.rs, change_record.rs, change_feed.rs, cursor.rs, retention.rs, durable_checkpoint.rs. Normal direct edges cdc→Resource and cdc→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 21 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The owner-level interface/algorithm and complete fixtures are in the designated anchor. Real capability remains unsupported until separately qualified; no architectural authority or version change.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [129-c1-checkpoint-format-and-publication.md](../129-c1-checkpoint-format-and-publication.md) · [Cargo.toml.contract.md](../../../crates/samueldb-cdc/Cargo.toml.contract.md) · [20-format-and-wire-registries.md](../20-format-and-wire-registries.md) · [128-sdl-stream2-restart-resume.md](../128-sdl-stream2-restart-resume.md) · [89-d1c-safe-provider-and-fencing.md](../89-d1c-safe-provider-and-fencing.md) · [125-sdl-stream1-change-semantics.md](../125-sdl-stream1-change-semantics.md) · [130-stream2-retention-and-recovery.md](../130-stream2-retention-and-recovery.md) · [391-r058-subscription-depth-contract.md](../391-r058-subscription-depth-contract.md).

**REQ-22EF67FF3B92EC649CFB-R195-01.** C1-STRUCT0 design MUST keep this exact selected local scope separate from broader cdc runtime. Additionally: CDC-FRONTIER0 design MUST keep this exact selected local scope separate from broader cdc runtime.

**TEST-22EF67FF3B92EC649CFB-R195-01 (NotRun; verifies REQ-22EF67FF3B92EC649CFB-R195-01).** C1-STRUCT0: try to treat candidate fixture result as actual authority; prohibited. Check exact role and dependency closure, no provider or runtime activation. Additionally: CDC-FRONTIER0: try to treat candidate fixture result as actual authority; prohibited. Check exact role and dependency closure, no provider or runtime activation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
