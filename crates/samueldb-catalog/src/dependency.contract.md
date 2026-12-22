---
document_id: "SDB-DOC-F6AE73A97DCC68F777F2"
title: "Rust contract: crates/samueldb-catalog/src/dependency.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 149
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-catalog/src/dependency.rs"
contract_level: 4
design_path: "crates/samueldb-catalog/src/dependency.contract.md"
implementation_path: "crates/samueldb-catalog/src/dependency.rs"
parent_contract: "docs/implementation/crates/catalog.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F6AE73A97DCC68F777F2-813FFB0E44","REQ-F6AE73A97DCC68F777F2-6D2BA34116","REQ-F6AE73A97DCC68F777F2-R149-01","REQ-F6AE73A97DCC68F777F2-R149-02"]
test_ids: ["TEST-F6AE73A97DCC68F777F2-A2E94225D0","TEST-F6AE73A97DCC68F777F2-82B97136A0","TEST-F6AE73A97DCC68F777F2-D4C24235AF","TEST-F6AE73A97DCC68F777F2-R149-01","TEST-F6AE73A97DCC68F777F2-R149-02"]
referenced_requirement_ids: ["F14","F73"]
prior_document_sha256: "08d8421906107bf06b054c351b9c0692e5cea31fda4ec7669376765a4cb79857"
source_revision: "Rev145"
coverage_status: "R149 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b9052905c7145a985f46c1fa7b458ce5e4e5a9a7c8b74abf0f8d266516b4a51b"
paired_requirement_tests: [{"requirement":"REQ-F6AE73A97DCC68F777F2-R149-01","test":"TEST-F6AE73A97DCC68F777F2-R149-01","status":"NotRun"},{"requirement":"REQ-F6AE73A97DCC68F777F2-R149-02","test":"TEST-F6AE73A97DCC68F777F2-R149-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-catalog/src/dependency.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-catalog/src/dependency.rs` · **Owner:** [catalog authority](../../../docs/implementation/crates/catalog.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F73](../../../docs/implementation/features/F73.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized object or field change and scoped dependency graph → deterministic affected-set or explicit restriction report.

This file operates inside the catalog boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate RESTRICT first, enumerate scoped dependents for an explicit qualified cascade, and record any graph facts needed to revalidate before publishing.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject inaccessible, unprovable or cross-domain cascades rather than applying a convenient partial deletion.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Concurrent view creation against a candidate dropped field cannot leave a dangling dependency after the two transactions resolve.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Frozen prepared invocations across catalog changes (R072)

For prepared manifest proof take all material dependency versions from one catalog cut. Different revision for a default, function, policy-dependent semantics or CHECK is material even if values happen to remain equal on a sample. A missing dependency is not a wildcard; unrelated index change does not change logical binding.

## Hard extension revocation with persistent dependents (R073)

Maintain exact reverse bindings by tenant, dependent revision, immutable artifact/interface/codec digest, and class: inert provenance, ephemeral execution, or required executable semantics. Commit-time constraints recheck current guard. A consumer migration publishes dependency graph and verified replacement descriptors/roots atomically; incomplete graph cannot authorize retirement.

## Attribute provenance and reclassification (R079)

Register transactional reverse links from fact/taxonomy generations to consuming scopes and workers. Unknown reverse inventory cannot authorize weakening or retirement; stale consumer proof is fenced.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input CapturedCatalogCut and set of exact object/field/semantic versions; output scoped closure for qualified bind or refusal. Traverse stable IDs, require every referenced descriptor at the cut and enforce scope visibility before emitting references. Release owned walk state on unresolved/cyclic unsupported closure. Fixture: new collation revision invalidates dependency witness even when column name and type are unchanged.

## Paired interface R089 · Q05

[Integration rule Q05](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q05) · [Counterpart](../../../crates/samueldb-schema/src/compatibility.contract.md).

Q05 · Producer for schema compatibility. Collect each stable dependency ID and semantic revision at the exact authorized catalog cut; output complete closure only when required rule/type/field roles all resolve. A same-name alternate cannot replace missing identity. Fixture: dropping c1 and creating same-name c2 fails the old closure notwithstanding equivalent visible shape.

## Implementation acceptance R095-QUERY-03

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B03 same shape, replaced semantics. Bind statement to stable field F and collation c1 at cut A; independently qualify a physical scan replacement without changing c1. Then rebind environment with same field name, same output shape, collation c2 and observe stale dependency rejection before provider dispatch. Keep exact dependency generation in private manifest, drop tentative replacement plan on mismatch.

## End-to-end schedule R100-Q03-1

[Implementation schedule Q03](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q03) · [Step 2](../../../crates/samueldb-schema/src/compatibility.contract.md#end-to-end-schedule-r100-q03-2) · [Step 3](../../../crates/samueldb-query/src/language/sql/validation.contract.md#end-to-end-schedule-r100-q03-3). Documentary acceptance only; not executed.

Q03 role 1. Freeze prepared invocation dependency closure from qualified catalog cut: stable object and field IDs, named comparator c1, default/constraint semantic revisions and ordered typed roles. Control replace existing field with same-name ID f2; old closure cannot resolve updated identity, and no provider is invoked. Retain immutable original dependency manifest for evidence.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Collect closure member IDs and semantic revisions plus exact catalog cut and downstream dispatch count. Independently traverse the fixture's field, type, comparator and policy dependency graph; dropping/recreating f1 as same-name f2 must not satisfy old closure. Missing dependency accepted, alternate current-cut binding, or any provider dispatch before valid closure blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Resolve stable descriptor-role identities and revisions against a supplied coherent catalog view backed by catalog/schema/core value contracts. Produce a typed scoped immutable closure for binder/plan consumers without following provider paths or looking up live names outside that cut. A missing role, changed semantic revision or incomplete required closure refuses; do not reconstruct it from matching visible columns or seek authority in higher query layers.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Exact stable role/member and semantic revisions at authorized catalog cut yield a complete dependency witness. If desired field f1 has been dropped and same-name f2 now exists, reject stale dependency even when both have equal display type. Binder discards dependent staged plan; retry via explicit fresh authorized binding or retain independently valid old pin, never look up f2 as f1 after failure.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Build dependency closure from a registered role-specific manifest under one catalog pin, not names visible at different lookups. When multiple references reach the same object, retain every distinct semantic role/dependency revision even if object ID occurs twice; collapse only repeated identical evidence. Missing revision blocks closed proof before binder dispatch; a newer compatible-looking descriptor cannot fill the old role under original authorization.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

For G1-V retain required captured immutable catalog/type roles for typed Get/Put/Scan only; wider prepared statement/cross-model dependency closure is separately qualified. Require stale/cross-incarnation descriptor rejection before use and same-root proof under owner. Until evidence available do not resolve incomplete roles by current names or enable generic migration/SQL/optimizer reuse through this seam.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Resolve exact stable dependency ID, version and typed role against catalog's captured owner view; permitted schema/type provenance can specify interpretation but not choose root or commit. Do not add query-to-catalog backedge to evaluate expressions inside catalog or borrow physical provider comparator. Unproved closure refuses and returns no seemingly complete dependency witness built from projected type names alone.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Fixture compares pinned read plan dependencies {object O, field f1, comparator c1} against a newly pinned still-compatible physical-only access change and a drop/recreate of f1 by same-name f2. Independently match stable role/version tuples: physical change may keep bound semantics, f2 cannot validate prior closure. Retain protected closure digest, qualifying scope/cut and refusal/zero seek trace; do not imply first G1-V schema evolution is admitted.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L1: Rust contract: crates/samueldb-catalog/src/dependency.rs | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L75: Failure decisions R114 | Review section |
| Serialization | L33: literal candidate | Review context |
| Compatibility | L87: Release qualification relevance R123 | Review section |
| Observability | L63: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F6AE73A97DCC68F777F2-813FFB0E44 | 12 | requirement_group |
| REQ-F6AE73A97DCC68F777F2-6D2BA34116 | 17 | requirement_group |
| TEST-F6AE73A97DCC68F777F2-A2E94225D0 | 22 | evidence_group |
| TEST-F6AE73A97DCC68F777F2-82B97136A0 | 63 | evidence_group |
| TEST-F6AE73A97DCC68F777F2-D4C24235AF | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Input: authorized CapturedCatalogCut and exact stable (object, field, role, semantic revision) tuple set / candidate change; output: scoped dependency closure witness, deterministic qualified affected-set or explicit restriction/refusal. Catalog owns descriptor dependency facts; schema classifies compatibility, binder evaluates actual plan semantics and transaction owner revalidates before changing current state.

Controlling and related design paths: [catalog.md](../../../docs/implementation/crates/catalog.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [metadata.contract.md](metadata.contract.md) · [transaction.contract.md](transaction.contract.md) · [compatibility.contract.md](../../samueldb-schema/src/compatibility.contract.md).

### Normative behaviour and paired verification

**REQ-F6AE73A97DCC68F777F2-R149-01.** MUST resolve every required object, field, comparator, policy/default/function/rule revision against one coherent authorized cut, traverse identity rather than names, reject absent/inaccessible or unresolved mandatory facts, and preserve material semantic revisions even when the displayed shape and sample result happen to agree. An unrelated physical access change does not automatically change logical binding.

**TEST-F6AE73A97DCC68F777F2-R149-01 (NotRun; verifies REQ-F6AE73A97DCC68F777F2-R149-01).** NotRun: pin plan requiring object O/field f1/comparator c1. In separately admitted evolution mode create replacement same-display field f2 or comparator c2 and change only physical index I independently. Complete old f1/c1 closure remains tied to its eligible historical root; rebinding to f2/c2 without fresh proof refuses, while a separately proved physical-only change may preserve semantics. Verify graph witness and no mutation by lookup.

**REQ-F6AE73A97DCC68F777F2-R149-02.** MUST apply RESTRICT by default; enumerate a complete authorized stable-ID affected set only for an explicitly qualified cascade, retain graph basis for coordinator recheck and reject missing/cyclic unsupported/foreign dependents before publication. Reverse inventory cannot authorize artifact retirement if members or required executable semantics are unresolved.

**TEST-F6AE73A97DCC68F777F2-R149-02 (NotRun; verifies REQ-F6AE73A97DCC68F777F2-R149-02).** NotRun: in a separately qualified dependency evolution fixture, stage drop of f1 while another authorized transaction proposes a view depending on f1; reorder preflight and coordinator decisions. With stale graph basis or inaccessible dependent, drop/cascade cannot silently remove a subset or leave dangling view. Assert unchanged active graph on refusal, released walk scratch, and no exposed hidden dependent names.

### Applicability and open decisions

G1-V/D1C immutable create/read descriptor subset has no DROP, view creation, cascade or extension retirement; broader dependency tests are separately gated, not activation.

**Open before D4:** Open: qualified graph traversal representation, resource accounting, stable sort/order and exact conflict witness revalidation under respective evolution profile; no query/compiler backedge.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
