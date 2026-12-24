---
document_id: "SDB-DOC-4DCD15462091E48B88BC"
title: "Build contract: crates/samueldb-model/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-model/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-model/Cargo.toml"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: ["types","schema","catalog","core","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-4DCD15462091E48B88BC-074848E0F6","REQ-4DCD15462091E48B88BC-2649C12C29","REQ-4DCD15462091E48B88BC-39988937F7","REQ-4DCD15462091E48B88BC-BBFC16FDE3","REQ-4DCD15462091E48B88BC-8BDBFFB283","REQ-4DCD15462091E48B88BC-5831A23246","REQ-4DCD15462091E48B88BC-FA19F47C71","REQ-4DCD15462091E48B88BC-R153-01","REQ-4DCD15462091E48B88BC-R153-02","REQ-4DCD15462091E48B88BC-R160-01","REQ-4DCD15462091E48B88BC-R195-01","REQ-4DCD15462091E48B88BC-R196-01","REQ-4DCD15462091E48B88BC-R196-02","REQ-4DCD15462091E48B88BC-R223-01","REQ-4DCD15462091E48B88BC-R235-01"]
test_ids: ["TEST-4DCD15462091E48B88BC-9A8163E88B","TEST-4DCD15462091E48B88BC-R153-01","TEST-4DCD15462091E48B88BC-R153-02","TEST-4DCD15462091E48B88BC-R160-01","TEST-4DCD15462091E48B88BC-R195-01","TEST-4DCD15462091E48B88BC-R196-01","TEST-4DCD15462091E48B88BC-R196-02","TEST-4DCD15462091E48B88BC-R223-01","TEST-4DCD15462091E48B88BC-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "272498ec255ade0b557a1f5a09d81161306b0e5fcc7d81f28fa1018a55711bec"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "55632d48cfa02519d7da7275950df886783e8b2f83154fea3ada62f924ad5b40"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-4DCD15462091E48B88BC-074848E0F6","REQ-4DCD15462091E48B88BC-2649C12C29"],"requirements":["REQ-4DCD15462091E48B88BC-39988937F7","REQ-4DCD15462091E48B88BC-BBFC16FDE3"],"dependency":["REQ-4DCD15462091E48B88BC-074848E0F6","REQ-4DCD15462091E48B88BC-2649C12C29"],"failure":["REQ-4DCD15462091E48B88BC-5831A23246","REQ-4DCD15462091E48B88BC-FA19F47C71"],"verification":["TEST-4DCD15462091E48B88BC-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-4DCD15462091E48B88BC-R153-01","test":"TEST-4DCD15462091E48B88BC-R153-01","status":"NotRun"},{"requirement":"REQ-4DCD15462091E48B88BC-R153-02","test":"TEST-4DCD15462091E48B88BC-R153-02","status":"NotRun"},{"requirement":"REQ-4DCD15462091E48B88BC-R160-01","test":"TEST-4DCD15462091E48B88BC-R160-01","status":"NotRun"},{"requirement":"REQ-4DCD15462091E48B88BC-R195-01","test":"TEST-4DCD15462091E48B88BC-R195-01","status":"NotRun"},{"requirement":"REQ-4DCD15462091E48B88BC-R196-01","test":"TEST-4DCD15462091E48B88BC-R196-01","status":"NotRun"},{"requirement":"REQ-4DCD15462091E48B88BC-R196-02","test":"TEST-4DCD15462091E48B88BC-R196-02","status":"NotRun"},{"requirement":"REQ-4DCD15462091E48B88BC-R223-01","test":"TEST-4DCD15462091E48B88BC-R223-01","status":"NotRun"},{"requirement":"REQ-4DCD15462091E48B88BC-R235-01","test":"TEST-4DCD15462091E48B88BC-R235-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of exact MODEL-GRAPH1-path-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held. Explicit approval of exact MODEL-MEDIA1-range-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held. Explicit approval of exact MODEL-TEMP1-overlap-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held. Explicit approval of exact MODEL-COO1-lookup-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held. Explicit approval of exact MODEL-EVENT1-candidate-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
r196_review: {"disposition":"New verification-only unit composition proposal; separate approval pending","remaining_gate":"Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-model/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-model`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/model.md) governs implementation. The planned crate role is: Map representations to typed logical operations, not stores. Declare scope, lineage, model-specific constraints and unsupported cases.

Public boundary: ModelDescriptor,LogicalMutation,ModelOp,ModelPredicate.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-transaction` or transfer that owner’s authority into `samueldb-model`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-types`, `samueldb-schema`, `samueldb-catalog`, `samueldb-core`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed model activation record + pinned workspace policy
   ↓
crates/samueldb-model/Cargo.toml
   ↓
locked resolved package units + model crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-model`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-model` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-MODEL-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-MODEL-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-MODEL-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Map representations to typed logical operations, not stores. Declare scope, lineage, model-specific constraints and unsupported cases. All runtime and Cargo execution remain NotRun.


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
| Security | L3: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L45: Serialization | Review section |
| Compatibility | L3: literal candidate | Review context |
| Observability | L31: literal candidate | Review context |
| Testing | L49: Testing | Review section |
| Acceptance criteria | L39: literal candidate | Review context |
| Traceability | L37: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-4DCD15462091E48B88BC-074848E0F6 | 1 | requirement_group |
| REQ-4DCD15462091E48B88BC-2649C12C29 | 7 | requirement_group |
| REQ-4DCD15462091E48B88BC-39988937F7 | 11 | requirement_group |
| REQ-4DCD15462091E48B88BC-BBFC16FDE3 | 17 | requirement_group |
| REQ-4DCD15462091E48B88BC-8BDBFFB283 | 37 | requirement_group |
| REQ-4DCD15462091E48B88BC-5831A23246 | 41 | requirement_group |
| REQ-4DCD15462091E48B88BC-FA19F47C71 | 45 | requirement_group |
| TEST-4DCD15462091E48B88BC-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `types`, `schema`, `catalog`, `core`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-model/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-model`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/model.md) governs implementation. The planned crate role is: Map representations to typed logical operations, not stores. Declare scope, lineage, model-specific con […]; existing IDs REQ-4DCD15462091E48B88BC-074848E0F6, REQ-4DCD15462091E48B88BC-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-types`, `samueldb-schema`, `samueldb-catalog`, `samueldb-core`, `samueldb-error`.; existing IDs REQ-4DCD15462091E48B88BC-39988937F7, REQ-4DCD15462091E48B88BC-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-model/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-model`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/model.md) governs implementation. The planned crate role is: Map representations to typed logical operations, not stores. Declare scope, lineage, model-specific con […]; existing IDs REQ-4DCD15462091E48B88BC-074848E0F6, REQ-4DCD15462091E48B88BC-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-model` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-4DCD15462091E48B88BC-5831A23246, REQ-4DCD15462091E48B88BC-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-MODEL-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-MODEL-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-MODEL-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independent […]; existing IDs TEST-4DCD15462091E48B88BC-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-4DCD15462091E48B88BC-39988937F7, REQ-4DCD15462091E48B88BC-BBFC16FDE3 and existing verification identifiers TEST-4DCD15462091E48B88BC-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Model package declaration and reviewed selected build tuple → eligible resolved unit graph. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../docs/implementation/crates/model.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [lib.contract.md](src/lib.contract.md).

### Normative behaviour and paired acceptance

**REQ-4DCD15462091E48B88BC-R153-01.** MUST enforce types/schema/catalog/core/error direct-edge ceiling in normal/dev/build targets

**TEST-4DCD15462091E48B88BC-R153-01 (NotRun; verifies REQ-4DCD15462091E48B88BC-R153-01).** A dev harness imports samueldb-transaction directly despite allowed normal graph: reject selected target's activation. (NotRun).

**REQ-4DCD15462091E48B88BC-R153-02.** MUST verify safe Rust closure and not activate optional runtime by default feature

**TEST-4DCD15462091E48B88BC-R153-02 (NotRun; verifies REQ-4DCD15462091E48B88BC-R153-02).** Optional provider requires unqualified FFI build dependency; fail qualification rather than defaulting to another provider. (NotRun).

### Applicability and remaining decisions

Manifest planning only; source and lock evidence unavailable. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish model package declaration and reviewed selected build tuple under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: types, schema, catalog, core, error. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [model.md](../../docs/implementation/crates/model.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

model is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: types, schema, catalog, core, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Existing owner-specific G1-V direct edge roles remain unchanged; mode3 does not add a new direct edge here.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-4DCD15462091E48B88BC-R160-01.** MUST admit only the exact selected model edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-4DCD15462091E48B88BC-R160-01 (NotRun; verifies REQ-4DCD15462091E48B88BC-R160-01).** Proposed NotRun: add model→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 195 — Candidate design closure

MODEL-DOC1-path-pure: This is a positive in-process pure logical helper on fully supplied, caller-owned synthetic typed immutable material, not a qualified database/storage view. Inputs are exact compatible descriptor + values + admitted finite resource/work context; no device/network/provider/catalog discovery, mutation, receipt, tenant authentication or Query result release. Never claim authoritative live data from an inert fixture. Reserve/charge retained output and scratch before use; checked host conversions separate from semantic counts, fallible allocations and exact-owner numeric comparison only. No physical RSS promise or hardcoded semantic limit. On any invalid input, incompatible type/context, incomplete supplied extent or budget/cancel failure, discard private output and return shared typed error, no partial success; input remains unchanged. No serialized ABI or database layout introduced.

Use native supplied descriptor tree and immutable typed document tree, finite verified extent, distinct typed Member(Text) and Index(exact unsigned). Before traversing validate known descriptor route for each step and required field type; do not inspect runtime shape to discover unknown property. Caller synthetic fixture authorizes full supplied tree; real path permission binding remains outside. A present typed leaf Present(Value), nullable leaf explicit Null, allowed absent optional ancestor or in-range descriptor but out-of-range actual slot Missing; required field missing from present object, wrong actual type, nonnullable Null fail. For array compare exact index to checked length before usize conversion, no allocation for absent; terminal declared leaf type accompanies Null/Missing. No duplicate object fields in verified fixture; present object entry matching uses exact UTF-8, no normalization; budget worst-case linear lookup/search across supplied map member count. Complete traversal produces one typed state, no patch or query result.

 Exact default-off Model library subcell selects inherited G1-V 13 source roles plus document/document.rs, document/mod.rs, document/path.rs. Existing normal edge set types/schema/catalog/core/error only; unchanged qualified G1-V internal dependency profiles, no model→numeric/resource/provider/Query/Transaction edge. Numeric operations supplied by existing qualified caller/owner typed boundary; no arbitrary caller function claims authority. Standalone logical helper never enters EnginePort. No external/dev/build edge or new target. Other optional modules explicitly excluded.

MODEL-VEC1-l2-pure: This is a positive in-process pure logical helper on fully supplied, caller-owned synthetic typed immutable material, not a qualified database/storage view. Inputs are exact compatible descriptor + values + admitted finite resource/work context; no device/network/provider/catalog discovery, mutation, receipt, tenant authentication or Query result release. Never claim authoritative live data from an inert fixture. Reserve/charge retained output and scratch before use; checked host conversions separate from semantic counts, fallible allocations and exact-owner numeric comparison only. No physical RSS promise or hardcoded semantic limit. On any invalid input, incompatible type/context, incomplete supplied extent or budget/cancel failure, discard private output and return shared typed error, no partial success; input remains unchanged. No serialized ABI or database layout introduced.

Exact positive pair metric only, homogeneous Integer component domain narrow first cell. Two owned vectors share exact bound descriptor space/version, axis order, nonzero dimension, and each coordinate exact required Integer. Validate dimension/type and matching embedding provenance identity (not raw same length). Compute d=a[i]−b[i], t=d*d, total=canonical zero plus terms in coordinate order using existing qualified exact owner-backed arithmetic, checked work/limb resource. Return exact squared-L2 Integer score; no sqrt, mixed types/rounding, embedding generation/inference or candidate ranking. Require the exact existing typed operation seam from numeric owner, consumed via existing allowed interface; if unavailable stop rather than add direct Model→Numeric. No provider/cut or relevance claim.

 Exact default-off Model library subcell selects inherited G1-V 13 source roles plus embedding_space.rs, vector/embedding.rs, vector/metric.rs, vector/mod.rs, vector/vector.rs. Existing normal edge set types/schema/catalog/core/error only; unchanged qualified G1-V internal dependency profiles, no model→numeric/resource/provider/Query/Transaction edge. Numeric operations supplied by existing qualified caller/owner typed boundary; no arbitrary caller function claims authority. Standalone logical helper never enters EnginePort. No external/dev/build edge or new target. Other optional modules explicitly excluded.

MODEL-TENSOR1-shape-pure: This is a positive in-process pure logical helper on fully supplied, caller-owned synthetic typed immutable material, not a qualified database/storage view. Inputs are exact compatible descriptor + values + admitted finite resource/work context; no device/network/provider/catalog discovery, mutation, receipt, tenant authentication or Query result release. Never claim authoritative live data from an inert fixture. Reserve/charge retained output and scratch before use; checked host conversions separate from semantic counts, fallible allocations and exact-owner numeric comparison only. No physical RSS promise or hardcoded semantic limit. On any invalid input, incompatible type/context, incomplete supplied extent or budget/cancel failure, discard private output and return shared typed error, no partial success; input remains unchanged. No serialized ABI or database layout introduced.

Positive finite dense Integer tensor descriptor and rank-preserving slice helper. Validate rank and each axis extent exact nonnegative count, positive-rank slice requires 0<=a<=b<=L,s>0 on every axis. Per-axis selected count 0 when a=b else 1+floor((b−1−a)/s); validate all axes then if any zero cardinality zero before multiplying; rank-zero scalar descriptor alone cardinality one; rank-zero SDL slicing unavailable. For nonzero count check host index/byte product before allocation. Given complete supplied dense row-major typed Integer material, validate exact logical count and every component, enumerate selected coordinates last-axis-fastest via checked odometer, derive source ordinal by checked repeated multiply/add using original extents, output complete selected immutable values and shape. No hidden fill, broadcast, sparse expansion, measurement integration or provider. No source write.

 Exact default-off Model library subcell selects inherited G1-V 13 source roles plus tensor/dimension.rs, tensor/mod.rs, tensor/shape.rs, tensor/tensor.rs. Existing normal edge set types/schema/catalog/core/error only; unchanged qualified G1-V internal dependency profiles, no model→numeric/resource/provider/Query/Transaction edge. Numeric operations supplied by existing qualified caller/owner typed boundary; no arbitrary caller function claims authority. Standalone logical helper never enters EnginePort. No external/dev/build edge or new target. Other optional modules explicitly excluded.

MODEL-SP1-box-pure: This is a positive in-process pure logical helper on fully supplied, caller-owned synthetic typed immutable material, not a qualified database/storage view. Inputs are exact compatible descriptor + values + admitted finite resource/work context; no device/network/provider/catalog discovery, mutation, receipt, tenant authentication or Query result release. Never claim authoritative live data from an inert fixture. Reserve/charge retained output and scratch before use; checked host conversions separate from semantic counts, fallible allocations and exact-owner numeric comparison only. No physical RSS promise or hardcoded semantic limit. On any invalid input, incompatible type/context, incomplete supplied extent or budget/cancel failure, discard private output and return shared typed error, no partial success; input remains unchanged. No serialized ABI or database layout introduced.

Positive exact planar box predicates on supplied Point or Rectangle and exact query Rectangle, homogeneous Integer coordinates with identical declared space/version, axis order and unit context. Require strict min<max on each Rect axis. Point intersection/containment = xmin<=x<=xmax and ymin<=y<=ymax; rectangle intersects iff on both axes max(loA,loB)<=min(hiA,hiB), contained iff each stored bound within query bounds inclusive. No area, geography, transform, general topology, spatial joins or provider. Compare exact integers through qualified type comparator; no subtraction/float. Return Bool for qualified operands only; invalid/missing geometry or space mismatch is typed refusal not false.

 Exact default-off Model library subcell selects inherited G1-V 13 source roles plus spatial/coordinate.rs, spatial/geometry.rs, spatial/mod.rs. Existing normal edge set types/schema/catalog/core/error only; unchanged qualified G1-V internal dependency profiles, no model→numeric/resource/provider/Query/Transaction edge. Numeric operations supplied by existing qualified caller/owner typed boundary; no arbitrary caller function claims authority. Standalone logical helper never enters EnginePort. No external/dev/build edge or new target. Other optional modules explicitly excluded.

MODEL-TS1-window-pure: This is a positive in-process pure logical helper on fully supplied, caller-owned synthetic typed immutable material, not a qualified database/storage view. Inputs are exact compatible descriptor + values + admitted finite resource/work context; no device/network/provider/catalog discovery, mutation, receipt, tenant authentication or Query result release. Never claim authoritative live data from an inert fixture. Reserve/charge retained output and scratch before use; checked host conversions separate from semantic counts, fallible allocations and exact-owner numeric comparison only. No physical RSS promise or hardcoded semantic limit. On any invalid input, incompatible type/context, incomplete supplied extent or budget/cancel failure, discard private output and return shared typed error, no partial success; input remains unchanged. No serialized ABI or database layout introduced.

Positive exact immutable sample descriptor and event-time window membership in same versioned signed Integer tick axis. Preserve supplied opaque sample identity and recorded-evidence reference as inert input, not new event/authority. Validate type and explicit origin o, range [a,b), width w>0. For admitted tick t within range compute mathematical floor((t−o)/w) (adjust truncation quotient downward when negative remainder), raw lo=o+q*w, hi=lo+w, clipped [max(a,lo),min(b,hi)); exact arithmetic owner and bounded work. Membership by recorded visibility only when already supplied qualified synthetic fixture boolean; no authoritatively infer recording/time from local clocks. Two samples at identical tick remain distinct identities; output one typed bucket witness per selected sample or OutsideRange. No aggregation publication, clock/timezone conversion, stream/watermark or history assertion.

 Exact default-off Model library subcell selects inherited G1-V 13 source roles plus timeseries/mod.rs, timeseries/sample.rs, timeseries/timestamp.rs, timeseries/window.rs. Existing normal edge set types/schema/catalog/core/error only; unchanged qualified G1-V internal dependency profiles, no model→numeric/resource/provider/Query/Transaction edge. Numeric operations supplied by existing qualified caller/owner typed boundary; no arbitrary caller function claims authority. Standalone logical helper never enters EnginePort. No external/dev/build edge or new target. Other optional modules explicitly excluded.

Model manifest owns explicit per-family optional pure helper module set plus existing qualified G1-V roles and identical five normal edges. Separate selected graph is proof prerequisite; do not activate storage, Query or numeric dependency.

DOC1-path positive helper design remains held in this revision: existing G1-V Types graph excludes array, map and composite carriers. No inherited nested Value, private collection profile or duplicate model-local type authority may substitute. Resolve exact Types-owned nested interface, role graph and scope approval first.

Exact inherited Model normal closure from approved SDL-K1-local uses Types(9), Schema(8), Catalog(10), Core(11), Registry(7), Resource(8), Error(7), Numeric(13), total 73 inherited dependency roles; Model 13 prior roles plus selected positive family roles. Existing dependencies remain original g1-v branches, no provider/host/Testkit. Doc1 held as separately noted.

Existing G1-V native Model thirteen library roles and 73 exact transitive dependency roles from approved SDL-K1-local retained. Add only the selected Model source positions graph/node.rs, graph/edge.rs, graph/path.rs, graph/traversal.rs, graph/mod.rs under separate default-off model-graph1-path-pure selector. Model normal edges types/schema/catalog/core/error unchanged; original G1-V dependency profiles only, no new package, target, dev/build edge, direct numeric, Query/Transaction/provider/storage. No other optional model branch activated. Exact role list in scope register; actual resolved build NotRun.

Existing G1-V native Model thirteen library roles and 73 exact transitive dependency roles from approved SDL-K1-local retained. Add only the selected Model source positions media/asset.rs, media/revision.rs, media/selector.rs, media/mod.rs under separate default-off model-media1-range-pure selector. Model normal edges types/schema/catalog/core/error unchanged; original G1-V dependency profiles only, no new package, target, dev/build edge, direct numeric, Query/Transaction/provider/storage. No other optional model branch activated. Exact role list in scope register; actual resolved build NotRun.

Existing G1-V native Model thirteen library roles and 73 exact transitive dependency roles from approved SDL-K1-local retained. Add only the selected Model source positions temporal_relationship.rs under separate default-off model-temp1-overlap-pure selector. Model normal edges types/schema/catalog/core/error unchanged; original G1-V dependency profiles only, no new package, target, dev/build edge, direct numeric, Query/Transaction/provider/storage. No other optional model branch activated. Exact role list in scope register; actual resolved build NotRun.

Existing G1-V native Model thirteen library roles and 73 exact transitive dependency roles from approved SDL-K1-local retained. Add only the selected Model source positions tensor/dimension.rs, tensor/shape.rs, tensor/sparsity.rs, tensor/tensor.rs, tensor/mod.rs under separate default-off model-coo1-lookup-pure selector. Model normal edges types/schema/catalog/core/error unchanged; original G1-V dependency profiles only, no new package, target, dev/build edge, direct numeric, Query/Transaction/provider/storage. No other optional model branch activated. Exact role list in scope register; actual resolved build NotRun.

Existing G1-V native Model thirteen library roles and 73 exact transitive dependency roles from approved SDL-K1-local retained. Add only the selected Model source positions domain_event.rs, event/event.rs, event/event_metadata.rs, event/mod.rs, digital_twin.rs under separate default-off model-event1-candidate-pure selector. Model normal edges types/schema/catalog/core/error unchanged; original G1-V dependency profiles only, no new package, target, dev/build edge, direct numeric, Query/Transaction/provider/storage. No other optional model branch activated. Exact role list in scope register; actual resolved build NotRun.

Controlling design references: [model.md](../../docs/implementation/crates/model.md) · [137-sdl-d1-path-state-and-bounds.md](../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) · [document.contract.md](src/document/document.contract.md) · [mod.contract.md](src/document/mod.contract.md) · [path.contract.md](src/document/path.contract.md) · [133-sdl-v1-reference-scoring-and-ranking.md](../../docs/implementation/133-sdl-v1-reference-scoring-and-ranking.md) · [embedding_space.contract.md](src/embedding_space.contract.md) · [embedding.contract.md](src/vector/embedding.contract.md) · [metric.contract.md](src/vector/metric.contract.md) · [mod.contract.md](src/vector/mod.contract.md) · [vector.contract.md](src/vector/vector.contract.md) · [150-sdl-tensor1-coordinate-coverage-and-reduction.md](../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md) · [dimension.contract.md](src/tensor/dimension.contract.md) · [mod.contract.md](src/tensor/mod.contract.md) · [shape.contract.md](src/tensor/shape.contract.md) · [tensor.contract.md](src/tensor/tensor.contract.md) · [146-sdl-sp1-predicates-order-and-absence.md](../../docs/implementation/146-sdl-sp1-predicates-order-and-absence.md) · [coordinate.contract.md](src/spatial/coordinate.contract.md) · [geometry.contract.md](src/spatial/geometry.contract.md) · [mod.contract.md](src/spatial/mod.contract.md) · [142-sdl-ts1-buckets-and-exact-aggregates.md](../../docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates.md) · [mod.contract.md](src/timeseries/mod.contract.md) · [sample.contract.md](src/timeseries/sample.contract.md) · [timestamp.contract.md](src/timeseries/timestamp.contract.md) · [window.contract.md](src/timeseries/window.contract.md) · [218-p034-exact-multi-hop-paths.md](../../docs/implementation/218-p034-exact-multi-hop-paths.md) · [lib.contract.md](src/lib.contract.md) · [node.contract.md](src/graph/node.contract.md) · [edge.contract.md](src/graph/edge.contract.md) · [path.contract.md](src/graph/path.contract.md) · [traversal.contract.md](src/graph/traversal.contract.md) · [mod.contract.md](src/graph/mod.contract.md) · [121-sdl-g1-identity-and-policy.md](../../docs/implementation/121-sdl-g1-identity-and-policy.md) · [155-multimodal-selectors-and-derived-lineage.md](../../docs/implementation/155-multimodal-selectors-and-derived-lineage.md) · [asset.contract.md](src/media/asset.contract.md) · [revision.contract.md](src/media/revision.contract.md) · [selector.contract.md](src/media/selector.contract.md) · [mod.contract.md](src/media/mod.contract.md) · [153-multimodal-model-and-authority.md](../../docs/implementation/153-multimodal-model-and-authority.md) · [156-sdl-media1-authorized-asset-reads.md](../../docs/implementation/156-sdl-media1-authorized-asset-reads.md) · [31-temporal-and-measurement-contexts.md](../../docs/implementation/31-temporal-and-measurement-contexts.md) · [temporal_relationship.contract.md](src/temporal_relationship.contract.md) · [255-p039-coo-sparse-tensor.md](../../docs/implementation/255-p039-coo-sparse-tensor.md) · [sparsity.contract.md](src/tensor/sparsity.contract.md) · [45-event-sourcing-and-digital-twins.md](../../docs/implementation/45-event-sourcing-and-digital-twins.md) · [domain_event.contract.md](src/domain_event.contract.md) · [event.contract.md](src/event/event.contract.md) · [event_metadata.contract.md](src/event/event_metadata.contract.md) · [mod.contract.md](src/event/mod.contract.md) · [digital_twin.contract.md](src/digital_twin.contract.md).

**REQ-4DCD15462091E48B88BC-R195-01.** The isolated helper MUST accept the defined fully supplied compatible fixture and return the exact positive result without provider, hidden coercion or broader runtime authority. The isolated helper MUST accept the defined fully supplied compatible fixture and return the exact positive result without provider, hidden coercion or broader runtime authority. The isolated helper MUST accept the defined fully supplied compatible fixture and return the exact positive result without provider, hidden coercion or broader runtime authority. The isolated helper MUST accept the defined fully supplied compatible fixture and return the exact positive result without provider, hidden coercion or broader runtime authority. The isolated helper MUST accept the defined fully supplied compatible fixture and return the exact positive result without provider, hidden coercion or broader runtime authority. Manifest MUST admit only the exact MODEL-GRAPH1-path-pure selected roles and inherited unchanged owner dependency edges. Manifest MUST admit only the exact MODEL-MEDIA1-range-pure selected roles and inherited unchanged owner dependency edges. Manifest MUST admit only the exact MODEL-TEMP1-overlap-pure selected roles and inherited unchanged owner dependency edges. Manifest MUST admit only the exact MODEL-COO1-lookup-pure selected roles and inherited unchanged owner dependency edges. Manifest MUST admit only the exact MODEL-EVENT1-candidate-pure selected roles and inherited unchanged owner dependency edges.

**TEST-4DCD15462091E48B88BC-R195-01 (NotRun; verifies REQ-4DCD15462091E48B88BC-R195-01).** Verify each pure helper closure matches exact listed G1-V inherited roles plus respective family roles, no cross-family or unapproved direct numeric/storage/Query edge, no default feature activation. NotRun. Graph MODEL-GRAPH1-path-pure: remove one required family role or add provider/Query edge and compare exact selected inventory; refuse qualification even if fixture arithmetic agrees. Graph MODEL-MEDIA1-range-pure: remove one required family role or add provider/Query edge and compare exact selected inventory; refuse qualification even if fixture arithmetic agrees. Graph MODEL-TEMP1-overlap-pure: remove one required family role or add provider/Query edge and compare exact selected inventory; refuse qualification even if fixture arithmetic agrees. Graph MODEL-COO1-lookup-pure: remove one required family role or add provider/Query edge and compare exact selected inventory; refuse qualification even if fixture arithmetic agrees. Graph MODEL-EVENT1-candidate-pure: remove one required family role or add provider/Query edge and compare exact selected inventory; refuse qualification even if fixture arithmetic agrees.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature. Explicit approval of exact MODEL-GRAPH1-path-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held. Explicit approval of exact MODEL-MEDIA1-range-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held. Explicit approval of exact MODEL-TEMP1-overlap-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held. Explicit approval of exact MODEL-COO1-lookup-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held. Explicit approval of exact MODEL-EVENT1-candidate-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

MODEL-DOC1-path-pure: Select separate default-off model-doc1-path-pure native library branch only. Preserve existing exact qualified G1-V Model library 13 roles plus 73 transitive owner roles, add only document/document.rs, document/mod.rs, document/path.rs. Model normal edges types/schema/catalog/core/error unchanged. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

MODEL-DOC1-set-proposal: Select separate default-off model-doc1-set-proposal native library branch only. Preserve existing exact qualified G1-V Model library 13 roles plus 73 transitive owner roles, add only document/document.rs, document/mod.rs, document/path.rs, document/update.rs. Model normal edges types/schema/catalog/core/error unchanged. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

MODEL-MEDIA-LINEAGE1-fixture: Select separate default-off model-media-lineage1-fixture native library branch only. Preserve existing exact qualified G1-V Model library 13 roles plus 73 transitive owner roles, add only media/asset.rs, media/revision.rs, media/selector.rs, media/mod.rs, media/derivation.rs, media/extraction_result.rs, media/review.rs. Model normal edges types/schema/catalog/core/error unchanged. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

For DOC1 only select existing Types edge with separate doc1-typed feature (Types 12 selected source roles including array/map/composite, plus exact 46 inherited roles in coordinated DOC1-TYPED scope). Consume original immutable flat arena views; no baseline Value expansion or CV1, duplicate tree representation or new dependency. Model path uses same approved carrier and resource-owner custody; query fixture selects matching Model and Types branch.

Select separate default-off model-qdata1-histogram-pure Model library branch. Exact unchanged native Model G1-V 13+73 transitive source roles; add only interoperability.rs. Normal direct edges still types/schema/catalog/core/error; no direct numeric, new provider, transaction, external/build/dev or new target. Exact selected owner role inventory registered separately; actual build NotRun.

Select separate default-off model-sci1-observation-pure Model library branch. Exact unchanged native Model G1-V 13+73 transitive source roles; add only scientific/dataset.rs, scientific/measurement.rs, scientific/provenance.rs, scientific/mod.rs. Normal direct edges still types/schema/catalog/core/error; no direct numeric, new provider, transaction, external/build/dev or new target. Exact selected owner role inventory registered separately; actual build NotRun.

Select separate default-off model-sp-node1-split-proposal-pure Model library branch. Exact unchanged native Model G1-V 13+73 transitive source roles; add only spatial/topology.rs, spatial_topology.rs and prior approved MODEL-SP1-box-pure model helper roles. Normal direct edges still types/schema/catalog/core/error; no direct numeric, new provider, transaction, external/build/dev or new target. Exact selected owner role inventory registered separately; actual build NotRun.

Controlling design references: [model.md](../../docs/implementation/crates/model.md) · [137-sdl-d1-path-state-and-bounds.md](../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) · [document.contract.md](src/document/document.contract.md) · [mod.contract.md](src/document/mod.contract.md) · [path.contract.md](src/document/path.contract.md) · [types.md](../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../samueldb-types/Cargo.toml.contract.md) · [lib.contract.md](../samueldb-types/src/lib.contract.md) · [value.contract.md](../samueldb-types/src/value.contract.md) · [type_descriptor.contract.md](../samueldb-types/src/type_descriptor.contract.md) · [map.contract.md](../samueldb-types/src/map.contract.md) · [array.contract.md](../samueldb-types/src/array.contract.md) · [composite.contract.md](../samueldb-types/src/composite.contract.md) · [206-p032-exact-document-patch.md](../../docs/implementation/206-p032-exact-document-patch.md) · [update.contract.md](src/document/update.contract.md) · [160-extract1-result-envelope-and-coordinates.md](../../docs/implementation/160-extract1-result-envelope-and-coordinates.md) · [asset.contract.md](src/media/asset.contract.md) · [revision.contract.md](src/media/revision.contract.md) · [selector.contract.md](src/media/selector.contract.md) · [mod.contract.md](src/media/mod.contract.md) · [derivation.contract.md](src/media/derivation.contract.md) · [extraction_result.contract.md](src/media/extraction_result.contract.md) · [review.contract.md](src/media/review.contract.md) · [155-multimodal-selectors-and-derived-lineage.md](../../docs/implementation/155-multimodal-selectors-and-derived-lineage.md) · [301-p094-multimodal-review.md](../../docs/implementation/301-p094-multimodal-review.md) · [303-p096-quantum-data-descriptors.md](../../docs/implementation/303-p096-quantum-data-descriptors.md) · [lib.contract.md](src/lib.contract.md) · [interoperability.contract.md](src/interoperability.contract.md) · [302-p095-scientific-observations.md](../../docs/implementation/302-p095-scientific-observations.md) · [dataset.contract.md](src/scientific/dataset.contract.md) · [measurement.contract.md](src/scientific/measurement.contract.md) · [provenance.contract.md](src/scientific/provenance.contract.md) · [mod.contract.md](src/scientific/mod.contract.md) · [311-distributed-and-science-evidence-reconciliation.md](../../docs/implementation/311-distributed-and-science-evidence-reconciliation.md) · [238-p038-exact-planar-topology.md](../../docs/implementation/238-p038-exact-planar-topology.md) · [topology.contract.md](src/spatial/topology.contract.md) · [spatial_topology.contract.md](src/spatial_topology.contract.md) · [43-geospatial-topology-and-spatial-joins.md](../../docs/implementation/43-geospatial-topology-and-spatial-joins.md).

**REQ-4DCD15462091E48B88BC-R196-01.** Manifest selection MUST retain exact named MODEL-DOC1-path-pure source and normal edge graph without wider capability. Manifest selection MUST retain exact named MODEL-DOC1-set-proposal source and normal edge graph without wider capability. Manifest selection MUST retain exact named MODEL-MEDIA-LINEAGE1-fixture source and normal edge graph without wider capability. Selected MODEL-QDATA1-histogram-pure library MUST use only its declared exact source roles and inherited normal dependencies. Selected MODEL-SCI1-observation-pure library MUST use only its declared exact source roles and inherited normal dependencies. Selected MODEL-SP-NODE1-split-proposal-pure library MUST use only its declared exact source roles and inherited normal dependencies.

**TEST-4DCD15462091E48B88BC-R196-01 (NotRun; verifies REQ-4DCD15462091E48B88BC-R196-01).** Resolve only the proposed MODEL-DOC1-path-pure library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed MODEL-DOC1-set-proposal library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed MODEL-MEDIA-LINEAGE1-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve MODEL-QDATA1-histogram-pure exact role inventory; injected unlisted provider/owner edge or missing family role blocks qualification independent of math fixture. NotRun. Resolve MODEL-SCI1-observation-pure exact role inventory; injected unlisted provider/owner edge or missing family role blocks qualification independent of math fixture. NotRun. Resolve MODEL-SP-NODE1-split-proposal-pure exact role inventory; injected unlisted provider/owner edge or missing family role blocks qualification independent of math fixture. NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact MODEL-DOC1-path-pure typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact MODEL-DOC1-set-proposal typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact MODEL-MEDIA-LINEAGE1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Owner approval of exact MODEL-QDATA1-histogram-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded. Owner approval of exact MODEL-SCI1-observation-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded. Owner approval of exact MODEL-SP-NODE1-split-proposal-pure pure fixture contract and exact source closure. Runtime/live semantic authority excluded..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New independent private unit source inclusion records, no new Cargo target or dependency; exact owner graph for each previously approved selected semantic feature as in this manifest is preserved in ordinary builds. Each explicit selected unit profile adds only named existing private child test source and retains original inline test fixtures. model-graph1-path-pure: tests/integration/document_graph_authority.rs from crates/samueldb-model/src/graph/traversal.rs; model-media1-range-pure: tests/integration/multimodal_assets.rs from crates/samueldb-model/src/media/selector.rs; model-coo1-lookup-pure: tests/integration/sparse_views_and_ocr_exports.rs from crates/samueldb-model/src/tensor/sparsity.rs; model-sp1-box-pure: tests/integration/temporal_and_spatial_profiles.rs from crates/samueldb-model/src/spatial/geometry.rs. Never select unrelated features, duplicate same path as separate integration target, or create public export. Actual source/compiler path/cfg role inventory remains separate. Joint pending scope MODEL-MEDIA-LINEAGE1-fixture: exact cfg(test)-only tests/integration/media_extraction.rs child of crates/samueldb-model/src/media/extraction_result.rs under model-media-lineage1-fixture, no extra edge, target or ordinary source. Joint pending scope MODEL-MEDIA-LINEAGE1-fixture: exact cfg(test)-only tests/integration/multimodal_qualification.rs child of crates/samueldb-model/src/media/review.rs under model-media-lineage1-fixture, no extra edge, target or ordinary source. Joint pending scope MODEL-DOC1-set-proposal plus DOC1-TYPED: exact cfg(test)-only tests/integration/typed_document_patch.rs child of crates/samueldb-model/src/document/update.rs under model-doc1-set-proposal, no extra edge, target or ordinary source. Joint MODEL-SCI1-observation-pure / model-sci1-observation-pure verification-only proposal: private child tests/integration/scientific_descriptors.rs of crates/samueldb-model/src/scientific/dataset.rs cfg(test) only, no ordinary exposure or extra edges.

Controlling design references: [model.md](../../docs/implementation/crates/model.md) · [traversal.contract.md](src/graph/traversal.contract.md) · [selector.contract.md](src/media/selector.contract.md) · [sparsity.contract.md](src/tensor/sparsity.contract.md) · [geometry.contract.md](src/spatial/geometry.contract.md) · [document_graph_authority.contract.md](../../tests/integration/document_graph_authority.contract.md) · [multimodal_assets.contract.md](../../tests/integration/multimodal_assets.contract.md) · [sparse_views_and_ocr_exports.contract.md](../../tests/integration/sparse_views_and_ocr_exports.contract.md) · [temporal_and_spatial_profiles.contract.md](../../tests/integration/temporal_and_spatial_profiles.contract.md) · [media_extraction.contract.md](../../tests/integration/media_extraction.contract.md) · [extraction_result.contract.md](src/media/extraction_result.contract.md) · [multimodal_qualification.contract.md](../../tests/integration/multimodal_qualification.contract.md) · [review.contract.md](src/media/review.contract.md) · [typed_document_patch.contract.md](../../tests/integration/typed_document_patch.contract.md) · [update.contract.md](src/document/update.contract.md) · [scientific_descriptors.contract.md](../../tests/integration/scientific_descriptors.contract.md) · [dataset.contract.md](src/scientific/dataset.contract.md).

**REQ-4DCD15462091E48B88BC-R196-02.** crates/samueldb-model/Cargo.toml.contract.md MUST compare exact selected owner unit graph plus the named private child paths, with no normal reachability or new target/edge.

**TEST-4DCD15462091E48B88BC-R196-02 (NotRun; verifies REQ-4DCD15462091E48B88BC-R196-02).** NotRun: select crates/samueldb-model's original ordinary graph for each named selector in the above attachment register; unit-only source(s) tests/integration/document_graph_authority.rs, tests/integration/multimodal_assets.rs, tests/integration/sparse_views_and_ocr_exports.rs, tests/integration/temporal_and_spatial_profiles.rs appear only as child module(s) of crates/samueldb-model/src/graph/traversal.rs, crates/samueldb-model/src/media/selector.rs, crates/samueldb-model/src/tensor/sparsity.rs, crates/samueldb-model/src/spatial/geometry.rs. Add tests/integration/document_graph_authority.rs as a separate external integration target in that same selector and reject duplicate inclusion before running the fixture. Under joint model-media-lineage1-fixture selector also reject duplicate external target tests/integration/media_extraction.rs; only stated child in selected unit graph. Under joint model-media-lineage1-fixture selector also reject duplicate external target tests/integration/multimodal_qualification.rs; only stated child in selected unit graph. Under joint model-doc1-set-proposal selector also reject duplicate external target tests/integration/typed_document_patch.rs; only stated child in selected unit graph. For model-sci1-observation-pure also reject duplicate separate tests/integration/scientific_descriptors.rs target.

**Design handoff disposition:** New verification-only unit composition proposal; separate approval pending.

**Remaining gate:** Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-4DCD15462091E48B88BC-R223-01.** Select explicit default-off d1c-id1 using the existing R160 direct normal edge set, forwarding only d1c-id1 to each direct dependency. No new package edge, dev/build dependency, external/native linkage, or provider activation. G1-V selection unchanged.

**TEST-4DCD15462091E48B88BC-R223-01 (verifies REQ-4DCD15462091E48B88BC-R223-01).** Locked offline graph, default-off and both independently selected crate test and strict Clippy checks. Actual whole durable storage/provider conformance remains held. Actual integrated evidence is recorded separately.

## R235 integrated isolated Model fixture candidate

**REQ-4DCD15462091E48B88BC-R235-01.** Add only nine explicit default-off pure Model fixture selectors composed from inherited G1-V edges; select one cell only, reject mixed selectors and D1C with pure cells, no additional dependency or target/default activation. Maintain original exact Model normal edges and no live provider authority, durable claim or source mutation. Original contract and prior scope remain controlling.

**TEST-4DCD15462091E48B88BC-R235-01 (NotRun in documentary register; separate local evidence).** Exact selected ordinary graph; native Clippy/test, G1-V/D1C/default-off and mixed negatives. External owner supplies exact typed inputs and original Resource custody without Model dev/build edge. Unavailable source roles and private unit children remain separately held.


## Revision 236 — selected native fixture implementation

Select six independent default-off approved pure Model cells. DOC1 selects existing Types doc1-typed; VEC/TS/QDATA/SCI select approved model-exact-arithmetic through existing Types dependency. No provider or new dependency edge, no default or D1C union.

**REQ-R236-CARGO-TOML-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-CARGO-TOML-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.


## Revision 237 — exact selected native implementation handoff

Add exact default-off query-view1-delta-fixture using inherited g1-v graph only, exclusive with other pure Model cells. No new normal dependency.

**REQ-R237-CRATES-SAMUELDB-MODEL-CARGO-TOML-01.** Preserve the scoped owner obligation above, fail closed on mismatched supplied identity or graph, and do not promote fixture evidence to live authority.

**TEST-R237-CRATES-SAMUELDB-MODEL-CARGO-TOML-01 (NotRun pending independent release qualification).** Validate exact selected graph and real local scoped fixture output; verify incompatible selection or input refuses without authoritative result. Actual selected native execution evidence is tracked separately from design status.


## Revision 237 — approved fixture-only graph correction

Owner-approved minimal graph correction: explicit default-off model-fixture-verification optional direct Resource, Registry and Numeric G1-V fixture dependencies, no automatic dev-feature propagation; seven authorized semantic selectors only; branch guard refuses standalone, D1C or incompatible union. No production provider or factory.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.

## Rev261 — Isolated recovered private row Model feature

Default-off `private-staging-row-recovery-fixture` extends existing D1C-ID1 and forwards the correspondingly selected existing Core and Catalog internal owner edges. It explicitly activates the already declared optional Numeric edge with Numeric's D1C-ID1 only for exact typed Integer key comparison; Numeric remains sole arithmetic/order owner. No new direct dependency declaration, no reverse edge to Transaction/StorageAPI/Checkpoint/WAL, no ordinary Model provider, no default activation or union with pure G1-V semantic profiles. Existing ordinary/default profiles unchanged.
