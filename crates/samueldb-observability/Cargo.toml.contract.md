---
document_id: "SDB-DOC-B64D79F68310D05777B6"
title: "Build contract: crates/samueldb-observability/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-observability/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-observability/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-observability/Cargo.toml"
parent_contract: "docs/implementation/crates/observability.md"
parent_basis: "owner crate"
dependencies: ["core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-B64D79F68310D05777B6-074848E0F6","REQ-B64D79F68310D05777B6-2649C12C29","REQ-B64D79F68310D05777B6-39988937F7","REQ-B64D79F68310D05777B6-BBFC16FDE3","REQ-B64D79F68310D05777B6-8BDBFFB283","REQ-B64D79F68310D05777B6-5831A23246","REQ-B64D79F68310D05777B6-FA19F47C71","REQ-B64D79F68310D05777B6-R154-01","REQ-B64D79F68310D05777B6-R154-02","REQ-B64D79F68310D05777B6-R195-01","REQ-B64D79F68310D05777B6-R196-01","REQ-B64D79F68310D05777B6-R197-01"]
test_ids: ["TEST-B64D79F68310D05777B6-9A8163E88B","TEST-B64D79F68310D05777B6-R154-01","TEST-B64D79F68310D05777B6-R154-02","TEST-B64D79F68310D05777B6-R195-01","TEST-B64D79F68310D05777B6-R196-01","TEST-B64D79F68310D05777B6-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "82ce22cf254c11e9bb48c794ea988504429eab50d5954253d03b63780a00f66e"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c9e9fa7eda31fb5d602bbaee44043afe9c4b85d568fcf8c8041b57bfbeb8f1d7"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-B64D79F68310D05777B6-074848E0F6","REQ-B64D79F68310D05777B6-2649C12C29"],"requirements":["REQ-B64D79F68310D05777B6-39988937F7","REQ-B64D79F68310D05777B6-BBFC16FDE3"],"dependency":["REQ-B64D79F68310D05777B6-074848E0F6","REQ-B64D79F68310D05777B6-2649C12C29"],"failure":["REQ-B64D79F68310D05777B6-5831A23246","REQ-B64D79F68310D05777B6-FA19F47C71"],"verification":["TEST-B64D79F68310D05777B6-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-B64D79F68310D05777B6-R154-01","test":"TEST-B64D79F68310D05777B6-R154-01","status":"NotRun"},{"requirement":"REQ-B64D79F68310D05777B6-R154-02","test":"TEST-B64D79F68310D05777B6-R154-02","status":"NotRun"},{"requirement":"REQ-B64D79F68310D05777B6-R195-01","test":"TEST-B64D79F68310D05777B6-R195-01","status":"NotRun"},{"requirement":"REQ-B64D79F68310D05777B6-R196-01","test":"TEST-B64D79F68310D05777B6-R196-01","status":"NotRun"},{"requirement":"REQ-B64D79F68310D05777B6-R197-01","test":"TEST-B64D79F68310D05777B6-R197-01","status":"NotRun"}]
r195_review: {"disposition":"OBS0-SCALAR scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"New verification-only unit composition proposal; separate approval pending","remaining_gate":"Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun."}
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"Owner approval of exact isolated REC-SLO-F1 local reducer and verification source. Real P010 accelerator/device parity, P019 signed/authenticated time-to-cut restore, actual P020 observer-clock/availability/SLO deployment qualification remain independent; Rust NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-observability/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-observability`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/observability.md) governs implementation. The planned crate role is: Bound cardinality and redact typed telemetry/events. No raw values or secrets become metric labels.

Public boundary: TraceId,RedactionPolicy,MetricKey,DiagnosticSnapshot.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-query` or transfer that owner’s authority into `samueldb-observability`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed observability activation record + pinned workspace policy
   ↓
crates/samueldb-observability/Cargo.toml
   ↓
locked resolved package units + observability crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-observability`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-observability` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-OBSERVABILITY-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-OBSERVABILITY-02: inject a direct normal dependency on `samueldb-query`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-OBSERVABILITY-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Bound cardinality and redact typed telemetry/events. No raw values or secrets become metric labels. All runtime and Cargo execution remain NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L1: Ownership | Review section |
| Does not own | L7: Does not own | Review section |
| Requirements | L11: Invariants | Review section |
| Invariants | L11: Invariants | Review section |
| Dependencies | L3: literal candidate | Review context |
| Data model | L3: literal candidate | Review context |
| Interfaces | L27: literal candidate | Review context |
| Behaviour | L51: literal candidate | Review context |
| Integration | L17: Integration | Review section |
| Concurrency | L35: literal candidate | Review context |
| Scalability | L29: Scalability | Review section |
| Determinism | L33: Determinism | Review section |
| Resource safety | L37: Resource safety | Review section |
| Security | L39: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L45: Serialization | Review section |
| Compatibility | L9: literal candidate | Review context |
| Observability | L3: literal candidate | Review context |
| Testing | L49: Testing | Review section |
| Acceptance criteria | L39: literal candidate | Review context |
| Traceability | L37: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-B64D79F68310D05777B6-074848E0F6 | 1 | requirement_group |
| REQ-B64D79F68310D05777B6-2649C12C29 | 7 | requirement_group |
| REQ-B64D79F68310D05777B6-39988937F7 | 11 | requirement_group |
| REQ-B64D79F68310D05777B6-BBFC16FDE3 | 17 | requirement_group |
| REQ-B64D79F68310D05777B6-8BDBFFB283 | 37 | requirement_group |
| REQ-B64D79F68310D05777B6-5831A23246 | 41 | requirement_group |
| REQ-B64D79F68310D05777B6-FA19F47C71 | 45 | requirement_group |
| TEST-B64D79F68310D05777B6-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/observability.md](../../docs/implementation/crates/observability.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-observability/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-observability`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/observability.md) governs implementation. The planned crate role is: Bound cardinality and redact typed telemetry/events. No raw values or secrets b […]; existing IDs REQ-B64D79F68310D05777B6-074848E0F6, REQ-B64D79F68310D05777B6-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-resource`, `samueldb-error`.; existing IDs REQ-B64D79F68310D05777B6-39988937F7, REQ-B64D79F68310D05777B6-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-observability/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-observability`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/observability.md) governs implementation. The planned crate role is: Bound cardinality and redact typed telemetry/events. No raw values or secrets b […]; existing IDs REQ-B64D79F68310D05777B6-074848E0F6, REQ-B64D79F68310D05777B6-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-observability` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-B64D79F68310D05777B6-5831A23246, REQ-B64D79F68310D05777B6-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-OBSERVABILITY-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-OBSERVABILITY-02: inject a direct normal dependency on `samueldb-query`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-OBSERVABILITY-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidat […]; existing IDs TEST-B64D79F68310D05777B6-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-B64D79F68310D05777B6-39988937F7, REQ-B64D79F68310D05777B6-BBFC16FDE3 and existing verification identifiers TEST-B64D79F68310D05777B6-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed package and activated target graph → admitted resolved units. Design boundary, not a verified Rust API.

Controlling and related design paths: [observability.md](../../docs/implementation/crates/observability.md) · [11-backup-migration-ops.md](../../docs/implementation/11-backup-migration-ops.md) · [15-adaptive-governance-and-integrity.md](../../docs/implementation/15-adaptive-governance-and-integrity.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired acceptance

**REQ-B64D79F68310D05777B6-R154-01.** MUST enforce core/resource/error direct internal package ceiling for selected normal/dev/build target

**TEST-B64D79F68310D05777B6-R154-01 (NotRun; verifies REQ-B64D79F68310D05777B6-R154-01).** A test dependency imports transaction internals while normal graph has allowed edges; block selected target. (NotRun).

**REQ-B64D79F68310D05777B6-R154-02.** MUST keep export and unsafe linked artifacts out of unqualified build

**TEST-B64D79F68310D05777B6-R154-02 (NotRun; verifies REQ-B64D79F68310D05777B6-R154-02).** Resolve safe default package, no export provider activated; adding native unsafe collector link must block selected profile qualification. (NotRun).

### Applicability and remaining decisions

Manifest planning only. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

Proposed isolated default-off obs0-scalar feature. Exact selected existing source roles: metrics.rs, redaction.rs, diagnostics.rs, health.rs, logging.rs, tracing.rs, lib.rs. Exact dependency graph: zero normal/dev/build dependencies. No extra targets, new paths, external packages, codegen or implicit default/all-features union. Existing native x86_64-unknown-linux-gnu host/target, edition2021 resolver2 and proposed Rust/Cargo 1.97.1 basis; actual toolchain/source/manifest/lock/unit graph/P-SAFE and same-source tests NotRun. This documents a candidate scope only; no existing scope or build activation changed.

Controlling design references: [observability.md](../../docs/implementation/crates/observability.md) · [298-p070-observability-redaction-and-counters.md](../../docs/implementation/298-p070-observability-redaction-and-counters.md) · [310-client-stream-and-telemetry-reconciliation.md](../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [metrics.contract.md](src/metrics.contract.md) · [redaction.contract.md](src/redaction.contract.md) · [diagnostics.contract.md](src/diagnostics.contract.md) · [health.contract.md](src/health.contract.md) · [logging.contract.md](src/logging.contract.md) · [tracing.contract.md](src/tracing.contract.md) · [lib.contract.md](src/lib.contract.md).

**REQ-B64D79F68310D05777B6-R195-01.** Exact OBS0-SCALAR build candidate MUST select its listed source positions and declared graph independently, not implicitly import existing default or runtime roles.

**TEST-B64D79F68310D05777B6-R195-01 (NotRun; verifies REQ-B64D79F68310D05777B6-R195-01).** SCALAR-GRAPH: exact seven roles and zero deps; reject a hypothetical platform/clock/collector dependency even if terminal counter fixture agrees. NotRun.

**Design handoff disposition:** OBS0-SCALAR scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

New independent private unit source inclusion records, no new Cargo target or dependency; exact owner graph for each previously approved selected semantic feature as in this manifest is preserved in ordinary builds. Each explicit selected unit profile adds only named existing private child test source and retains original inline test fixtures. obs0-scalar: tests/integration/operational_interfaces.rs from crates/samueldb-observability/src/lib.rs. Never select unrelated features, duplicate same path as separate integration target, or create public export. Actual source/compiler path/cfg role inventory remains separate.

Controlling design references: [observability.md](../../docs/implementation/crates/observability.md) · [lib.contract.md](src/lib.contract.md) · [operational_interfaces.contract.md](../../tests/integration/operational_interfaces.contract.md).

**REQ-B64D79F68310D05777B6-R196-01.** crates/samueldb-observability/Cargo.toml.contract.md MUST compare exact selected owner unit graph plus the named private child paths, with no normal reachability or new target/edge.

**TEST-B64D79F68310D05777B6-R196-01 (NotRun; verifies REQ-B64D79F68310D05777B6-R196-01).** NotRun: select crates/samueldb-observability's original ordinary graph for each named selector in the above attachment register; unit-only source(s) tests/integration/operational_interfaces.rs appear only as child module(s) of crates/samueldb-observability/src/lib.rs. Add tests/integration/operational_interfaces.rs as a separate external integration target in that same selector and reject duplicate inclusion before running the fixture.

**Design handoff disposition:** New verification-only unit composition proposal; separate approval pending.

**Remaining gate:** Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

REC-SLO-F1 manifest contract. The selected three-source library has zero dependency edges and no OBS0-SCALAR selector combination.

REC-SLO-F1, default-off rec-slo-f1 selector, independent of OBS0-SCALAR. Exact existing Observability lib.rs,metrics.rs,tracing.rs only; zero normal/dev/build/external/proc-macro edges, existing native x86_64-unknown-linux-gnu edition2021/Rust1.97.1/resolver2 library, no extra target. Pure synthetic fixture timing evidence, no clock acquisition, provider, real fault injection, restore, actual hardware comparison or service guarantee. Caller owns complete immutable admitted slices and preheld fixed output/checked work; no dynamic allocation or hidden grant. Every record binds same exact fixture drill/authority/source/clock-incarnation (opaque fixture IDs), same explicit monotonic tick unit, expected ordered independent ack and service observation rosters, fault onset F, completed verified clock continuity through observed horizon H, configured stability duration W≥1 and RPO/RTO threshold ticks. Actual record observations are separately supplied synthetic evidence; reducer validates identities/coverage/timestamps, does not authenticate or invent them. Validate requested scope/edition/current stop before bounded inspection; checked read/work budget includes each slot and exact identity comparison. No negative elapsed time, no overflow or wrap (u64 ticks are finite synthetic clock coordinate, not temporal semantic cap). Comparison of independently listed expected ack IDs and actual observed restored membership by exact IDs; duplicate expected IDs invalid, exact identical replay no-op only with complete original same-epoch body, conflicting duplicate invalid. Acknowledgment timestamp in same clock ≤F. Missing restored status must be independently proved absent under complete sealed restored inventory, not omission from incomplete scan. For complete confirmed ledger and inventory, lost count = number of expected acknowledged operations proved absent (including interior holes); RPO = F minus earliest lost timestamp, or zero if no lost acknowledgments. Return separate per-objective states Measured(count,elapsed) or Unmeasurable; incomplete/foreign/malformed evidence cannot yield numeric success. Do not derive real recovery authority.

RTO uses complete expected contiguous observation schedule of exact non-overlapping half-open time intervals [start,end), F≤start<end≤H, monotonic one clock. Each independently supplied synthetic interval class Healthy only when authorized read AND authorized write successful with same required guarantees throughout that entire interval; Failed or Unknown otherwise, no interpolation from point probes or process restart. A fully proved first complete healthy run of consecutive intervals starting at S≥F and spanning at least W ticks from S yields RTO=S−F; any Failed interval breaks streak. Unknown/missing/gap or foreign monitor evidence prevents certifying first RTO; if an earlier unknown could conceal qualifying run, do not select later measured time—return Unmeasurable. Complete evidence without qualifying run before registered horizon can establish no measured recovery; separate confirmed threshold breach iff continuous complete known evidence rules out a qualifying start by deadline and coverage through deadline+W (checked add, no wrap). Exact interval roster and terminal end prove complete observation; no deadline conclusion from incomplete future observations. Threshold status for measured RTO/RPO compare exact elapsed against configured thresholds (equal within; greater breach). RPO independent of RTO evidence and vice versa; report measured/unknown/breach per objective, never omitted from enrolled population. Return one fixed local report after complete permitted inspection and checked elapsed arithmetic; no raw application payload, real observer IDs or service receipt.

One private cfg(test)-only child of crates/samueldb-observability/src/lib.rs under exact default-off rec-slo-f1 selected native library/unit invocation, relative path ../../../tests/integration/hardware_recovery.rs resolves to original tests/integration/hardware_recovery.rs. Preserve inline fixtures. No separate Cargo target, dependency or source relocation; no ordinary module or public reexport; verify future compiler unit graph and exact private path. Only same selected semantic role allowed, not feature-union; actual compile and Rust test NotRun.

Controlling design references: [observability.md](../../docs/implementation/crates/observability.md) · [270-p020-recovery-slo-measurement.md](../../docs/implementation/270-p020-recovery-slo-measurement.md) · [Cargo.toml.contract.md](Cargo.toml.contract.md) · [metrics.contract.md](src/metrics.contract.md) · [tracing.contract.md](src/tracing.contract.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [hardware_recovery.contract.md](../../tests/integration/hardware_recovery.contract.md).

**REQ-B64D79F68310D05777B6-R197-01.** REC-SLO-F1 manifest MUST implement its exact local role without reconstructing unavailable recovery authority. REC-SLO-F1 unit graph MUST attach exact hardware-recovery synthetic evidence test only under its selected private target.

**TEST-B64D79F68310D05777B6-R197-01 (NotRun; verifies REQ-B64D79F68310D05777B6-R197-01).** RS-G01 exact 3 roles, zero edges, reject activated OBS0-SCALAR or unrelated module. Rust NotRun. RS-A01 exact private test path under rec-slo-f1 and absent ordinary/OBS0-SCALAR build; Rust NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** Owner approval of exact isolated REC-SLO-F1 local reducer and verification source. Real P010 accelerator/device parity, P019 signed/authenticated time-to-cut restore, actual P020 observer-clock/availability/SLO deployment qualification remain independent; Rust NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered default-off package manifest

**REQ-B64D79F68310D05777B6-R235-01.** Concrete manifest selects only independently approved synthetic reference profiles (obs0-scalar, rec-slo-f1), default-off, inherited exact workspace package/lints, no auto-discovered executable, external integration target or build script; zero dependency edges. Existing gated source role and private unit attachments preserved. No native provider, live runtime or production authority.

**TEST-B64D79F68310D05777B6-R235-01 (NotRun in design; verifies REQ-B64D79F68310D05777B6-R235-01).** Check exact selected compiler role graph and dependency closure, neutral inert package and strict profile execution; separate actual local evidence.
