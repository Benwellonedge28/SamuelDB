---
document_id: "SDB-DOC-AA7D958442ACEE20DFD6"
title: "Build contract: crates/samueldb-adaptive/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-adaptive/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-adaptive/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-adaptive/Cargo.toml"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: ["query","storage-api","governance","observability","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-AA7D958442ACEE20DFD6-074848E0F6","REQ-AA7D958442ACEE20DFD6-2649C12C29","REQ-AA7D958442ACEE20DFD6-39988937F7","REQ-AA7D958442ACEE20DFD6-BBFC16FDE3","REQ-AA7D958442ACEE20DFD6-8BDBFFB283","REQ-AA7D958442ACEE20DFD6-5831A23246","REQ-AA7D958442ACEE20DFD6-FA19F47C71","REQ-AA7D958442ACEE20DFD6-R154-01","REQ-AA7D958442ACEE20DFD6-R154-02","REQ-AA7D958442ACEE20DFD6-R195-01","REQ-AA7D958442ACEE20DFD6-R196-01","REQ-AA7D958442ACEE20DFD6-R235-01"]
test_ids: ["TEST-AA7D958442ACEE20DFD6-9A8163E88B","TEST-AA7D958442ACEE20DFD6-R154-01","TEST-AA7D958442ACEE20DFD6-R154-02","TEST-AA7D958442ACEE20DFD6-R195-01","TEST-AA7D958442ACEE20DFD6-R196-01","TEST-AA7D958442ACEE20DFD6-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "8fdfcc459911938a2c326f7fd6190b2e522a04e014c793055b731cfee07e3cd2"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "90664df82bfc6f52a3fe3b2cbd6b7e76b135afe8aa79486d9503e06d2c1d9a41"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-AA7D958442ACEE20DFD6-074848E0F6","REQ-AA7D958442ACEE20DFD6-2649C12C29"],"requirements":["REQ-AA7D958442ACEE20DFD6-39988937F7","REQ-AA7D958442ACEE20DFD6-BBFC16FDE3"],"dependency":["REQ-AA7D958442ACEE20DFD6-074848E0F6","REQ-AA7D958442ACEE20DFD6-2649C12C29"],"failure":["REQ-AA7D958442ACEE20DFD6-5831A23246","REQ-AA7D958442ACEE20DFD6-FA19F47C71"],"verification":["TEST-AA7D958442ACEE20DFD6-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-AA7D958442ACEE20DFD6-R154-01","test":"TEST-AA7D958442ACEE20DFD6-R154-01","status":"NotRun"},{"requirement":"REQ-AA7D958442ACEE20DFD6-R154-02","test":"TEST-AA7D958442ACEE20DFD6-R154-02","status":"NotRun"},{"requirement":"REQ-AA7D958442ACEE20DFD6-R195-01","test":"TEST-AA7D958442ACEE20DFD6-R195-01","status":"NotRun"},{"requirement":"REQ-AA7D958442ACEE20DFD6-R196-01","test":"TEST-AA7D958442ACEE20DFD6-R196-01","status":"NotRun"},{"requirement":"REQ-AA7D958442ACEE20DFD6-R235-01","test":"TEST-AA7D958442ACEE20DFD6-R235-01","status":"NotRun"}]
r195_review: {"disposition":"D4 candidate bounded read-only advisory-local scope; owner approval pending","remaining_gate":"Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun."}
r196_review: {"disposition":"New verification-only unit composition proposal; separate approval pending","remaining_gate":"Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-adaptive/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-adaptive`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/adaptive.md) governs implementation. The planned crate role is: Recommend safe bounded reversible actions; actual authority delegated to catalog/transaction/scoped operator.

Public boundary: WorkloadWindow,Recommendation,CanaryPlan,RollbackMarker.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-transaction` or transfer that owner’s authority into `samueldb-adaptive`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-query`, `samueldb-storage-api`, `samueldb-governance`, `samueldb-observability`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed adaptive activation record + pinned workspace policy
   ↓
crates/samueldb-adaptive/Cargo.toml
   ↓
locked resolved package units + adaptive crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-adaptive`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-adaptive` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-ADAPTIVE-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-ADAPTIVE-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-ADAPTIVE-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Recommend safe bounded reversible actions; actual authority delegated to catalog/transaction/scoped operator. All runtime and Cargo execution remain NotRun.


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
| Data model | L15: literal candidate | Review context |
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
| Observability | L31: literal candidate | Review context |
| Testing | L49: Testing | Review section |
| Acceptance criteria | L39: literal candidate | Review context |
| Traceability | L37: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-AA7D958442ACEE20DFD6-074848E0F6 | 1 | requirement_group |
| REQ-AA7D958442ACEE20DFD6-2649C12C29 | 7 | requirement_group |
| REQ-AA7D958442ACEE20DFD6-39988937F7 | 11 | requirement_group |
| REQ-AA7D958442ACEE20DFD6-BBFC16FDE3 | 17 | requirement_group |
| REQ-AA7D958442ACEE20DFD6-8BDBFFB283 | 37 | requirement_group |
| REQ-AA7D958442ACEE20DFD6-5831A23246 | 41 | requirement_group |
| REQ-AA7D958442ACEE20DFD6-FA19F47C71 | 45 | requirement_group |
| TEST-AA7D958442ACEE20DFD6-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `query`, `storage-api`, `governance`, `observability`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-adaptive/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-adaptive`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/adaptive.md) governs implementation. The planned crate role is: Recommend safe bounded reversible actions; actual authority delegated to catalog/transaction/s […]; existing IDs REQ-AA7D958442ACEE20DFD6-074848E0F6, REQ-AA7D958442ACEE20DFD6-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-query`, `samueldb-storage-api`, `samueldb-governance`, `samueldb-observability`, `samueldb-resource`, `samueldb-error`.; existing IDs REQ-AA7D958442ACEE20DFD6-39988937F7, REQ-AA7D958442ACEE20DFD6-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-adaptive/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-adaptive`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/adaptive.md) governs implementation. The planned crate role is: Recommend safe bounded reversible actions; actual authority delegated to catalog/transaction/s […]; existing IDs REQ-AA7D958442ACEE20DFD6-074848E0F6, REQ-AA7D958442ACEE20DFD6-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-adaptive` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-AA7D958442ACEE20DFD6-5831A23246, REQ-AA7D958442ACEE20DFD6-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-ADAPTIVE-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-ADAPTIVE-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-ADAPTIVE-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an in […]; existing IDs TEST-AA7D958442ACEE20DFD6-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-AA7D958442ACEE20DFD6-39988937F7, REQ-AA7D958442ACEE20DFD6-BBFC16FDE3 and existing verification identifiers TEST-AA7D958442ACEE20DFD6-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed feature/target tuple and declared dependency graph → eligible resolved units. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../docs/implementation/15-adaptive-governance-and-integrity.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired acceptance

**REQ-AA7D958442ACEE20DFD6-R154-01.** MUST enforce query/storage-api/governance/observability/resource/error direct internal ceiling per activated target and kind

**TEST-AA7D958442ACEE20DFD6-R154-01 (NotRun; verifies REQ-AA7D958442ACEE20DFD6-R154-01).** Dev target imports concrete native store despite default graph clean; reject selected activation. (NotRun).

**REQ-AA7D958442ACEE20DFD6-R154-02.** MUST keep optional adaptive runtime and external provider activation independent from manifest selection

**TEST-AA7D958442ACEE20DFD6-R154-02 (NotRun; verifies REQ-AA7D958442ACEE20DFD6-R154-02).** Build with no advisory qualification; successful lock resolution alone must not start collectors or actuator, and unqualified unsafe build dependency blocks safety gate. (NotRun).

### Applicability and remaining decisions

Manifest declaration only, not runtime admission. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

**ADVISORY-LOCAL1** — first bounded read-only synthetic cohort advisory, proposed default-off selector adaptive-local1. Inputs are complete immutable synthetic evidence fixtures supplied through admitted local caller, not live telemetry, query, storage, governance, registry or authorization provider jobs. Exact scope witness = (fixture source identity, tenant/purpose, metric and unit identities, profile, catalog/policy/topology/meter epochs, window/owner generation); use full identity equality, not display names. Fixture proof is non-authorizing and never substitutes for actual live owner authority. All decision inputs include original current RequestGrant, admitted purpose/current policy snapshot and immutable expected evidence set. Authority/scope/profile/current grant and stop before private inspection, no authority lookup by identifier. Input IDs fixed 16-byte opaque fixture coordinates, generation/window ordinals checked u64 in this synthetic source (exhaustion refuses, no wrap or production identity assignment). Observed count/byte/time metric values u64 only in this local typed meter representation, no imposed business or logical data size cap; source can refuse if actual measurement exceeds representation. Aggregate counts and metric sums checked u128; for this x86_64 target finite input extent is native usize, convert to u64 after proof; product of two u64 fits u128. Signed differences use i128 when both u64; aggregate signed differences only when checked. For exact ratios use (u64 numerator,u64 positive denominator), compare cross products in u128; if terms require larger representation in this cell, return ResourceExhausted or unqualified measurement, never float/truncate. No Numeric edge. Intermediate work/allocations separately charged before use; immutable borrowed inputs, explicit fallible owned copies measured backing with original RetainedTicket and ChargedBuffer; no infallible allocating Clone. Deterministic serial order by predeclared ordinal or exact fixture identity comparison. Retire partial state and settle tickets before refund; final whole advisory result rechecks granted scope/stop, no hidden callback/effect. Private output disposition classes: incomplete evidence (not false), scoped denied/unsupported via existing G1vError semantics, qualified recommendation/measurement/eligibility, never activation. Public registry, persistence, durable episodes, signed receipt, actual trial execution or rollback outside. No external wire format or private data disclosure. Synthetic fixture only.

Exact selected software graph: existing Adaptive lib.rs + all 14 listed existing source roles anomaly, cache_advisor, compression_advisor, controllers, index_advisor, intelligence, observation, partition_advisor, policy, prediction, recommendation, rollback, storage_advisor, workload. Adaptive direct normal edges Resource and Error (both g1-v defaults off); Resource→Error; Error→none. No other allowed ceiling edge selected, dev/build/proc-macro/external none. Existing native x86_64-unknown-linux-gnu edition2021 lib target, private same-module unit fixtures, no new source path or actual manifest. Resource g1-v roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error g1-v roles diagnostic, error, error_category, error_code, error_context, lib, result; 15+8+7=30 exact roles. No live adapter, owner-action dispatch or consumer needed by this local design. Selector adaptive-local1 is proposed only, no actual manifest; default no active Adaptive feature, no selected live owner edge.

Controlling design references: [adaptive.md](../../docs/implementation/crates/adaptive.md) · [Cargo.toml.contract.md](Cargo.toml.contract.md) · [326-r048-adaptive-contract.md](../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../docs/implementation/401-r059-adaptive-implementation-handoff.md) · [reservation.contract.md](../samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../samueldb-error/src/error_code.contract.md) · [lib.contract.md](src/lib.contract.md).

**REQ-AA7D958442ACEE20DFD6-R195-01.** Adaptive selected graph MUST contain exact 15+8+7 source roles and direct normal edges only Resource/Error, not additional ceiling edges.

**TEST-AA7D958442ACEE20DFD6-R195-01 (NotRun; verifies REQ-AA7D958442ACEE20DFD6-R195-01).** Compare requested unit graph with actual future selected closure; inclusion of Query/Storage/Observability/Governance fails this cell, even if crate ceiling permits those later. Rust NotRun.

**Design handoff disposition:** D4 candidate bounded read-only advisory-local scope; owner approval pending.

**Remaining gate:** Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

New independent private unit source inclusion records, no new Cargo target or dependency; exact owner graph for each previously approved selected semantic feature as in this manifest is preserved in ordinary builds. Each explicit selected unit profile adds only named existing private child test source and retains original inline test fixtures. adaptive-local1: tests/integration/adaptive_shadow_and_rollback.rs from crates/samueldb-adaptive/src/lib.rs; adaptive-local1: tests/integration/forecast_explain_rebuild.rs from crates/samueldb-adaptive/src/prediction.rs; adaptive-local1: tests/integration/physical_adaptation.rs from crates/samueldb-adaptive/src/lib.rs; adaptive-local1: tests/integration/repartitioning_maintenance_and_signals.rs from crates/samueldb-adaptive/src/lib.rs. Never select unrelated features, duplicate same path as separate integration target, or create public export. Actual source/compiler path/cfg role inventory remains separate.

Controlling design references: [adaptive.md](../../docs/implementation/crates/adaptive.md) · [lib.contract.md](src/lib.contract.md) · [prediction.contract.md](src/prediction.contract.md) · [adaptive_shadow_and_rollback.contract.md](../../tests/integration/adaptive_shadow_and_rollback.contract.md) · [forecast_explain_rebuild.contract.md](../../tests/integration/forecast_explain_rebuild.contract.md) · [physical_adaptation.contract.md](../../tests/integration/physical_adaptation.contract.md) · [repartitioning_maintenance_and_signals.contract.md](../../tests/integration/repartitioning_maintenance_and_signals.contract.md).

**REQ-AA7D958442ACEE20DFD6-R196-01.** crates/samueldb-adaptive/Cargo.toml.contract.md MUST compare exact selected owner unit graph plus the named private child paths, with no normal reachability or new target/edge.

**TEST-AA7D958442ACEE20DFD6-R196-01 (NotRun; verifies REQ-AA7D958442ACEE20DFD6-R196-01).** NotRun: select crates/samueldb-adaptive's original ordinary graph for each named selector in the above attachment register; unit-only source(s) tests/integration/adaptive_shadow_and_rollback.rs, tests/integration/forecast_explain_rebuild.rs, tests/integration/physical_adaptation.rs, tests/integration/repartitioning_maintenance_and_signals.rs appear only as child module(s) of crates/samueldb-adaptive/src/lib.rs, crates/samueldb-adaptive/src/prediction.rs, crates/samueldb-adaptive/src/lib.rs, crates/samueldb-adaptive/src/lib.rs. Add tests/integration/adaptive_shadow_and_rollback.rs as a separate external integration target in that same selector and reject duplicate inclusion before running the fixture.

**Design handoff disposition:** New verification-only unit composition proposal; separate approval pending.

**Remaining gate:** Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Actual default-off adaptive crate manifest

**REQ-AA7D958442ACEE20DFD6-R235-01.** Integrate the exact prior selected source and approved feature/edge graph into the repository manifest, default features empty, no implicit all-features union or new activation. Select adaptive-local1 (exact Error and Resource owner edges); preserve root governance, exact edition/toolchain, no extra dev/build dependency or automatic target.

**TEST-AA7D958442ACEE20DFD6-R235-01 (NotRun; verifies REQ-AA7D958442ACEE20DFD6-R235-01).** Build/test selected actual crate from workspace with locked offline graph and strict Clippy; default-off remains inactive, no production release.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
