---
document_id: "SDB-DOC-E956C6EA98A4FF049751"
title: "Implementation contract: samueldb-config"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "config"
contract_level: 2
design_path: "docs/implementation/crates/config.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","resource","registry","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-E956C6EA98A4FF049751-R153-01","REQ-E956C6EA98A4FF049751-R153-02","REQ-E956C6EA98A4FF049751-R194-01","REQ-E956C6EA98A4FF049751-R195-01"]
test_ids: ["TEST-E956C6EA98A4FF049751-EFF5EF978D","TEST-E956C6EA98A4FF049751-R153-01","TEST-E956C6EA98A4FF049751-R153-02","TEST-E956C6EA98A4FF049751-R194-01","TEST-E956C6EA98A4FF049751-R195-01"]
referenced_requirement_ids: ["F02"]
prior_document_sha256: "41e498f8a4f166123c4ab1998279d7f9b56b76a6940f71c6c0ae8e7717be3a3d"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c46056596e953e347a001373da48dd4e738b20f9077f308c1f938b34b6e1bf0a"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-E956C6EA98A4FF049751-EFF5EF978D"],"dependency":["TEST-E956C6EA98A4FF049751-EFF5EF978D"],"failure":["TEST-E956C6EA98A4FF049751-EFF5EF978D"],"verification":["TEST-E956C6EA98A4FF049751-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-E956C6EA98A4FF049751-R153-01","test":"TEST-E956C6EA98A4FF049751-R153-01","status":"NotRun"},{"requirement":"REQ-E956C6EA98A4FF049751-R153-02","test":"TEST-E956C6EA98A4FF049751-R153-02","status":"NotRun"},{"requirement":"REQ-E956C6EA98A4FF049751-R194-01","test":"TEST-E956C6EA98A4FF049751-R194-01","status":"NotRun"},{"requirement":"REQ-E956C6EA98A4FF049751-R195-01","test":"TEST-E956C6EA98A4FF049751-R195-01","status":"NotRun"}]
r194_review: {"disposition":"CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun","remaining_gate":"Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun."}
r195_review: {"disposition":"CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
---

# Implementation contract: samueldb-config

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** EffectiveProfile,HostLimits,ConfigEpoch,Overrides.
**Behavior:** Validate typed profile, pin/redact effective fields and budget provenance; env runtime may narrow not silently weaken.
**Allowed direct internal dependencies:** [core](core.md), [resource](resource.md), [registry](registry.md), [error](error.md).
**Feature work:** [F02](../FEATURE-REGISTER.md#f02).
**Authority contracts:** [01-profiles-and-defaults](../01-profiles-and-defaults.md).

## Acceptance and failure handling
Duplicate/unsupported setting fails; new epoch does not mutate active transactional semantics.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-config/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-config/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-config/src/config.rs` | **config:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-config/src/loader.rs` | **loader:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-config/src/validation.rs` | **validation:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-config/src/defaults.rs` | **defaults:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-config/src/reload.rs` | **reload:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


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
| Data model | L7: literal candidate | Review context |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L7: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | L7: literal candidate | Review context |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Extensibility | L14: literal candidate | Review context |
| Configuration | L7: literal candidate | Review context |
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
| TEST-E956C6EA98A4FF049751-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `resource`, `registry`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** EffectiveProfile,HostLimits,ConfigEpoch,Overrides.; existing IDs TEST-E956C6EA98A4FF049751-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** EffectiveProfile,HostLimits,ConfigEpoch,Overrides.; existing IDs TEST-E956C6EA98A4FF049751-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Duplicate/unsupported setting fails; new epoch does not mutate active transactional semantics.; existing IDs TEST-E956C6EA98A4FF049751-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Duplicate/unsupported setting fails; new epoch does not mutate active transactional semantics.; existing IDs TEST-E956C6EA98A4FF049751-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Profile and admitted typed overrides -> immutable candidate, validation evidence and admitted effective config generation.

Controlling and related design paths: [Cargo.toml.contract.md](../../../crates/samueldb-config/Cargo.toml.contract.md) · [config.contract.md](../../../crates/samueldb-config/src/config.contract.md) · [reload.contract.md](../../../crates/samueldb-config/src/reload.contract.md).

### Normative behaviour and paired acceptance

**REQ-E956C6EA98A4FF049751-R153-01.** The crate MUST enforce authority precedence and preserve typed provenance for each effective field.

**TEST-E956C6EA98A4FF049751-R153-01 (NotRun; verifies REQ-E956C6EA98A4FF049751-R153-01).** NotRun: Supply two competing explicit overrides at same authority with no resolution; deny rather than derive effective values from input order.

**REQ-E956C6EA98A4FF049751-R153-02.** The crate MUST publish only validated generation changes and MUST preserve already admitted semantics under old epoch.

**TEST-E956C6EA98A4FF049751-R153-02 (NotRun; verifies REQ-E956C6EA98A4FF049751-R153-02).** NotRun: Admit a request on generation 4, publish generation 5, and observe original request retains its initial policy/accounting; newly admitted uses 5.

### Applicability and remaining decisions

Config owns effective policy inputs, not registry/provider selection, migration, storage or transaction authority.

**Open before D4:** Concrete schema, CAS mechanism and admitted profile defaults remain implementation evidence requirements.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 194 — Scoped design closure

### Inert default-off CFG0-BUDGET-INSPECT candidate

Config implements its structured builder budget provenance as standalone scalar-only fixture using four existing source roles lib/config/defaults/validation. Exact fields, resolver order and report fixed in Doc367 scoped amendment and source contracts. Owns candidate inspection only, not runtime load/reload, authoritative effective snapshot or host measurement. Borrowed synthetic fixture only; immutable scalar report or local refusal only. No private runtime implementation or dependency used to manufacture proof. Core/resource/registry/error remain broader owner relationships and dependency ceiling, not selected dependencies here. Actual cross-package error authority remains Error owner. Resource alone admits actual budgets; these values cannot instantiate grant. Projection cannot bypass validation. No file, persistent identity, provider, protected release, networking, generation or EffectiveProfile. Any operational inspection needs distinct authority, approved scope and selected graph. Exact role closure in manifest amendment; acceptance across four roles covers defaults, precedence, validation and façade isolation. Loader/reload remain held because excluded.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [01-profiles-and-defaults.md](../01-profiles-and-defaults.md) · [367-r054-config-and-readiness-contract.md](../367-r054-config-and-readiness-contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-config/Cargo.toml.contract.md) · [config.contract.md](../../../crates/samueldb-config/src/config.contract.md) · [defaults.contract.md](../../../crates/samueldb-config/src/defaults.contract.md) · [validation.contract.md](../../../crates/samueldb-config/src/validation.contract.md) · [lib.contract.md](../../../crates/samueldb-config/src/lib.contract.md).

**REQ-E956C6EA98A4FF049751-R194-01.** Owner MUST keep inert budget facts and runtime snapshots or permits disjoint, including type construction and dependency closure.

**TEST-E956C6EA98A4FF049751-R194-01 (NotRun; verifies REQ-E956C6EA98A4FF049751-R194-01).** CFG0-OWN01 (proposed): inspect Both then attempt to use report as live EffectiveProfile, ConfigEpoch or grant; no constructor/conversion or owner call reachable. Loader/reload absent. Neither still rejects invalid cap. Broader scopes unselected.

**Design handoff disposition:** CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun.

**Remaining gate:** Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Candidate design closure

### CFG1-FIXTURE-TRANSITION — bounded typed load and volatile fixture reload

This separate selection extends approved CFG0-BUDGET-INSPECT for a synthetic complete borrowed configuration document and one local fixture state transition. Does not implement real host path/read, file containment, runtime ConfigEpoch, EffectiveProfile, policy authority or provider activation. Exact local text subset of typed TOML: zero, one or two lines; each nonempty line exactly "data-memory-bytes = " or "active-operation-memory-bytes = " followed by canonical ASCII u64 decimal and LF (no CR, comments, whitespace/leading zero except "0", signed/decimal/fractional/string, alias or other key). Empty complete input inherits defaults. Input FixtureSource {bytes:&[u8], terminal:Complete|Interrupted|ReadError} synthetic immutable source state, explicit u64 byte allowance; terminal not real EOF proof. Reject noncomplete before parse; checked extent conversion and precharge full byte count; reject input > 2 lines as registry shape, any duplicate key separately rejected, unknown key/invalid literal ⇒ InvalidSyntax or UnsupportedField, checked multiply/add overflow ⇒ RangeOverflow. Single sequential byte scan, fixed prefix tests, no allocations; fixed local slots and 2-entry override buffer. Canonical decimal length >20 ⇒ RangeOverflow; checked multiply/add catches 20-digit value > u64::MAX; invalid digit/leading zero ⇒ InvalidSyntax first within its line. A complete line is parsed and validated in input order; duplicate recognized key rejected before interpreting its value when preceding valid line already owned that slot. No accepting a partial override map on any failure. Parser doesn't construct live snapshot. Valid typed deployment overrides handed to existing CFG0 with independently supplied typed host/session/operation values, Both projection. Broader loader formats and real filesystem provider held.

FixtureState is local non-Clone authority holder containing generation:u64 and previous complete fixed report values, selected basis restricted CFG0BudgetR1. Initial state from explicit valid synthetic CFG0 inspection and chosen fixture generation. It is not actual ConfigEpoch, cannot enter runtime profile or grant. Copy previous report only as inert historical data. Plan(exact borrowed current generation and fixed previous report, privately examined immutable source bytes and other typed layers) -> Plan containing exact predecessor state identity by generation AND previous scalar report, new complete report; no effects. Candidate plan is owned non-copy/non-clone, private fields; no serialization, caller cannot forge it. Apply(&mut FixtureState, moved Plan) compares exact predecessor generation and report, increments generation via checked_add(1), then replaces fixed report and returns copied report/generation. On mismatch or overflow, no mutation; cleanup just scalars. Host exclusivity through &mut local state and no callbacks; no concurrent CAS, durable record, external delivery or ambiguous effect. Two equal-valued plans from same state compete sequentially; first wins increments generation once, second rejects stale. To avoid alias across separate fixture-state instances with equal values, Plan privately borrows an opaque fixture-instance lifetime marker (unique local bound token by provenance, not scalar contents) from constructor and apply operates on that same borrowed fixture instance. Use an existing local stack-owned nonzero-sized Marker fixture object (one private u8 field), private state constructor takes &'a mut Marker and consumes that exclusive borrow into a shared &'a Marker retained by non-clone State. The private Plan copies this same &'a Marker, not a reference to the mutable State (so &mut State remains available for Apply). Two concurrently live State instances cannot be constructed from same Marker because constructor needs exclusive borrow; no constructor accepts shared marker, and State does not expose it. Compare retained shared references via safe core::ptr::eq (not numeric addresses, serialized identities, or real persistent IDs). Distinct nonzero-sized simultaneously borrowed markers remain distinguishable; address reuse after all borrows end cannot reauthorize an old still-live Plan. No external callback, shared mutable object or heap allocation. No actual live snapshot generation could be forged by these values. All synchronous local; actual owner-mediated reload published via current authority still a separate held profile. No code or provider.


 Proposed isolated default-off cfg1-fixture-transition feature. Exact selected existing source roles: loader.rs, reload.rs, lib.rs, config.rs, defaults.rs, validation.rs. Exact dependency graph: zero normal/dev/build dependencies. No extra targets, new paths, external packages, codegen or implicit default/all-features union. Existing native x86_64-unknown-linux-gnu host/target, edition2021 resolver2 and proposed Rust/Cargo 1.97.1 basis; actual toolchain/source/manifest/lock/unit graph/P-SAFE and same-source tests NotRun. This documents a candidate scope only; no existing scope or build activation changed. This selected feature includes the already approved cfg0-budget-inspect feature and its four exact roles, plus loader/reload only; original CFG0-alone graph and its scope remain unchanged.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../../crates/samueldb-config/Cargo.toml.contract.md) · [01-profiles-and-defaults.md](../01-profiles-and-defaults.md) · [367-r054-config-and-readiness-contract.md](../367-r054-config-and-readiness-contract.md) · [loader.contract.md](../../../crates/samueldb-config/src/loader.contract.md) · [reload.contract.md](../../../crates/samueldb-config/src/reload.contract.md) · [lib.contract.md](../../../crates/samueldb-config/src/lib.contract.md) · [config.contract.md](../../../crates/samueldb-config/src/config.contract.md) · [defaults.contract.md](../../../crates/samueldb-config/src/defaults.contract.md) · [validation.contract.md](../../../crates/samueldb-config/src/validation.contract.md).

**REQ-E956C6EA98A4FF049751-R195-01.** Exact CFG1-FIXTURE-TRANSITION selected boundary MUST preserve its typed result authority and scope-defined validation, ordering and refusals without importing live capability.

**TEST-E956C6EA98A4FF049751-R195-01 (NotRun; verifies REQ-E956C6EA98A4FF049751-R195-01).** CFG1-OWNER: complete zero-pair text parse to exact zero report, stage plan against gen7, apply once to8, reject second equal predecessor plan; foreign marker rejects. CFG0-only unchanged. NotRun.

**Design handoff disposition:** CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
