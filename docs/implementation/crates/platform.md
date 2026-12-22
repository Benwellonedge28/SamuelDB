---
document_id: "SDB-DOC-E392D3EF90BE4902D636"
title: "Implementation contract: samueldb-platform"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "platform"
contract_level: 2
design_path: "docs/implementation/crates/platform.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["error","resource"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-E392D3EF90BE4902D636-R153-01","REQ-E392D3EF90BE4902D636-R153-02","REQ-E392D3EF90BE4902D636-R196-01"]
test_ids: ["TEST-E392D3EF90BE4902D636-EFF5EF978D","TEST-E392D3EF90BE4902D636-R153-01","TEST-E392D3EF90BE4902D636-R153-02","TEST-E392D3EF90BE4902D636-R196-01"]
referenced_requirement_ids: ["F03","F09","F20","F50"]
prior_document_sha256: "ca21e24b0b8de11209aa21605b217e77a5b9dac47615023e571daade447564e0"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e743f95072c526cf037b85f361e21e808b103efef856270547a53463de0a169f"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-E392D3EF90BE4902D636-EFF5EF978D"],"dependency":["TEST-E392D3EF90BE4902D636-EFF5EF978D"],"failure":["TEST-E392D3EF90BE4902D636-EFF5EF978D"],"verification":["TEST-E392D3EF90BE4902D636-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-E392D3EF90BE4902D636-R153-01","test":"TEST-E392D3EF90BE4902D636-R153-01","status":"NotRun"},{"requirement":"REQ-E392D3EF90BE4902D636-R153-02","test":"TEST-E392D3EF90BE4902D636-R153-02","status":"NotRun"},{"requirement":"REQ-E392D3EF90BE4902D636-R196-01","test":"TEST-E392D3EF90BE4902D636-R196-01","status":"NotRun"}]
r196_review: {"disposition":"PLAT0-QUALIFIED-METADATA scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
---

# Implementation contract: samueldb-platform

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** HostCapabilities,StorageHost,Clock,EntropySource,Scheduler.
**Behavior:** Return qualified safe primitive handles and exact I/O outcomes; optional acceleration only after negotiation.
**Allowed direct internal dependencies:** [error](error.md), [resource](resource.md).
**Feature work:** [F03](../FEATURE-REGISTER.md#f03), [F09](../FEATURE-REGISTER.md#f09), [F20](../FEATURE-REGISTER.md#f20), [F50](../FEATURE-REGISTER.md#f50).
**Authority contracts:** [17-hardware-and-deployment-automation](../17-hardware-and-deployment-automation.md).

## Acceptance and failure handling
Simulated clocks/fault primitives produce deterministic traces; unsupported barriers refuse durable.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-platform/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-platform/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-platform/src/platform.rs` | **platform:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-platform/src/memory.rs` | **memory:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-platform/src/filesystem.rs` | **filesystem:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-platform/src/processor.rs` | **processor:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-platform/src/network.rs` | **network:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-platform/src/accelerator.rs` | **accelerator:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-platform/src/capabilities.rs` | **capabilities:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-platform/src/provider.rs` | **provider:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |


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
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Extensibility | L7: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L13: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-E392D3EF90BE4902D636-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `error`, `resource`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** HostCapabilities,StorageHost,Clock,EntropySource,Scheduler.; existing IDs TEST-E392D3EF90BE4902D636-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** HostCapabilities,StorageHost,Clock,EntropySource,Scheduler.; existing IDs TEST-E392D3EF90BE4902D636-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Simulated clocks/fault primitives produce deterministic traces; unsupported barriers refuse durable.; existing IDs TEST-E392D3EF90BE4902D636-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Simulated clocks/fault primitives produce deterministic traces; unsupported barriers refuse durable.; existing IDs TEST-E392D3EF90BE4902D636-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified safe host primitive evidence -> scoped capability observations and port abstractions for storage, clocks, entropy, scheduling and optional accelerator.

Controlling and related design paths: [Cargo.toml.contract.md](../../../crates/samueldb-platform/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-platform/src/lib.contract.md) · [platform.contract.md](../../../crates/samueldb-platform/src/platform.contract.md) · [330-r049-platform-qualification-contract.md](../330-r049-platform-qualification-contract.md).

### Normative behaviour and paired acceptance

**REQ-E392D3EF90BE4902D636-R153-01.** The crate MUST separate measured primitive qualification from profile deployment and MUST NOT treat a detected provider as a complete coherent bundle.

**TEST-E392D3EF90BE4902D636-R153-01 (NotRun; verifies REQ-E392D3EF90BE4902D636-R153-01).** NotRun: Present measured network and CPU evidence but absent durable directory barrier; platform reports missing barrier and no writer-readiness conclusion.

**REQ-E392D3EF90BE4902D636-R153-02.** The crate MUST maintain Safe Rust and resource/error dependency ceiling even for optional provider alternatives.

**TEST-E392D3EF90BE4902D636-R153-02 (NotRun; verifies REQ-E392D3EF90BE4902D636-R153-02).** NotRun: Review alternate host adapter graph that hides native linkage behind a feature and imports storage semantics; qualification remains blocked.

### Applicability and remaining decisions

Platform is reusable primitive authority; core/composition negotiate lifecycle and owner storage/transaction constructs logical guarantees.

**Open before D4:** Host-specific containment, sync, parity and resource safety evidence awaits implementation.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 196 — Candidate design closure

### PLAT0-QUALIFIED-METADATA — parity selector/result comparison and bounded volatile channel accounting

This cell defines reusable private platform metadata/credit mechanisms without creating a device driver, hardware/native kernel, actual network channel or wire protocol. Producer supplies typed qualified context facts; no external provider calls, no current trust or capabilities minted. Context fixed {operator:u64, operator_revision:u64, domain:u64, numeric_context:u64, target:[u8;32], provider_build:[u8;32], device_revision:u64, driver_revision:u64, capability:[u8;32]} exact tuple, opaque fingerprints supplied externally, not computed; IDs nonzero. Kernel selection candidate lists borrowed ordered PathFact{kind:Reference|Accelerated, context, qualified:Option<bool>, current:bool}. Requested kind explicit; actual reference context may differ in provider/device and has its own requested full tuple; no fallback selected by this function. Precharge n inspections; compare identity exactly to requested context, qualified=true/current true, kind exact. Zero matches Unqualified; more than one match Ambiguous; exactly one => candidate selected index (not executable handle). No unsupported kind/coercion. Actual device enabled separately.

Parity observation: expected reference and device context independently supplied and matched to two observed results. Both must correspond to same exact operator/revision/domain/numeric context (device/provider tuple separately expected). OutputFacts = KnownSuccess(borrowed canonical bytes) | KnownFailure{class:u64,code:u64,typed_args:&[u64]} | Unavailable; canonicality and verified origin external prerequisite, bytes are not interpreted by Platform. Compare outcome discriminant, then full byte length/contents or all failure code/class/args, not driver messages. Precharge comparison extent from explicit u64 allowance with checked usize conversion, no allocation or partial output. Refuse unknown/mismatched context before examining results; exact equality => ParityObserved only; mismatch => QuarantineProposal for exact device context. Baseline choice distinct and optional: if request explicitly Optional, already computed independent reference result qualified and current release evidence matches exact context, mismatch may yield BaselineCandidate only; otherwise no result candidate. Cancellation true precedence before parity. No device execution, new fallback call, arithmetic approximation, public release or actual quarantine authority.

Channel bookkeeping: standalone typed credit/receipt metadata state, not actual wire/transport. ChannelBasis {peer:u128,scope:u128,incarnation:u128,generation:u64}, nonzero IDs. Private non-clone state bound to exact basis, configured credit limit u64, used=0, and caller-owned fixed slice of Slot = Unused | Outstanding{operation:u128, charged:u64} | Resolved{operation:u128, charged:u64, terminal:Delivered|NotDelivered}; all initialized Unused. Resolved identities remain tombstones until this immutable channel generation is retired; never reuse a slot/operation inside the same generation, since a late ack could otherwise release a new debit. SendAdmission(basis,operation,charge>0): compare exact basis, open state, nonzero op, reject duplicate ID in any Outstanding or Resolved slot, find Unused slot, compare charge<=limit-used (checked), then commit scalar debit and insert exact record in one &mut state transition. Slot count is actual caller-supplied resource capacity, not protocol semantic cap. When Unused slots exhausted, new admission refuses; no tombstone eviction or operation ID reuse. Caller may separately retire a fully resolved generation through owner authority and establish a new independently admitted distinct basis; no reset within generation. Acknowledgement/close metadata: Ack(basis,operation,observed_terminal:Delivered|NotDelivered|Unknown): exact current open basis and outstanding ID; unknown retains debit/record; known delivery releases only original charge once with invariant used>=charge, replaces slot with matching Resolved tombstone; duplicate/unknown ID refuses, not credit again. Ack says transport only, no remote durable outcome. Close transitions open→closed with outstanding records retained (no release inferred by socket close); ResolveClosed accepts exact closed basis and known disposition per outstanding operation and reconciles charge once; new basis/new state distinct, original still holds uncertain credit until resolution/cleanup authority. Close idempotent local status, no automatic reconnect/retry or charge transfer. Whole private state exclusive &mut, no lock/callback, status outputs opaque metadata, no payload/frame bytes. Work bound explicit scan allowance >= slot_count per operation (checked conversion), bounded by supplied storage and checked sums, no heap/IO/scheduling. Resource/transport owners remain needed for live channel/receipts; no encoding assigned or public Error codes. Each selected module uses exact local typed outcomes; broad network/accelerator/processor profiles remain held.


Separate explicit default-off plat0-qualified-metadata design-only cell. Select exactly existing source positions processor.rs, accelerator.rs, network.rs, lib.rs. Zero added normal/dev/build package dependency edges, external deps, macro/build scripts or foreign linkage; only safe core/std scalar/borrowed-memory operations within this cell, same-source tests. Native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo 1.97.1 baseline of previous selected cells. No implicit all-features union, no actual manifest/lock/build or activation.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../../crates/samueldb-platform/Cargo.toml.contract.md) · [processor.contract.md](../../../crates/samueldb-platform/src/processor.contract.md) · [accelerator.contract.md](../../../crates/samueldb-platform/src/accelerator.contract.md) · [network.contract.md](../../../crates/samueldb-platform/src/network.contract.md) · [lib.contract.md](../../../crates/samueldb-platform/src/lib.contract.md) · [268-p010-precision-hardware-parity.md](../268-p010-precision-hardware-parity.md) · [196-sdk-opaque-operation-and-reconnect.md](../196-sdk-opaque-operation-and-reconnect.md).

**REQ-E392D3EF90BE4902D636-R196-01.** PLAT0-QUALIFIED-METADATA owner MUST preserve exact private owner-input/output semantics and scope specified here; no effect authority inferred.

**TEST-E392D3EF90BE4902D636-R196-01 (NotRun; verifies REQ-E392D3EF90BE4902D636-R196-01).** PLAT0-OWNER: context-qualified path selected, parity mismatch produces quarantine proposal, unknown/close retains debit until exact known original resolves; no actual device/network work.

**Design handoff disposition:** PLAT0-QUALIFIED-METADATA scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
