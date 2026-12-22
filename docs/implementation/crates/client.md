---
document_id: "SDB-DOC-A8D8FFB0BFFFEE05BF3C"
title: "Implementation contract: samueldb-client"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "client"
contract_level: 2
design_path: "docs/implementation/crates/client.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["protocol","core","types","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-A8D8FFB0BFFFEE05BF3C-R154-01","REQ-A8D8FFB0BFFFEE05BF3C-R154-02","REQ-A8D8FFB0BFFFEE05BF3C-R195-01"]
test_ids: ["TEST-A8D8FFB0BFFFEE05BF3C-EFF5EF978D","TEST-A8D8FFB0BFFFEE05BF3C-R154-01","TEST-A8D8FFB0BFFFEE05BF3C-R154-02","TEST-A8D8FFB0BFFFEE05BF3C-R195-01"]
referenced_requirement_ids: ["F24","F25","F54"]
prior_document_sha256: "3dc446a9c9cf96e2f1526a55aaecf7e8986bafa00f290865ccf51d971eab8e91"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ea679ede28792037cce9f932ed6250136569a362548c62ddcf0d1613607aa574"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-A8D8FFB0BFFFEE05BF3C-EFF5EF978D"],"dependency":["TEST-A8D8FFB0BFFFEE05BF3C-EFF5EF978D"],"failure":["TEST-A8D8FFB0BFFFEE05BF3C-EFF5EF978D"],"verification":["TEST-A8D8FFB0BFFFEE05BF3C-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-A8D8FFB0BFFFEE05BF3C-R154-01","test":"TEST-A8D8FFB0BFFFEE05BF3C-R154-01","status":"NotRun"},{"requirement":"REQ-A8D8FFB0BFFFEE05BF3C-R154-02","test":"TEST-A8D8FFB0BFFFEE05BF3C-R154-02","status":"NotRun"},{"requirement":"REQ-A8D8FFB0BFFFEE05BF3C-R195-01","test":"TEST-A8D8FFB0BFFFEE05BF3C-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# Implementation contract: samueldb-client

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** ClientSession,RetryPolicy,ScopedCursor,StreamReader.
**Behavior:** Negotiate feature/profile and implement bounded retry only by server evidence; preserve exact types.
**Allowed direct internal dependencies:** [protocol](protocol.md), [core](core.md), [types](types.md), [resource](resource.md), [error](error.md).
**Feature work:** [F24](../FEATURE-REGISTER.md#f24), [F25](../FEATURE-REGISTER.md#f25), [F54](../FEATURE-REGISTER.md#f54).
**Authority contracts:** [10-wire-sdk-and-studio](../10-wire-sdk-and-studio.md).

## Acceptance and failure handling
Large values and unknown commit receipt retries, no auto re-execution under a new operation key.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-client/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-client/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-client/src/client.rs` | **client:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-client/src/connection.rs` | **connection:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-client/src/pool.rs` | **pool:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-client/src/transaction.rs` | **transaction:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-client/src/error.rs` | **error:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | L7: literal candidate | Review context |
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
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | L7: literal candidate | Review context |
| Persistence | L13: literal candidate | Review context |
| Serialization | L10: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Extensibility | L14: literal candidate | Review context |
| Configuration | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Interoperability | L10: literal candidate | Review context |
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
| TEST-A8D8FFB0BFFFEE05BF3C-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `protocol`, `core`, `types`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** ClientSession,RetryPolicy,ScopedCursor,StreamReader.; existing IDs TEST-A8D8FFB0BFFFEE05BF3C-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** ClientSession,RetryPolicy,ScopedCursor,StreamReader.; existing IDs TEST-A8D8FFB0BFFFEE05BF3C-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Large values and unknown commit receipt retries, no auto re-execution under a new operation key.; existing IDs TEST-A8D8FFB0BFFFEE05BF3C-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Large values and unknown commit receipt retries, no auto re-execution under a new operation key.; existing IDs TEST-A8D8FFB0BFFFEE05BF3C-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed SDK session and stream interface with server evidence governed retry.

Controlling and related design paths: [10-wire-sdk-and-studio.md](../10-wire-sdk-and-studio.md) · [196-sdk-opaque-operation-and-reconnect.md](../196-sdk-opaque-operation-and-reconnect.md).

### Normative behaviour and paired acceptance

**REQ-A8D8FFB0BFFFEE05BF3C-R154-01.** MUST preserve exact values across client representation and decline profiles lacking required typed semantics

**TEST-A8D8FFB0BFFFEE05BF3C-R154-01 (NotRun; verifies REQ-A8D8FFB0BFFFEE05BF3C-R154-01).** NotRun: round-trip exact integer beyond binary64 precision through SDK mock protocol and assert exact integer retained

**REQ-A8D8FFB0BFFFEE05BF3C-R154-02.** MUST ensure unknown mutation outcome resolves using original key and compatible scope rather than new operation identity

**TEST-A8D8FFB0BFFFEE05BF3C-R154-02 (NotRun; verifies REQ-A8D8FFB0BFFFEE05BF3C-R154-02).** NotRun: lose receipt following durable effect, reconnect and resolve only original key; assert one logical effect

### Applicability and remaining decisions

Only the existing client owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

CLIENT-EXCHANGE0 proposed independently gated Pure one-connection, one-exchange correlation, retry and exact foreign-page continuity model. The proposed selector client-exchange0-reference is default off; exact selected client roles: lib.rs, client.rs, connection.rs, error.rs, pool.rs, transaction.rs, foreign_source.rs. Normal direct edges client→Resource and client→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 22 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The owner-level interface/algorithm and complete fixtures are in the designated anchor. Real capability remains unsupported until separately qualified; no architectural authority or version change.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [353-r052-durable-client-compatibility.md](../353-r052-durable-client-compatibility.md) · [Cargo.toml.contract.md](../../../crates/samueldb-client/Cargo.toml.contract.md) · [310-client-stream-and-telemetry-reconciliation.md](../310-client-stream-and-telemetry-reconciliation.md) · [378-r056-replica-read-contract.md](../378-r056-replica-read-contract.md) · [411-r069-sdk-recovery-journal.md](../411-r069-sdk-recovery-journal.md).

**REQ-A8D8FFB0BFFFEE05BF3C-R195-01.** CLIENT-EXCHANGE0 design MUST keep this exact selected local scope separate from broader client runtime.

**TEST-A8D8FFB0BFFFEE05BF3C-R195-01 (NotRun; verifies REQ-A8D8FFB0BFFFEE05BF3C-R195-01).** CLIENT-EXCHANGE0: try to treat candidate fixture result as actual authority; prohibited. Check exact role and dependency closure, no provider or runtime activation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
