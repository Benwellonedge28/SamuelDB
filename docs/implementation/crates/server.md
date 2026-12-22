---
document_id: "SDB-DOC-AB2517DCB83CFCC1D4CA"
title: "Implementation contract: samueldb-server"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "server"
contract_level: 2
design_path: "docs/implementation/crates/server.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","config","protocol","query","transaction","recovery","security","platform","observability","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-AB2517DCB83CFCC1D4CA-R154-01","REQ-AB2517DCB83CFCC1D4CA-R154-02","REQ-AB2517DCB83CFCC1D4CA-R195-01","REQ-AB2517DCB83CFCC1D4CA-R196-01"]
test_ids: ["TEST-AB2517DCB83CFCC1D4CA-D6BBFF85DF","TEST-AB2517DCB83CFCC1D4CA-R154-01","TEST-AB2517DCB83CFCC1D4CA-R154-02","TEST-AB2517DCB83CFCC1D4CA-R195-01","TEST-AB2517DCB83CFCC1D4CA-R196-01"]
referenced_requirement_ids: ["F21","F24","F25","F26","F55"]
prior_document_sha256: "2d62c917c3788528788cc90d5370bd370a6b696869e3ce902b6e723a93a25296"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1fef4dce99ad79e4af97cbe0109bc7f21ca2298d1c2669942dc4617a32449b5d"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-AB2517DCB83CFCC1D4CA-D6BBFF85DF"],"dependency":["TEST-AB2517DCB83CFCC1D4CA-D6BBFF85DF"],"failure":["TEST-AB2517DCB83CFCC1D4CA-D6BBFF85DF"],"verification":["TEST-AB2517DCB83CFCC1D4CA-D6BBFF85DF"]}}
paired_requirement_tests: [{"requirement":"REQ-AB2517DCB83CFCC1D4CA-R154-01","test":"TEST-AB2517DCB83CFCC1D4CA-R154-01","status":"NotRun"},{"requirement":"REQ-AB2517DCB83CFCC1D4CA-R154-02","test":"TEST-AB2517DCB83CFCC1D4CA-R154-02","status":"NotRun"},{"requirement":"REQ-AB2517DCB83CFCC1D4CA-R195-01","test":"TEST-AB2517DCB83CFCC1D4CA-R195-01","status":"NotRun"},{"requirement":"REQ-AB2517DCB83CFCC1D4CA-R196-01","test":"TEST-AB2517DCB83CFCC1D4CA-R196-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of isolated actual local service composition design and app package/feature/direct-edge choices; actual W1 standalone network/provider/credential deployment remains unqualified, all source/build/host acceptance NotRun."}
---

# Implementation contract: samueldb-server

**Revision 016 optional adoption:** [composition](composition.md) may be a direct dependency only for shared profile wiring when its gate qualifies. Server still owns listener/session handling and never uses composition to make transaction decisions.

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** ServiceState,Session,RequestRouter,Health,DrainCommand.
**Behavior:** Own composition, listener, lifecycle and authentication adapter. Consume authorized typed outcomes.
**Allowed direct internal dependencies:** [core](core.md), [config](config.md), [protocol](protocol.md), [query](query.md), [transaction](transaction.md), [recovery](recovery.md), [security](security.md), [platform](platform.md), [observability](observability.md), [error](error.md).
**Feature work:** [F21](../FEATURE-REGISTER.md#f21), [F24](../FEATURE-REGISTER.md#f24), [F25](../FEATURE-REGISTER.md#f25), [F26](../FEATURE-REGISTER.md#f26), [F55](../FEATURE-REGISTER.md#f55).
**Authority contracts:** [10-wire-sdk-and-studio](../10-wire-sdk-and-studio.md), [17-hardware-and-deployment-automation](../17-hardware-and-deployment-automation.md).

## Acceptance and failure handling
Ready after recovery only. Request cancel or dead connection must not flip known commit.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-server/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-server/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-server/src/server.rs` | **server:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-server/src/listener.rs` | **listener:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-server/src/connection.rs` | **connection:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-server/src/session.rs` | **session:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-server/src/session_manager.rs` | **session manager:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-server/src/admission.rs` | **admission:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-server/src/request.rs` | **request:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-server/src/shutdown.rs` | **shutdown:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L15: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L15: literal candidate | Review context |
| Architecture | L9: literal candidate | Review context |
| File structure | L18: Planned source and manifests | Review section |
| Dependencies | L10: literal candidate | Review context |
| Data model | L9: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L9: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L15: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L14: Acceptance and failure handling | Review section |
| Reliability | L14: Acceptance and failure handling | Review section |
| Recovery | L10: literal candidate | Review context |
| Persistence | L15: literal candidate | Review context |
| Serialization | L12: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L16: literal candidate | Review context |
| Configuration | L10: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | L9: literal candidate | Review context |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L14: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L14: Acceptance and failure handling | Review section |
| Traceability | L18: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L14: Acceptance and failure handling | Review section |
| Open issues | L16: literal candidate | Review context |
| References | L18: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-AB2517DCB83CFCC1D4CA-D6BBFF85DF | 14 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `config`, `protocol`, `query`, `transaction`, `recovery`, `security`, `platform`, `observability`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L8–14, Inputs, outputs and ownership; L9: **Export surfaces:** ServiceState,Session,RequestRouter,Health,DrainCommand.; existing IDs TEST-AB2517DCB83CFCC1D4CA-D6BBFF85DF | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L8–14, Inputs, outputs and ownership; L9: **Export surfaces:** ServiceState,Session,RequestRouter,Health,DrainCommand.; existing IDs TEST-AB2517DCB83CFCC1D4CA-D6BBFF85DF | Review applicability and completeness |
| Failure/recovery | L15–18, Acceptance and failure handling; L16: Ready after recovery only. Request cancel or dead connection must not flip known commit.; existing IDs TEST-AB2517DCB83CFCC1D4CA-D6BBFF85DF | Review applicability and completeness |
| Acceptance evidence | L15–18, Acceptance and failure handling; L16: Ready after recovery only. Request cancel or dead connection must not flip known commit.; existing IDs TEST-AB2517DCB83CFCC1D4CA-D6BBFF85DF | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Server service composition, readiness, authenticated listener and typed routing; owner transaction decision separate.

Controlling and related design paths: [10-wire-sdk-and-studio.md](../10-wire-sdk-and-studio.md) · [185-w1-authenticated-session-binding.md](../185-w1-authenticated-session-binding.md) · [196-sdk-opaque-operation-and-reconnect.md](../196-sdk-opaque-operation-and-reconnect.md).

### Normative behaviour and paired acceptance

**REQ-AB2517DCB83CFCC1D4CA-R154-01.** MUST require recovery readiness and current authority before mutation admission without treating process health as readiness

**TEST-AB2517DCB83CFCC1D4CA-R154-01 (NotRun; verifies REQ-AB2517DCB83CFCC1D4CA-R154-01).** NotRun: make service responsive while protected recovery frontier remains unknown; assert health is live but write route denied

**REQ-AB2517DCB83CFCC1D4CA-R154-02.** MUST route cancellation or dead connection to lifecycle cleanup without overriding authoritative transaction outcome

**TEST-AB2517DCB83CFCC1D4CA-R154-02 (NotRun; verifies REQ-AB2517DCB83CFCC1D4CA-R154-02).** NotRun: record committed owner receipt, cancel request before response and verify later resolver returns same receipt

### Applicability and remaining decisions

Only the existing server owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

SERVER-LIFE0 proposed independently gated Pure two-required-endpoint startup, session-generation, one-exchange and drain lifecycle reference. The proposed selector server-life0-reference is default off; exact selected server roles: lib.rs, server.rs, listener.rs, connection.rs, session.rs, session_manager.rs, admission.rs, request.rs, shutdown.rs. Zero direct normal/dev/build/external/proc-macro dependencies or executable targets; no new source role. Use native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo1.97.1. The cell is a fixed-size scalar transition/reference model accepting a by-value fixture record and one event (or two fixed-size comparison records), no heap, variable-length sequence, clock, I/O, callback, synchronization, credential, actual grant or owner/provider. Constant work per invocation; caller owns test iteration and bounds. Domain-local fixture statuses are not public error codes and never replace Error owner in real deployment. Actual selected normal/test unit graph and P-SAFE/runtime evidence remain NotRun. The owner-level interface/algorithm and complete fixtures are in the designated anchor. Real capability remains unsupported until separately qualified; no architectural authority or version change.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [363-r054-connection-lifecycle-contract.md](../363-r054-connection-lifecycle-contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-server/Cargo.toml.contract.md) · [184-w1-capability-negotiation.md](../184-w1-capability-negotiation.md) · [185-w1-authenticated-session-binding.md](../185-w1-authenticated-session-binding.md).

**REQ-AB2517DCB83CFCC1D4CA-R195-01.** SERVER-LIFE0 design MUST keep this exact selected local scope separate from broader server runtime.

**TEST-AB2517DCB83CFCC1D4CA-R195-01 (NotRun; verifies REQ-AB2517DCB83CFCC1D4CA-R195-01).** SERVER-LIFE0: try to treat candidate fixture result as actual authority; prohibited. Check exact role and dependency closure, no provider or runtime activation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

SERVER-LOCAL1 is a separate proposed default-off actual local service composition on existing apps/samueldb-server/src/main.rs binary target samueldb-server, package proposed samueldb-server-app (distinct from owner library samueldb-server). Explicit compile selector server-local1-reference only; no automatic feature union with server-life0-reference, W1-HELLO-CODEC0, W1-INERT0, W1-HSSTEP0, TLS, G2/ID1, Q0 or protected runtime. App direct normal edges exactly server (server-local1-reference), core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security (each g1-v defaults off), identical approved host-owner factory basis as existing embedded example plus explicit Server edge. Core/registry/resource/error serve vetted admission/scope/budget, transaction/storage-memory provide actual injected owner adapter/provider, types/numeric/model/schema provide actual exact declaration/key/value/read carriers, security provides approved synthetic local principal/policy. App has no direct encoding, platform, WAL, protocol, query or other storage edge. Server library selects exactly lib.rs, server.rs, admission.rs, request.rs, shutdown.rs, only Core/g1-v and Error/g1-v direct normal edges within existing owner ceiling. Core supplies existing Resource RequestGrant identity via Core re-export; no new Resource edge or duplicate authority. Included Server branch statically receives already admitted core generic DatabaseHandle, delegates read End and close, does not import concrete types, transaction, security, storage or listener. All inherited sixteen G1-V native owner packages use exactly Rev156 graph + Rev157 selected source roles (135 normal library roles, excluding 9 verification-only testkit); no direct dev/external/build/proc-macro dependencies; normal/test private same-source tests only. Native x86_64-unknown-linux-gnu, Rust/Cargo1.97.1 proposed, edition2021/resolver2; exact source closure 135+5+1=141 roles. No embedded example, no executable transport, no paths, no actual build. Existing host and prior selector preserved, no active manifest/lock/runtime.
Server owns actual local service-specific synchronous admission/ready/drain gate over moved qualified opaque Core database handle; no endpoint fake, no resource or transaction reimplementation. First local selected service narrower than real standalone W1 service; previous server-life0-reference remains fixture-only separated.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [368-r054-first-server-handoff.md](../368-r054-first-server-handoff.md) · [main.contract.md](../../../apps/samueldb-server/src/main.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-server/Cargo.toml.contract.md) · [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [lib.contract.md](../../../crates/samueldb-core/src/lib.contract.md).

**REQ-AB2517DCB83CFCC1D4CA-R196-01.** Server owner MUST keep genuine local service composition separate from prior pure fixture, network listener and deployment paths.

**TEST-AB2517DCB83CFCC1D4CA-R196-01 (NotRun; verifies REQ-AB2517DCB83CFCC1D4CA-R196-01).** SL1-01 actual owner handle required before ReadyLocal; no boolean fixture substitute or socket startup.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of isolated actual local service composition design and app package/feature/direct-edge choices; actual W1 standalone network/provider/credential deployment remains unqualified, all source/build/host acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
