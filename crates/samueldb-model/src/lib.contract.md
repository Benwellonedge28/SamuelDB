---
document_id: "SDB-DOC-7E8EF17E90B4BBD77C1E"
title: "Rust contract: crates/samueldb-model/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 160
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/lib.contract.md"
implementation_path: "crates/samueldb-model/src/lib.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7E8EF17E90B4BBD77C1E-813FFB0E44","REQ-7E8EF17E90B4BBD77C1E-6D2BA34116","REQ-7E8EF17E90B4BBD77C1E-R153-01","REQ-7E8EF17E90B4BBD77C1E-R153-02","REQ-7E8EF17E90B4BBD77C1E-R158-01"]
test_ids: ["TEST-7E8EF17E90B4BBD77C1E-A2E94225D0","TEST-7E8EF17E90B4BBD77C1E-55116AEEF9","TEST-7E8EF17E90B4BBD77C1E-83E15902D6","TEST-7E8EF17E90B4BBD77C1E-R153-01","TEST-7E8EF17E90B4BBD77C1E-R153-02","TEST-7E8EF17E90B4BBD77C1E-R158-01"]
referenced_requirement_ids: ["F15","F16","F38","F39"]
prior_document_sha256: "6439bb5d04d9beb92c7252424f0bce3da7413734f1ef5ab5bdef60462ca3f83f"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a2ce8313c55d9d85f967b82f10ca5a96b007043b5005f6fb5dfb726c2fa922f7"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-7E8EF17E90B4BBD77C1E-813FFB0E44","REQ-7E8EF17E90B4BBD77C1E-6D2BA34116"],"dependency":["TEST-7E8EF17E90B4BBD77C1E-83E15902D6"],"verification":["TEST-7E8EF17E90B4BBD77C1E-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-7E8EF17E90B4BBD77C1E-R153-01","test":"TEST-7E8EF17E90B4BBD77C1E-R153-01","status":"NotRun"},{"requirement":"REQ-7E8EF17E90B4BBD77C1E-R153-02","test":"TEST-7E8EF17E90B4BBD77C1E-R153-02","status":"NotRun"},{"requirement":"REQ-7E8EF17E90B4BBD77C1E-R158-01","test":"TEST-7E8EF17E90B4BBD77C1E-R158-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-model/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/lib.rs` · **Owner:** [model authority](../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../docs/implementation/features/F15.md), [F16](../../../docs/implementation/features/F16.md), [F38](../../../docs/implementation/features/F38.md), [F39](../../../docs/implementation/features/F39.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for model; bind declared sibling modules (adapter, digital_twin, document, domain_event, embedding_space, event, graph, interoperability, key_value, model and other declared peers), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

The model crate exports logical values and scoped descriptors, not an alternate transaction authority or application-specific consumer. Loading the façade starts no sessions, workers, network or inference. Missing profile capabilities are reported explicitly with typed refusal; do not silently substitute a narrow representation for richer declared types.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

SelectModelPort takes admitted profile, scoped object kind and requested operation class. Keep descriptor inspection, typed read and effect proposal at distinct boundaries; importing the façade does not open connections or load providers. Return only the eligible owned port, with no publicly forgeable alternate authority. Fixture a relational reader can inspect an authorized base schema but cannot open a graph or document-write port merely by importing the all-model façade.

## Paired interface R093 · N03

[Integration rule N03](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n03) · [Counterpart](../../../crates/samueldb-model/src/timeseries/mod.contract.md).

N03 → crates/samueldb-model/src/timeseries/mod.contract.md. SelectBoundSeriesModel takes already authorized logical model identity, explicit timeseries operation profile and descriptor generation. Resolve exact model kind and port class without loading provider or deriving authority from a typed value. Fixture matching field names on a relation do not bind a series model; qualified series read returns only its scoped read port.

## Implementation acceptance R097-MODEL-07

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

From a minimal G1-V façade with qualified relational port only, open authorized relation R and return its scoped exact descriptor. Ask for graph read or a same-named remote data source under that handle: unsupported/denied before provider initialization, no widening or fallback. Verify no import-time provider activity, and only an authorized returned handle owns retention.

## End-to-end schedule R102-N03-2

[Implementation schedule N03](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n03) · [Step 1](../../../crates/samueldb-model/src/model_id.contract.md#end-to-end-schedule-r102-n03-1) · [Step 3](../../../crates/samueldb-model/src/graph/mod.contract.md#end-to-end-schedule-r102-n03-3). Documentary acceptance only; not executed.

N03 role 2/3 · Given exact N03 identity and explicitly qualified SDL-G1 profile, select nonmutating one-edge route bound to G/I/C. If profile disabled, a same-name relation or catalog metadata cannot route through fallback optimizer; reject before native worker/provider starts and release request basis. Qualified dispatch alone does not assert visibility of any edge.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R102-N03 record scoped nonmutating SDL-G1 dispatch with exact model identity G, store incarnation I and catalog cut C when enabled. Run separately with only admitted relational model sharing display name; dispatch expected Unsupported/Denied and zero graph worker/provider calls. Public re-export or compile presence alone does not qualify a route, and an unauthorized retained graph handle blocks the façade.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build the model façade over typed/catalog/schema/core/error boundaries already declared, selecting enabled logical model/profile only after context/operation qualification. Expose scoped operation values or descriptor views, never runtime provider readiness, writer publication or type registration authority. Unsupported model/profile is a clean refusal before backend work; module import does not instantiate graph/media/distributed capabilities.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A named qualified model façade may construct an inert authorized descriptor/view or logical proposal; compiled support or shape similarity alone cannot open runtime providers or commit authority. Unknown or disabled profile refuses before worker creation and releases private dispatch basis. Retry requires explicit qualified role and correct object context, not routing through a same-name or broader dependency that happened to be present.

## Master clause reconciliation R118 M09-074

[Pinned master clause M09-074](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L458-L458) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m09-074). Reviewed-partial; design only, runtime NotRun.

A cross-model mutation may stage related typed logical effects only if every participating model/constraint is eligible within the same selected transaction owner's scope and commit mechanism. A checked row alone plus opaque document carrier or unsupported operation is not evidence the whole set can be staged. An invalid member withholds entire atomic publish; never orchestrate independent commits and call paired receipts atomic, or assume G1-V/D1C first slices qualify every model.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later multi-model façade activations are independently qualified, not prerequisites for first G1-V's typed local path. Admit only selected registered model/profile and exact caller scope before dispatch; an imported façade or similarly shaped object grants no new provider/runtime. Exit requires scope and wrong-role refusal evidence for each named route under [08 model feature contracts](../../../docs/implementation/08-model-feature-contracts.md); do not hold volatile first-slice qualification on unavailable later routes.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

The planned model facade may compose types/schema/catalog/core/error for logical role/value binding; it must not instantiate storage, query, wire or transaction owners as private backend or add authority from re-exports. Expose only scoped logical operations to qualified caller, preserving owner's terminal decision. Unknown profile, wrong model identity or missing exact authorization stops dispatch before opening backend.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-MODEL-FACADE: build minimal eligible G1-V logical operations and route qualified typed relation R, while same-name graph G is unsupported without separate profile. Positively record admitted descriptor only and no import-time runtime/provider initiation. Negative control retains actual dispatch counters and no backend/work ownership or durable promise from facade syntax.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Model façade, authority and relational binding (R082) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L89: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-7E8EF17E90B4BBD77C1E-813FFB0E44 | 12 | requirement_group |
| REQ-7E8EF17E90B4BBD77C1E-6D2BA34116 | 17 | requirement_group |
| TEST-7E8EF17E90B4BBD77C1E-A2E94225D0 | 22 | evidence_group |
| TEST-7E8EF17E90B4BBD77C1E-55116AEEF9 | 55 | evidence_group |
| TEST-7E8EF17E90B4BBD77C1E-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: SelectModelPort takes admitted profile, scoped object kind and requested operation class. Keep descriptor inspection, typed read and effect proposal at distinct boundaries; importing the façade does not open connections or load providers. Return only the eligible owned port, with no publicly forgeable alternate authority. Fixture a relational reader can inspect an authorized base schema but cannot open a graph or document-write port merely by importing the all-model façade. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for model; bind declared sibling modules (adapter, digital_twin, document, domain_event, embedding_space, event, graph, interoperability, key_value, model and other declared peers), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-7E8EF17E90B4BBD77C1E-813FFB0E44, REQ-7E8EF17E90B4BBD77C1E-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: The planned model facade may compose types/schema/catalog/core/error for logical role/value binding; it must not instantiate storage, query, wire or transaction owners as private backend or add authority from re-exports. Expose only scoped logical operations to qualified caller, preserving owner's terminal decision. Unknown profile, wrong model identity or missing exact authorization stops dispatch before opening backend.; existing IDs TEST-7E8EF17E90B4BBD77C1E-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: A named qualified model façade may construct an inert authorized descriptor/view or logical proposal; compiled support or shape similarity alone cannot open runtime providers or commit authority. Unknown or disabled profile refuses before worker creation and releases private dispatch basis. Retry requires explicit qualified role and correct object context, not routing through a same-name or broader dependency that happened to be present. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: V134-MODEL-FACADE: build minimal eligible G1-V logical operations and route qualified typed relation R, while same-name graph G is unsupported without separate profile. Positively record admitted descriptor only and no import-time runtime/provider initiation. Negative control retains actual dispatch counters and no backend/work ownership or durable promise from facade syntax.; existing IDs TEST-7E8EF17E90B4BBD77C1E-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-7E8EF17E90B4BBD77C1E-813FFB0E44, REQ-7E8EF17E90B4BBD77C1E-6D2BA34116 and existing verification identifiers TEST-7E8EF17E90B4BBD77C1E-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Model crate façade exposes qualified registered logical routes. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../docs/implementation/crates/model.md) · [457-r126-complete-release-index-and-dependency-boundaries.md](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md) · [08-model-feature-contracts.md](../../../docs/implementation/08-model-feature-contracts.md) · [460-r129-module-dependency-and-authority-round-four.md](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md) · [mod.contract.md](timeseries/mod.contract.md) · [model_id.contract.md](model_id.contract.md).

### Normative behaviour and paired acceptance

**REQ-7E8EF17E90B4BBD77C1E-R153-01.** MUST not activate optional profiles by importing model

**TEST-7E8EF17E90B4BBD77C1E-R153-01 (NotRun; verifies REQ-7E8EF17E90B4BBD77C1E-R153-01).** Build G1-V with no graph/tensor providers; façade import succeeds without opening either, unsupported routes refuse. (NotRun).

**REQ-7E8EF17E90B4BBD77C1E-R153-02.** MUST confine exported logical representations to modeled authority

**TEST-7E8EF17E90B4BBD77C1E-R153-02 (NotRun; verifies REQ-7E8EF17E90B4BBD77C1E-R153-02).** Emit logical mutation for authorized row; assert no hidden direct storage/WAL call or claimed commit receipt from façade. (NotRun).

### Applicability and remaining decisions

G1-V typed core; later profiles independently gated. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish model crate façade exposes qualified registered logical routes under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 157 — G1-V semantic reconciliation

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `adapter.rs`, `key_value/entry.rs`, `key_value/mod.rs`, `key_value/namespace.rs`, `lib.rs`, `model.rs`, `model_descriptor.rs`, `model_id.rs`, `relational/column.rs`, `relational/constraint.rs`, `relational/mod.rs`, `relational/row.rs`, `relational/table.rs`. Exclude from this cell: `digital_twin.rs`, `document/document.rs`, `document/mod.rs`, `document/path.rs`, `document/update.rs`, `domain_event.rs`, `embedding_space.rs`, `event/event.rs`, `event/event_metadata.rs`, `event/mod.rs`, `graph/edge.rs`, `graph/mod.rs`, `graph/node.rs`, `graph/path.rs`, `graph/traversal.rs`, `interoperability.rs`, `media/asset.rs`, `media/derivation.rs`, `media/extraction_result.rs`, `media/mod.rs`, `media/review.rs`, `media/revision.rs`, `media/selector.rs`, `relational/view.rs`, `scientific/dataset.rs`, `scientific/measurement.rs`, `scientific/mod.rs`, `scientific/provenance.rs`, `spatial/coordinate.rs`, `spatial/geometry.rs`, `spatial/mod.rs`, `spatial/topology.rs`, `spatial_topology.rs`, `temporal_relationship.rs`, `tensor/dimension.rs`, `tensor/mod.rs`, `tensor/shape.rs`, `tensor/sparsity.rs`, `tensor/tensor.rs`, `timeseries/mod.rs`, `timeseries/sample.rs`, `timeseries/timestamp.rs`, `timeseries/window.rs`, `vector/embedding.rs`, `vector/metric.rs`, `vector/mod.rs`, `vector/vector.rs`. Export the already-defined G1vReadRequest<C>, G1vWriteRequest<C>, G1vReadResult<C>, G1vWriteResult<C> from model owner with exact canonical types. Logical typed relation/KV point/scan/DDL only, no view, general graph/document, other model or index execution. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [model.md](../../../docs/implementation/crates/model.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [adapter.contract.md](adapter.contract.md) · [entry.contract.md](key_value/entry.contract.md) · [mod.contract.md](key_value/mod.contract.md) · [namespace.contract.md](key_value/namespace.contract.md) · [model.contract.md](model.contract.md) · [model_descriptor.contract.md](model_descriptor.contract.md) · [model_id.contract.md](model_id.contract.md) · [column.contract.md](relational/column.contract.md) · [constraint.contract.md](relational/constraint.contract.md) · [mod.contract.md](relational/mod.contract.md) · [row.contract.md](relational/row.contract.md) · [table.contract.md](relational/table.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

### Exact admitted semantic carrier exposure

The selected model facade exposes the existing model-owned G1vReadRequest<C>, G1vWriteRequest<C>, ObjectRef, typed result/Page and visibility roles from model.contract.md. Narrowly forward the exact catalog-owner declaration-only CreationSpec (relation and KV alternatives) needed by those request variants, not allocated ObjectID/FieldID constructors, frozen descriptor mutation or catalog internals. Where the associated request/result exposes canonical Key, RowOrValue or Value, use the same existing types-owner identities through reviewed explicit aliases/re-exports or model-owned accessors preserving exact identity, not duplicate carriers or raw byte semantic calls. This enables the selected host and transaction adapter to construct and consume public typed operations through already reviewed edges without adding host→catalog or transaction→types. For charge-bearing owned carriers use the original Resource custody types via Core; no allocation or grant from importing the facade. Only admitted constructors and typed accessors, no optional model/profile/codec/private provider export.

Controlling design references: [model.contract.md](model.contract.md) · [object.contract.md](../../samueldb-catalog/src/object.contract.md) · [value.contract.md](../../samueldb-types/src/value.contract.md) · [lib.contract.md](../../samueldb-core/src/lib.contract.md) · [Cargo.toml.contract.md](../../../examples/embedded/Cargo.toml.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-7E8EF17E90B4BBD77C1E-R158-01.** The model facade MUST preserve exact declaration and value carrier identity at the approved host and transaction boundaries without introducing a direct dependency outside the selected graph.

**TEST-7E8EF17E90B4BBD77C1E-R158-01 (NotRun; verifies REQ-7E8EF17E90B4BBD77C1E-R158-01).** NotRun: compile synthetic host constructing typed Relation and KV declaration-only requests via the exposed model carrier without catalog import and transaction adapter reading typed Value through the same model identity without direct types import; negative attempt to construct allocated FieldID or import private provider through facade fails. Verify exact original integer payload, not raw bytes.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `adapter.rs`, `key_value/entry.rs`, `key_value/mod.rs`, `key_value/namespace.rs`, `lib.rs`, `model.rs`, `model_descriptor.rs`, `model_id.rs`, `relational/column.rs`, `relational/constraint.rs`, `relational/mod.rs`, `relational/row.rs`, `relational/table.rs`. Exclude from this cell: `digital_twin.rs`, `document/document.rs`, `document/mod.rs`, `document/path.rs`, `document/update.rs`, `domain_event.rs`, `embedding_space.rs`, `event/event.rs`, `event/event_metadata.rs`, `event/mod.rs`, `graph/edge.rs`, `graph/mod.rs`, `graph/node.rs`, `graph/path.rs`, `graph/traversal.rs`, `interoperability.rs`, `media/asset.rs`, `media/derivation.rs`, `media/extraction_result.rs`, `media/mod.rs`, `media/review.rs`, `media/revision.rs`, `media/selector.rs`, `relational/view.rs`, `scientific/dataset.rs`, `scientific/measurement.rs`, `scientific/mod.rs`, `scientific/provenance.rs`, `spatial/coordinate.rs`, `spatial/geometry.rs`, `spatial/mod.rs`, `spatial/topology.rs`, `spatial_topology.rs`, `temporal_relationship.rs`, `tensor/dimension.rs`, `tensor/mod.rs`, `tensor/shape.rs`, `tensor/sparsity.rs`, `tensor/tensor.rs`, `timeseries/mod.rs`, `timeseries/sample.rs`, `timeseries/timestamp.rs`, `timeseries/window.rs`, `vector/embedding.rs`, `vector/metric.rs`, `vector/mod.rs`, `vector/vector.rs`. Role: Exact relational and key/value request/result/shape/comparator, scoped name/object binding, visible/staged witness and page carrier; no other models/indexes/query. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [adapter.contract.md](adapter.contract.md) · [entry.contract.md](key_value/entry.contract.md) · [mod.contract.md](key_value/mod.contract.md) · [namespace.contract.md](key_value/namespace.contract.md) · [model.contract.md](model.contract.md) · [model_descriptor.contract.md](model_descriptor.contract.md) · [model_id.contract.md](model_id.contract.md) · [column.contract.md](relational/column.contract.md) · [constraint.contract.md](relational/constraint.contract.md) · [mod.contract.md](relational/mod.contract.md) · [row.contract.md](relational/row.contract.md) · [table.contract.md](relational/table.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
