---
document_id: "SDB-DOC-80356A4A9BACFBAE1ACB"
title: "Implementation contract: samueldb-extension-api"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "extension-api"
contract_level: 2
design_path: "docs/implementation/crates/extension-api.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["registry","types","core","security","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-80356A4A9BACFBAE1ACB-R153-01","REQ-80356A4A9BACFBAE1ACB-R153-02","REQ-80356A4A9BACFBAE1ACB-R195-01","REQ-80356A4A9BACFBAE1ACB-R196-01"]
test_ids: ["TEST-80356A4A9BACFBAE1ACB-EFF5EF978D","TEST-80356A4A9BACFBAE1ACB-R153-01","TEST-80356A4A9BACFBAE1ACB-R153-02","TEST-80356A4A9BACFBAE1ACB-R195-01","TEST-80356A4A9BACFBAE1ACB-R196-01"]
referenced_requirement_ids: ["F53","F57"]
prior_document_sha256: "9b4c365f5e716208d1ecba6f3db1b9d870afb7854ae4d499f8240f380aa89dd5"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a75cb2b71c43f866d985c4960fa592ff47db0a6a9c1b78f8435c2a60def3d41e"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-80356A4A9BACFBAE1ACB-EFF5EF978D"],"dependency":["TEST-80356A4A9BACFBAE1ACB-EFF5EF978D"],"failure":["TEST-80356A4A9BACFBAE1ACB-EFF5EF978D"],"verification":["TEST-80356A4A9BACFBAE1ACB-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-80356A4A9BACFBAE1ACB-R153-01","test":"TEST-80356A4A9BACFBAE1ACB-R153-01","status":"NotRun"},{"requirement":"REQ-80356A4A9BACFBAE1ACB-R153-02","test":"TEST-80356A4A9BACFBAE1ACB-R153-02","status":"NotRun"},{"requirement":"REQ-80356A4A9BACFBAE1ACB-R195-01","test":"TEST-80356A4A9BACFBAE1ACB-R195-01","status":"NotRun"},{"requirement":"REQ-80356A4A9BACFBAE1ACB-R196-01","test":"TEST-80356A4A9BACFBAE1ACB-R196-01","status":"NotRun"}]
r195_review: {"disposition":"EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"EXT1-METADATA-PLAN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
---

# Implementation contract: samueldb-extension-api

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** ExtensionManifest,HostCapability,PluginState,FuelBudget.
**Behavior:** Approve and stage versioned provider/plugin capabilities. Host lifecycle scoped; no unrestricted effects in replay.
**Allowed direct internal dependencies:** [registry](registry.md), [types](types.md), [core](core.md), [security](security.md), [resource](resource.md), [error](error.md).
**Feature work:** [F53](../FEATURE-REGISTER.md#f53), [F57](../FEATURE-REGISTER.md#f57).
**Authority contracts:** [16-extensions-foreign-interfaces](../16-extensions-foreign-interfaces.md).

## Acceptance and failure handling
Reject unsafe grants, duplicate type owner, incompatible ABI and resource overuse.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-extension-api/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-extension-api/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-extension-api/src/extension.rs` | **extension:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-extension-api/src/manifest.rs` | **manifest:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-extension-api/src/version.rs` | **version:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-extension-api/src/capability.rs` | **capability:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-extension-api/src/permission.rs` | **permission:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-extension-api/src/lifecycle.rs` | **lifecycle:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-extension-api/src/compatibility.rs` | **compatibility:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |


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
| Data model | L13: literal candidate | Review context |
| Interfaces | L1: Implementation contract: samueldb-extension-api | Review section |
| Behaviour | L13: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L8: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L1: Implementation contract: samueldb-extension-api | Review section |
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
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-80356A4A9BACFBAE1ACB-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `registry`, `types`, `core`, `security`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** ExtensionManifest,HostCapability,PluginState,FuelBudget.; existing IDs TEST-80356A4A9BACFBAE1ACB-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** ExtensionManifest,HostCapability,PluginState,FuelBudget.; existing IDs TEST-80356A4A9BACFBAE1ACB-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Reject unsafe grants, duplicate type owner, incompatible ABI and resource overuse.; existing IDs TEST-80356A4A9BACFBAE1ACB-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Reject unsafe grants, duplicate type owner, incompatible ABI and resource overuse.; existing IDs TEST-80356A4A9BACFBAE1ACB-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Extension-api approves inert candidate manifests and stages versioned plugin capabilities through scoped lifecycle; active generation, exact dependency evidence, host grant, bound invocation and FuelBudget qualify calls separately. Registry retains type/provider authority.

Controlling and related design paths: [manifest.contract.md](../../../crates/samueldb-extension-api/src/manifest.contract.md) · [lifecycle.contract.md](../../../crates/samueldb-extension-api/src/lifecycle.contract.md) · [compatibility.contract.md](../../../crates/samueldb-extension-api/src/compatibility.contract.md) · [capability.contract.md](../../../crates/samueldb-extension-api/src/capability.contract.md) · [pure_eval.contract.md](../../../crates/samueldb-extension-api/src/pure_eval.contract.md) · [16-extensions-foreign-interfaces.md](../16-extensions-foreign-interfaces.md).

### Normative behaviour and paired acceptance

**REQ-80356A4A9BACFBAE1ACB-R153-01.** The extension boundary MUST reject unsupported capability and resource overuse independently of signature validity and MUST NOT fall back to native execution.

**TEST-80356A4A9BACFBAE1ACB-R153-01 (NotRun; verifies REQ-80356A4A9BACFBAE1ACB-R153-01).** NotRun: Submit trusted exact manifest for an otherwise matching pure candidate that demands ambient file access; assert no activation. For an admitted purely typed candidate with one-short charged step, assert no result or host effect and no native fallback.

**REQ-80356A4A9BACFBAE1ACB-R153-02.** Same-version provider activation MUST preserve registry ownership and qualified interface/codec/comparison semantics across pinned old values; duplicate type owner or incompatible artifact MUST refuse.

**TEST-80356A4A9BACFBAE1ACB-R153-02 (NotRun; verifies REQ-80356A4A9BACFBAE1ACB-R153-02).** NotRun: Register qualified existing type owner A with pinned old values, stage candidate B under same type name claiming replacement without matching owner/evidence and with changed comparator semantics. Assert no active generation change, older pinned data remains interpreted by A and no second owner registered.

### Applicability and remaining decisions

An immutable manifest is description, not invocation permission; compatibility evidence does not authorize provider replacement. Pure evaluation is distinct from capability-bearing extensions, and unsupported profiles remain disabled.

**Open before D4:** Actual Safe Rust guest/runtime and resource meter implementation, registry ownership evidence, exact version tuples and activation CAS qualification remain pending. No active deployment or D4 status inferred.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

### EXT0-BOOL-DESC — capability-free typed Boolean interpreter and descriptor review

The PEX1 owner already defines lower-index DAG, typed comparison/conditional, immutable descriptors, effect negotiation and independent fuel. This separate narrow standalone local fixture admits only public synthetic Boolean values, no actual artifact registry, credential, security grant, external signature, numeric context, opaque ABI, canonical program digest or executable registration. One graph root at last node, nonempty. Input borrowed ordered nodes Node = Const(bool)|Argument(u64)|Equal(u64,u64)|If{condition:u64,then:u64,else:u64}; arguments borrowed bools, exact declared count equals length. All edges earlier-index (u64 index checked to usize and < current); all nodes typed Boolean; check every node including untaken branch. Descriptor immutable ref carries exact registry ExtBoolDescR1, interpreter/cost/type tuple {Bool, graph-v1, cost-v1}, declared argument length, node length; compare full tuple, exact lengths, no effects. No encoded bytes or digest; not PEX1 public registration, just typed in-memory subset chosen independently. Validate all nodes sequentially with explicit validation work allowance >= n; checked conversion of counts and index arithmetic before accesses; argument index check against length. Structure proof opaque lifetime borrowing exact graph and argument count, not authority or serializable; no global cache. Execution separate budget = logical node visits; require exact n-slot caller-owned mutable scratch slice of enum Unseen|False|True, and exact n-slot safe work-frame buffer (frame {node index, phase}, phase Start|AfterLeftOrCondition|AfterRightOrBranch). Scratch initially reset only after validation and capacity/budget admission. Frames no recursion/heap. Before first reaching an Unseen node, charge one visit; before pushing child use checked capacity, all references earlier so depth<=n. On Equal compute left first then right, use same memoized frame values; If evaluates condition then chosen branch only. Memoized node retrieval cost zero node visits (frame check bounded <= two edge resolutions per newly evaluated node); no evaluation of unselected branch. On completion root bool copied only after exact result type; on exhaustion clear scratch/frames, return no partial result, no fallback. Validation allowance charged for all nodes regardless reachability. Execution deterministically visits only reachable nodes and chosen branch, argument order unchanged. No external calls, policy/API, database, filesystem, network, random, clock or live host effect. Capability-free tuple only; rejects any mandatory effect request, version mismatch, wrong graph/argument shape, budget or scratch mismatch. Typed domain failures local, not new Error codes. Borrowed buffers and static scalar types, caller-owned memory, no hidden allocation. Report exact compatibility of identical tuples and effect-free declarations, no broader format conversion or registration. Lifecycle, real permission and artifact activation explicitly held.


 Proposed isolated default-off ext0-bool-desc feature. Exact selected existing source roles: manifest.rs, version.rs, compatibility.rs, capability.rs, pure_validation.rs, pure_eval.rs, portable_function.rs, extension.rs, lib.rs. Exact dependency graph: zero normal/dev/build dependencies. No extra targets, new paths, external packages, codegen or implicit default/all-features union. Existing native x86_64-unknown-linux-gnu host/target, edition2021 resolver2 and proposed Rust/Cargo 1.97.1 basis; actual toolchain/source/manifest/lock/unit graph/P-SAFE and same-source tests NotRun. This documents a candidate scope only; no existing scope or build activation changed. This fixture does not claim PEX1 static resource admission. Independently derived upper bound is n possible evaluation visits and n frames; caller-explicit logical fuel may be smaller solely to exercise successful lazy branches or deterministic exhaustion; separate actual PEX1 resource grants require conservative static admission. Clear scratch on both success and post-admission refusal.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../../crates/samueldb-extension-api/Cargo.toml.contract.md) · [180-pure-extension-interpreter-profile.md](../180-pure-extension-interpreter-profile.md) · [181-pure-extension-budgets-and-determinism.md](../181-pure-extension-budgets-and-determinism.md) · [182-pure-extension-registration-and-revocation.md](../182-pure-extension-registration-and-revocation.md) · [183-pure-extension-evidence-and-boundaries.md](../183-pure-extension-evidence-and-boundaries.md) · [manifest.contract.md](../../../crates/samueldb-extension-api/src/manifest.contract.md) · [version.contract.md](../../../crates/samueldb-extension-api/src/version.contract.md) · [compatibility.contract.md](../../../crates/samueldb-extension-api/src/compatibility.contract.md) · [capability.contract.md](../../../crates/samueldb-extension-api/src/capability.contract.md) · [pure_validation.contract.md](../../../crates/samueldb-extension-api/src/pure_validation.contract.md) · [pure_eval.contract.md](../../../crates/samueldb-extension-api/src/pure_eval.contract.md) · [portable_function.contract.md](../../../crates/samueldb-extension-api/src/portable_function.contract.md) · [extension.contract.md](../../../crates/samueldb-extension-api/src/extension.contract.md) · [lib.contract.md](../../../crates/samueldb-extension-api/src/lib.contract.md).

**REQ-80356A4A9BACFBAE1ACB-R195-01.** Exact EXT0-BOOL-DESC selected boundary MUST preserve its typed result authority and scope-defined validation, ordering and refusals without importing live capability.

**TEST-80356A4A9BACFBAE1ACB-R195-01 (NotRun; verifies REQ-80356A4A9BACFBAE1ACB-R195-01).** BOOL-DESC-OWNER: shape-valid four-node conditional evaluates chosen branch with fuel3; malformed untaken reference refuses validation. Unsupported descriptor effect cannot execute and no active artifact returned. NotRun.

**Design handoff disposition:** EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

### EXT1-METADATA-PLAN — authoritative-input reducer for extension lifecycle and permission

An independently implementable private planning reducer under exact owner-supplied immutable artifact state. Input typed record {namespace:u128, artifact:u128, version:u64, digest:[u8;32], generation:u64,state:Staged|Validated|Active|Draining|Retired, qualified:bool, authorized:bool, dependency_count:Option<u64>, pinned_count:Option<u64>}; identifiers nonzero, digest is opaque already-owner-supplied bytes not calculated or authenticated here. Request contains exact previous record identity including digest/state/generation and intended transition Validate|Activate|Drain|Retire. First compare entire identity, refuse if stale or mismatched. Staged→Validated requires qualified; Validated→Active requires independently qualified and authorized currently; Active→Draining authorized; Draining→Retired authorized, both dependencies/pins known zero; invalid source/transition refuses. Checked generation+1 before forming proposal. Return exact expected record and proposed successor record in fixed private object, no mutation/registry receipt. Owner catalog/registry alone may verify current evidence and publish CAS, uncertain CAS resolved externally by original operation identity; planner cannot rebase or activate. Observed booleans are owner-evidence inputs not caller permissions; standalone private typed reducer may classify unverified fixture observations but no public grant. Actual manifest signature/registration and provider activation separately held.

Permission gate consumes same immutable artifact identity, active generation, current execution scope tuple {principal:u128,purpose:u64, scope:u128, recipient:u128, epoch:u64}, and independently observed current authorization facts. Prepare invocation proposal only if exact artifact Active/current, execution fact matches scope and allowed, recipient still not a grant to publish. Release proposal requires original invocation full binding, staged private result identity (opaque u128 and exact artifact tuple), current Active generation and separate release fact with exact recipient/purpose/scope/epoch. Revocation, mismatch, inactive artifact or false/missing witness denies; drain only cleanup, not release. No externally constructible execution handle or result bytes; gate produces CandidateEligible proposal only, no actual computation or recipient disclosure. Existing EXT0 pure Boolean fixture does not inherit this. Fixed scalar tuples/no dynamic allocation, checked successors, no ambient lookup, signatures, permission minting, IO, registry/transaction edges. Actual authorization and release fences external owner compare remains mandatory. No wire/persistence/global error codes.


Separate explicit default-off ext1-metadata-plan design-only cell. Select exactly existing source positions lifecycle.rs, permission.rs, lib.rs. Zero added normal/dev/build package dependency edges, external deps, macro/build scripts or foreign linkage; only safe core/std scalar/borrowed-memory operations within this cell, same-source tests. Native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo 1.97.1 baseline of previous selected cells. No implicit all-features union, no actual manifest/lock/build or activation.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../../crates/samueldb-extension-api/Cargo.toml.contract.md) · [lifecycle.contract.md](../../../crates/samueldb-extension-api/src/lifecycle.contract.md) · [permission.contract.md](../../../crates/samueldb-extension-api/src/permission.contract.md) · [lib.contract.md](../../../crates/samueldb-extension-api/src/lib.contract.md) · [182-pure-extension-registration-and-revocation.md](../182-pure-extension-registration-and-revocation.md) · [180-pure-extension-interpreter-profile.md](../180-pure-extension-interpreter-profile.md).

**REQ-80356A4A9BACFBAE1ACB-R196-01.** EXT1-METADATA-PLAN owner MUST preserve exact private owner-input/output semantics and scope specified here; no effect authority inferred.

**TEST-80356A4A9BACFBAE1ACB-R196-01 (NotRun; verifies REQ-80356A4A9BACFBAE1ACB-R196-01).** EXT1-OWNER: successful Validated→Active proposal, then separately qualified release proposal; stale generation or unknown pins refuse; no actual registry effects.

**Design handoff disposition:** EXT1-METADATA-PLAN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
