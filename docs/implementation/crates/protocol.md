---
document_id: "SDB-DOC-D199C4E2BA47AB1B18F9"
title: "Implementation contract: samueldb-protocol"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "protocol"
contract_level: 2
design_path: "docs/implementation/crates/protocol.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["encoding","core","types","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-D199C4E2BA47AB1B18F9-R154-01","REQ-D199C4E2BA47AB1B18F9-R154-02","REQ-D199C4E2BA47AB1B18F9-R194-01","REQ-D199C4E2BA47AB1B18F9-R195-01","REQ-D199C4E2BA47AB1B18F9-R196-01"]
test_ids: ["TEST-D199C4E2BA47AB1B18F9-EFF5EF978D","TEST-D199C4E2BA47AB1B18F9-R154-01","TEST-D199C4E2BA47AB1B18F9-R154-02","TEST-D199C4E2BA47AB1B18F9-R194-01","TEST-D199C4E2BA47AB1B18F9-R195-01","TEST-D199C4E2BA47AB1B18F9-R196-01"]
referenced_requirement_ids: ["F24","F25","F54","F56","F60"]
prior_document_sha256: "7577a234584d0a6b0007d58f6e4568670961c82c3662111c235a5bd2ead9ed13"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2dc57414117c65fd0f7926fb82c88e600bb5a7d6227f5743e99291f7abe78eca"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-D199C4E2BA47AB1B18F9-EFF5EF978D"],"dependency":["TEST-D199C4E2BA47AB1B18F9-EFF5EF978D"],"failure":["TEST-D199C4E2BA47AB1B18F9-EFF5EF978D"],"verification":["TEST-D199C4E2BA47AB1B18F9-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-D199C4E2BA47AB1B18F9-R154-01","test":"TEST-D199C4E2BA47AB1B18F9-R154-01","status":"NotRun"},{"requirement":"REQ-D199C4E2BA47AB1B18F9-R154-02","test":"TEST-D199C4E2BA47AB1B18F9-R154-02","status":"NotRun"},{"requirement":"REQ-D199C4E2BA47AB1B18F9-R194-01","test":"TEST-D199C4E2BA47AB1B18F9-R194-01","status":"NotRun"},{"requirement":"REQ-D199C4E2BA47AB1B18F9-R195-01","test":"TEST-D199C4E2BA47AB1B18F9-R195-01","status":"NotRun"},{"requirement":"REQ-D199C4E2BA47AB1B18F9-R196-01","test":"TEST-D199C4E2BA47AB1B18F9-R196-01","status":"NotRun"}]
r194_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit","remaining_gate":"Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun"}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified."}
---

# Implementation contract: samueldb-protocol

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** WireHeader,Handshake,Request,ServerFrame,EncodedStatus.
**Behavior:** Encode W1 validated frames and scoped negotiation; no deciding transaction durability in transport.
**Allowed direct internal dependencies:** [encoding](encoding.md), [core](core.md), [types](types.md), [resource](resource.md), [error](error.md).
**Feature work:** [F24](../FEATURE-REGISTER.md#f24), [F25](../FEATURE-REGISTER.md#f25), [F54](../FEATURE-REGISTER.md#f54), [F56](../FEATURE-REGISTER.md#f56), [F60](../FEATURE-REGISTER.md#f60).
**Authority contracts:** [10-wire-sdk-and-studio](../10-wire-sdk-and-studio.md).

## Acceptance and failure handling
Partial frame, lowest capability intersection, length refusal and unknown request response matching.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-protocol/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-protocol/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-protocol/src/message.rs` | **message:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-protocol/src/framing.rs` | **framing:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-protocol/src/codec.rs` | **codec:** Transform bounded structured values in the named role, using qualified version, encoding and comparator. Return typed invalid/incompatible/budget faults, not an approximate value. | Canonical/typed golden, malformed input, exhausted work and round-trip. |
| `crates/samueldb-protocol/src/handshake.rs` | **handshake:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-protocol/src/negotiation.rs` | Hello, allowed profile and server scope -> required flag intersection and bounded session. | Version mismatch and loss of mandatory feature returns Unsupported before traffic. |
| `crates/samueldb-protocol/src/version.rs` | **version:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-protocol/src/error.rs` | **error:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |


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
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L7: literal candidate | Review context |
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
| TEST-D199C4E2BA47AB1B18F9-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `encoding`, `core`, `types`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** WireHeader,Handshake,Request,ServerFrame,EncodedStatus.; existing IDs TEST-D199C4E2BA47AB1B18F9-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** WireHeader,Handshake,Request,ServerFrame,EncodedStatus.; existing IDs TEST-D199C4E2BA47AB1B18F9-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Partial frame, lowest capability intersection, length refusal and unknown request response matching.; existing IDs TEST-D199C4E2BA47AB1B18F9-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Partial frame, lowest capability intersection, length refusal and unknown request response matching.; existing IDs TEST-D199C4E2BA47AB1B18F9-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

W1 message/frame encoding and negotiation boundary, not authoritative transaction engine.

Controlling and related design paths: [10-wire-sdk-and-studio.md](../10-wire-sdk-and-studio.md) · [186-w1-bounded-typed-frames.md](../186-w1-bounded-typed-frames.md) · [196-sdk-opaque-operation-and-reconnect.md](../196-sdk-opaque-operation-and-reconnect.md).

### Normative behaviour and paired acceptance

**REQ-D199C4E2BA47AB1B18F9-R154-01.** MUST preserve selected exact typed capabilities and required version semantics through protocol without silent fallback

**TEST-D199C4E2BA47AB1B18F9-R154-01 (NotRun; verifies REQ-D199C4E2BA47AB1B18F9-R154-01).** NotRun: offer alternate transport lacking required exact integer encoding and assert unsupported profile rather than float coercion

**REQ-D199C4E2BA47AB1B18F9-R154-02.** MUST keep transport-level terminal acknowledgement distinct from verified durable decision evidence

**TEST-D199C4E2BA47AB1B18F9-R154-02 (NotRun; verifies REQ-D199C4E2BA47AB1B18F9-R154-02).** NotRun: simulate receipt-less terminal frame after submitted mutation; assert no commit proof manufactured

### Applicability and remaining decisions

Only the existing protocol owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 194 — Scoped design closure

W1-INERT0 proposed first separately gated local structural fixture cell is narrower than the crate’s ordinary wire contract. It permits exactly one immutable raw outer frame view or one whole frozen typed registry row selection under a live caller-owned Resource work grant. No real Hello/Chosen interpretation, session, route, transport/codec or connection. Direct allowed list remains a ceiling; selected direct normal edges Resource and Error only. Existing six source paths lib, message, framing, version, negotiation, error take part. Keep codec and handshake (and every broad network contract) out of this selected module graph; do not stub them. No new wire tags or registry claims; supplied major/minor and feature keys belong to inert fixtures. Follow exact interface, precedence, resource and WI-01–07 oracles in independent qualification contract.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [187-w1-independent-qualification.md](../187-w1-independent-qualification.md) · [Cargo.toml.contract.md](../../../crates/samueldb-protocol/Cargo.toml.contract.md) · [184-w1-capability-negotiation.md](../184-w1-capability-negotiation.md) · [186-w1-bounded-typed-frames.md](../186-w1-bounded-typed-frames.md).

**REQ-D199C4E2BA47AB1B18F9-R194-01.** Protocol owner MUST keep the proposed six-role W1-INERT0 fixture cell separate from activated real W1 wire and authenticated session capabilities.

**TEST-D199C4E2BA47AB1B18F9-R194-01 (NotRun; verifies REQ-D199C4E2BA47AB1B18F9-R194-01).** WI-07: inspect selected unit and source declarations for both selector-off and selected cell; selected cell only six roles, two specified direct normal edges, no transport/codecs/handshake. Actual builds NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit.

**Remaining gate:** Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Candidate design closure

W1-HSSTEP0 proposed independently gated Pure connection-local W1 handshake state transition model from typed synthetic events. The proposed selector w1-hsstep0-reference is default off; exact selected protocol roles: lib.rs, handshake.rs. Normal direct edges protocol→Resource and protocol→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 17 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The owner-level interface/algorithm and complete fixtures are in the designated anchor. Real capability remains unsupported until separately qualified; no architectural authority or version change.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [185-w1-authenticated-session-binding.md](../185-w1-authenticated-session-binding.md) · [Cargo.toml.contract.md](../../../crates/samueldb-protocol/Cargo.toml.contract.md) · [184-w1-capability-negotiation.md](../184-w1-capability-negotiation.md) · [187-w1-independent-qualification.md](../187-w1-independent-qualification.md).

**REQ-D199C4E2BA47AB1B18F9-R195-01.** W1-HSSTEP0 design MUST keep this exact selected local scope separate from broader protocol runtime.

**TEST-D199C4E2BA47AB1B18F9-R195-01 (NotRun; verifies REQ-D199C4E2BA47AB1B18F9-R195-01).** W1-HSSTEP0: try to treat candidate fixture result as actual authority; prohibited. Check exact role and dependency closure, no provider or runtime activation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

Protocol w1-hello-codec0-reference (default off) selects exactly lib, codec, framing, message, error. Three exact direct normal edges Encoding/cv1-hello-map0-reference, Resource/g1-v, Error/g1-v defaults off; no handshake, negotiation/version, Core, Types, transport/other server profile or existing W1-INERT0 union. Resource→Error, Error→none; eight Resource and seven Error selected roles as previously approved, exact combined design count 27 (5 Protocol +7 Encoding +15 inherited). Native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo1.97.1. No actual source/manifests, selected units, package install, code/build or runtime qualifies.
First selected typed Hello codec only; existing untyped structural W1-INERT0 and handshake fixture remain separately selected. Protocol owns literal W1 schema while Encoding owns byte format; no new kind or stable feature registry/transport activation.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [187-w1-independent-qualification.md](../187-w1-independent-qualification.md) · [20-format-and-wire-registries.md](../20-format-and-wire-registries.md) · [Cargo.toml.contract.md](../../../crates/samueldb-protocol/Cargo.toml.contract.md) · [encoding.md](encoding.md).

**REQ-D199C4E2BA47AB1B18F9-R196-01.** Protocol MUST maintain separately selected typed Hello and source/edge boundaries; no W1-INERT0 or actual session auto-enable.

**TEST-D199C4E2BA47AB1B18F9-R196-01 (NotRun; verifies REQ-D199C4E2BA47AB1B18F9-R196-01).** HC0-05: exact module selection, reject codec feature widening into handshake/negotiation/transport or another payload branch.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
