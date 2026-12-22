---
document_id: "SDB-DOC-CE057E4C430588EF8B98"
title: "Implementation contract: samueldb-sync"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 197
status: "draft"
implementation_status: "not-assessed"
component: "sync"
contract_level: 2
design_path: "docs/implementation/crates/sync.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["transaction","catalog","security","cdc","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-CE057E4C430588EF8B98-R154-01","REQ-CE057E4C430588EF8B98-R154-02","REQ-CE057E4C430588EF8B98-R195-01","REQ-CE057E4C430588EF8B98-R197-01"]
test_ids: ["TEST-CE057E4C430588EF8B98-EFF5EF978D","TEST-CE057E4C430588EF8B98-R154-01","TEST-CE057E4C430588EF8B98-R154-02","TEST-CE057E4C430588EF8B98-R195-01","TEST-CE057E4C430588EF8B98-R197-01"]
referenced_requirement_ids: ["F35"]
prior_document_sha256: "12281aa924f608590628b94015072b32b32b623b4a717c0e77dafe934e8ff2fc"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "381543dc060dfea100111ad0c2812a2ea7a66d78eb9dac3c4940d54d4fca6b0f"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-CE057E4C430588EF8B98-EFF5EF978D"],"dependency":["TEST-CE057E4C430588EF8B98-EFF5EF978D"],"failure":["TEST-CE057E4C430588EF8B98-EFF5EF978D"],"verification":["TEST-CE057E4C430588EF8B98-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-CE057E4C430588EF8B98-R154-01","test":"TEST-CE057E4C430588EF8B98-R154-01","status":"NotRun"},{"requirement":"REQ-CE057E4C430588EF8B98-R154-02","test":"TEST-CE057E4C430588EF8B98-R154-02","status":"NotRun"},{"requirement":"REQ-CE057E4C430588EF8B98-R195-01","test":"TEST-CE057E4C430588EF8B98-R195-01","status":"NotRun"},{"requirement":"REQ-CE057E4C430588EF8B98-R197-01","test":"TEST-CE057E4C430588EF8B98-R197-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of the independent OFF1-EXPIRY0 scalar reference and exact existing fault test target. Actual signed grant verification, persistent anti-rollback/spend and reconnect authority remain held, no real offline admission."}
---

# Implementation contract: samueldb-sync

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** DeviceIncarnation,OfflineOperation,Conflict,Disposition.
**Behavior:** Stage provisional and verified authorized replay, explicitly record resolution; never auto-merge unique or ledger events.
**Allowed direct internal dependencies:** [transaction](transaction.md), [catalog](catalog.md), [security](security.md), [cdc](cdc.md), [core](core.md), [resource](resource.md), [error](error.md).
**Feature work:** [F35](../FEATURE-REGISTER.md#f35).
**Authority contracts:** [13-sync-cdc-and-ingestion](../13-sync-cdc-and-ingestion.md).

## Acceptance and failure handling
Resend returns original status; revoked scope fails; commutative approved set converges only with compatible schema.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-sync/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-sync/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-sync/src/synchronizer.rs` | **synchronizer:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-sync/src/change.rs` | **change:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-sync/src/checkpoint.rs` | **checkpoint:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-sync/src/conflict.rs` | Current authority and validated staged operation -> admissible merge, explicit conflict or rejection. | Concurrent monetary edits never silently pick winner. |
| `crates/samueldb-sync/src/reconciliation.rs` | **reconciliation:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-sync/src/offline.rs` | **offline:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-sync/src/schema_sync.rs` | **schema sync:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | L13: literal candidate | Review context |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | L6: literal candidate | Review context |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-CE057E4C430588EF8B98-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `transaction`, `catalog`, `security`, `cdc`, `core`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** DeviceIncarnation,OfflineOperation,Conflict,Disposition.; existing IDs TEST-CE057E4C430588EF8B98-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** DeviceIncarnation,OfflineOperation,Conflict,Disposition.; existing IDs TEST-CE057E4C430588EF8B98-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Resend returns original status; revoked scope fails; commutative approved set converges only with compatible schema.; existing IDs TEST-CE057E4C430588EF8B98-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Resend returns original status; revoked scope fails; commutative approved set converges only with compatible schema.; existing IDs TEST-CE057E4C430588EF8B98-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Provisional origin queue, scoped reconnection and destination evidence; no implicit financial merge.

Controlling and related design paths: [13-sync-cdc-and-ingestion.md](../13-sync-cdc-and-ingestion.md) · [lib.contract.md](../../../crates/samueldb-sync/src/lib.contract.md).

### Normative behaviour and paired acceptance

**REQ-CE057E4C430588EF8B98-R154-01.** Sync owner MUST distinguish staged local operation, transport receipt and authoritative terminal disposition.

**TEST-CE057E4C430588EF8B98-R154-01 (NotRun; verifies REQ-CE057E4C430588EF8B98-R154-01).** NotRun — Upload provisional sale O and lose destination connection before durable decision; local receipt remains pending.

**REQ-CE057E4C430588EF8B98-R154-02.** Sync owner MUST revalidate authority and dedupe exact identity before operation publication.

**TEST-CE057E4C430588EF8B98-R154-02 (NotRun; verifies REQ-CE057E4C430588EF8B98-R154-02).** NotRun — Revoke grant after staging, then send original op twice; no new destination effect, no inferred outcome.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

OFF1-SETTLE0 proposed independently gated Pure OFF1 ordered-group settlement and nonfinancial grow-only set merge reference. The proposed selector off1-settle0-reference is default off; exact selected sync roles: lib.rs, change.rs, checkpoint.rs, conflict.rs, offline.rs, reconciliation.rs, schema_sync.rs, synchronizer.rs. Normal direct edges sync→Resource and sync→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 23 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The owner-level interface/algorithm and complete fixtures are in the designated anchor. Real capability remains unsupported until separately qualified; no architectural authority or version change.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [390-r058-offline-settlement-contract.md](../390-r058-offline-settlement-contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-sync/Cargo.toml.contract.md) · [200-offline-provisional-batches.md](../200-offline-provisional-batches.md) · [201-offline-bounded-reconnect.md](../201-offline-bounded-reconnect.md) · [408-r066-offline-schema-cutover.md](../408-r066-offline-schema-cutover.md).

**REQ-CE057E4C430588EF8B98-R195-01.** OFF1-SETTLE0 design MUST keep this exact selected local scope separate from broader sync runtime.

**TEST-CE057E4C430588EF8B98-R195-01 (NotRun; verifies REQ-CE057E4C430588EF8B98-R195-01).** OFF1-SETTLE0: try to treat candidate fixture result as actual authority; prohibited. Check exact role and dependency closure, no provider or runtime activation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 197 — Candidate design closure

Separate off1-expiry0-reference default-off selector on existing samueldb-sync library; selects only lib.rs and offline.rs, zero direct normal/dev/build/external/proc-macro dependencies. Fixed-size scalar fixture model, no host provider, crypto, durable store or unbounded list. Exact integration test target offline_grant_expiry at ../../tests/fault/offline_grant_expiry.rs relative to crates/samueldb-sync, required off1-expiry0-reference; no other test targets or auto-discovery, actual selected role count three. x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.
OFF1-EXPIRY0 selects actual pure scalar reference, not a real grant, clock, signed verifier or durable spend; OFF1-SETTLE0 and live OFF1 remain separate.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [209-p081-offline-expiry-and-admission.md](../209-p081-offline-expiry-and-admission.md) · [Cargo.toml.contract.md](../../../crates/samueldb-sync/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-sync/src/lib.contract.md) · [offline.contract.md](../../../crates/samueldb-sync/src/offline.contract.md).

**REQ-CE057E4C430588EF8B98-R197-01.** Offline reference scope MUST stay isolated and cannot activate earlier OFF1 or provider features.

**TEST-CE057E4C430588EF8B98-R197-01 (NotRun; verifies REQ-CE057E4C430588EF8B98-R197-01).** OE0-05 exact positive local fixture candidate cannot create destination authorization. NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of the independent OFF1-EXPIRY0 scalar reference and exact existing fault test target. Actual signed grant verification, persistent anti-rollback/spend and reconnect authority remain held, no real offline admission..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
