---
document_id: "SDB-DOC-083757BC6F1D68BEF86F"
title: "Rust contract: crates/samueldb-storage-columnar/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-columnar/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-storage-columnar/src/lib.contract.md"
implementation_path: "crates/samueldb-storage-columnar/src/lib.rs"
parent_contract: "docs/implementation/crates/storage-columnar.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-083757BC6F1D68BEF86F-813FFB0E44","REQ-083757BC6F1D68BEF86F-6D2BA34116","REQ-083757BC6F1D68BEF86F-R153-01","REQ-083757BC6F1D68BEF86F-R153-02","REQ-083757BC6F1D68BEF86F-R193-01","REQ-083757BC6F1D68BEF86F-R195-01","REQ-083757BC6F1D68BEF86F-R196-01"]
test_ids: ["TEST-083757BC6F1D68BEF86F-A2E94225D0","TEST-083757BC6F1D68BEF86F-E3641F06A0","TEST-083757BC6F1D68BEF86F-83E15902D6","TEST-083757BC6F1D68BEF86F-R153-01","TEST-083757BC6F1D68BEF86F-R153-02","TEST-083757BC6F1D68BEF86F-R193-01","TEST-083757BC6F1D68BEF86F-R195-01","TEST-083757BC6F1D68BEF86F-R196-01"]
referenced_requirement_ids: ["F47"]
prior_document_sha256: "469d0c65cba04d169b16b4b2e5dff20a9387f578bdc82eff62262b5eab9dbac9"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "79537337766724259555855a36d0e8456fb20fb9944e6de5d99397c2c93cf9ae"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-083757BC6F1D68BEF86F-813FFB0E44","REQ-083757BC6F1D68BEF86F-6D2BA34116"],"dependency":["TEST-083757BC6F1D68BEF86F-83E15902D6"],"verification":["TEST-083757BC6F1D68BEF86F-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-083757BC6F1D68BEF86F-R153-01","test":"TEST-083757BC6F1D68BEF86F-R153-01","status":"NotRun"},{"requirement":"REQ-083757BC6F1D68BEF86F-R153-02","test":"TEST-083757BC6F1D68BEF86F-R153-02","status":"NotRun"},{"requirement":"REQ-083757BC6F1D68BEF86F-R193-01","test":"TEST-083757BC6F1D68BEF86F-R193-01","status":"NotRun"},{"requirement":"REQ-083757BC6F1D68BEF86F-R195-01","test":"TEST-083757BC6F1D68BEF86F-R195-01","status":"NotRun"},{"requirement":"REQ-083757BC6F1D68BEF86F-R196-01","test":"TEST-083757BC6F1D68BEF86F-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate columnar projection profile needs exact registry/layout/codec and row/field identity/visibility provider contract; no logical write authority."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["COL-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-columnar/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-columnar/src/lib.rs` · **Owner:** [storage-columnar authority](../../../docs/implementation/crates/storage-columnar.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F47](../../../docs/implementation/features/F47.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the storage-columnar boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for storage-columnar; bind declared sibling modules (chunk, column, encoding, engine, segment), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Provider façades preserve proof and format boundaries (R082)

Expose verified ColumnBatch through qualified scan admission; a parsed StripeDescriptor or ProjectionFrontier is not proof of exact requested cut coverage. Keep unchecked decoder/layout helpers internal. Compile or integration fixture: a caller cannot turn a descriptor with the right row count yet stale schema into a verified batch, or mark the scan complete without owner-issued coverage evidence.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

The ColumnBatch façade distinguishes a raw StripeDescriptor and ProjectionFrontier from admitted scan evidence. Verify exact-cut coverage through the provider first, then expose checked typed chunks with bounded borrowed pins. No shortcut converts decoded column count into logical coverage. Fixture a public caller cannot assert an exact matching projection solely by constructing a descriptor with expected schema ID.

## Paired interface R092 · P04

[Integration rule P04](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#p04) · [Counterpart](../../../crates/samueldb-storage-columnar/src/encoding.contract.md).

P04 consumer boundary for storage-columnar/src/encoding through the owning provider: a verified codec result contributes typed value evidence only after it also matches the facade's same-cut field/coverage proof. Never expose candidate bytes as a checked batch or reinterpret invalid type. Drain child decode borrows before releasing pins. Fixture lossless bytes for a different field or stale projection fail final typed batch admission, even when row and validity lengths match.

## Implementation acceptance R097-STORAGE-15

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate BATCH-PROJECTION-PROOF: serve a verified same-cut typed ColumnBatch and compare to independently assembled authoritative rows, including null and missing distinct cases. Replace qualified proof with raw StripeDescriptor and equal cardinality; refuse verified batch construction and release candidate decode loans. Existing successful batches retain exact projection-pin scope and cannot be joined with a different generation by façade convenience method.

## End-to-end schedule R100-S05-3

[Implementation schedule S05](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s05) · [Step 1](../../../crates/samueldb-storage-columnar/src/chunk.contract.md#end-to-end-schedule-r100-s05-1) · [Step 2](../../../crates/samueldb-storage-columnar/src/column.contract.md#end-to-end-schedule-r100-s05-2). Documentary acceptance only; not executed.

S05 public result, phase 3: hand typed ColumnBatch to caller only after provider supplies exact-cut complete field coverage for delivered chunk. Control independent row oracle matches exact cut C and valid nulls; fault raw StripeDescriptor or same-cardinality proof cannot coerce incomplete column into complete result. Release owned expansion credits on failure and preserve exact current scan's root/child lifetime until drain.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: at optional ColumnBatch façade verify checked exported scope and inability to forge successful exact coverage from raw StripeDescriptor and matching count. Independent oracle maps each required row identity/field at one cut and deliberately gives same count with wrong field. Verified batch refusal must leave existing scan and pin lifetimes unchanged; loss of cut or field identity across API boundary blocks acceptance.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: expose StripeDescriptor, ColumnBatch, ValidityMap and ProjectionFrontier after checked encoding/types semantics and owning scan/provider admission; keep raw projection description separate from verified scan result construction. Consumers must obtain same-cut identity/coverage from owner rather than manufacture proof from type names or equal counts. No implicit source query, unsupported format adapter, or row-commit authority through façade.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Complete typed stripe and column coverage under one verified generation can feed the qualified analytic read path. Wrong-ordinal chunks, erased null distinction or incomplete manifest cannot return a partial strong result or default values. Release the rejected batch's private buffers, not active source pins; rebind only to an exact verified stripe and explicit compatible schema.

## Master clause reconciliation R120 M39-250

[Pinned master clause M39-250](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2787-L2787) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-250). Reviewed-partial; design only, runtime NotRun.

Stable ColumnBatch interface compatibility must preserve exact typed field/row identity, pinned coverage and observable refusal behavior; retaining field names and counts is not compatibility. New codec choice stays behind the existing qualified boundary, and unqualified batches cannot masquerade as checked scan output. Require independent old/new interface controls before changing required behavior, without introducing implicit cross-cut fallback.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: the optional columnar façade publishes type boundaries only under its approved profile; public StripeDescriptor, ProjectionFrontier or matching row count cannot mint verified ColumnBatch. Unsupported codec/cut evidence keeps actual scan disabled and lets old qualified views drain. Requalify exact provider and complete same-cut field/row proof through owning scan; no ordinary write or row authority from projection data.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: optional columnar façade consumes approved storage-api, encoding, types and resources, not query or catalog internals to reinterpret pinned field IDs. Raw StripeDescriptor remains separate from checked same-cut ColumnBatch. Missing coverage returns status to existing owner for possible explicitly authorized fallback; must not choose alternate time cut or coerce typed values within facade.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet COLUMNBATCH-PROOF-TYPES, NotRun: public facade test gives valid raw StripeDescriptor and equal row count but missing exact projection proof, then matched checked same-cut provider result. Independent scope map expects only control yield verified ColumnBatch and no unchecked constructor or write callback. Reviewer records admitted field/row coordinates and existing snapshot-pin accounting, with disabled optional profile remaining refused.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L27: Provider façades preserve proof and format boundaries (R082) | Review section |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-083757BC6F1D68BEF86F-813FFB0E44 | 12 | requirement_group |
| REQ-083757BC6F1D68BEF86F-6D2BA34116 | 17 | requirement_group |
| TEST-083757BC6F1D68BEF86F-A2E94225D0 | 22 | evidence_group |
| TEST-083757BC6F1D68BEF86F-E3641F06A0 | 55 | evidence_group |
| TEST-083757BC6F1D68BEF86F-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: The ColumnBatch façade distinguishes a raw StripeDescriptor and ProjectionFrontier from admitted scan evidence. Verify exact-cut coverage through the provider first, then expose checked typed chunks with bounded borrowed pins. No shortcut converts decoded column count into logical coverage. Fixture a public caller cannot assert an exact matching projection solely by constructing a descriptor with expected schema ID. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for storage-columnar; bind declared sibling modules (chunk, column, encoding, engine, segment), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-083757BC6F1D68BEF86F-813FFB0E44, REQ-083757BC6F1D68BEF86F-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Dependency boundary: optional columnar façade consumes approved storage-api, encoding, types and resources, not query or catalog internals to reinterpret pinned field IDs. Raw StripeDescriptor remains separate from checked same-cut ColumnBatch. Missing coverage returns status to existing owner for possible explicitly authorized fallback; must not choose alternate time cut or coerce typed values within facade.; existing IDs TEST-083757BC6F1D68BEF86F-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: Complete typed stripe and column coverage under one verified generation can feed the qualified analytic read path. Wrong-ordinal chunks, erased null distinction or incomplete manifest cannot return a partial strong result or default values. Release the rejected batch's private buffers, not active source pins; rebind only to an exact verified stripe and explicit compatible schema. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Worksheet COLUMNBATCH-PROOF-TYPES, NotRun: public facade test gives valid raw StripeDescriptor and equal row count but missing exact projection proof, then matched checked same-cut provider result. Independent scope map expects only control yield verified ColumnBatch and no unchecked constructor or write callback. Reviewer records admitted field/row coordinates and existing snapshot-pin accounting, with disabled optional profile remaining refused.; existing IDs TEST-083757BC6F1D68BEF86F-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-083757BC6F1D68BEF86F-813FFB0E44, REQ-083757BC6F1D68BEF86F-6D2BA34116 and existing verification identifiers TEST-083757BC6F1D68BEF86F-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Columnar façade of declared column/chunk/segment/encoding interfaces.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [engine.contract.md](engine.contract.md) · [segment.contract.md](segment.contract.md).

### Normative behaviour and paired acceptance

**REQ-083757BC6F1D68BEF86F-R153-01.** Façade MUST NOT activate columnar provider on import.

**TEST-083757BC6F1D68BEF86F-R153-01 (NotRun; verifies REQ-083757BC6F1D68BEF86F-R153-01).** NotRun — Import ColumnBatch in profile with F47 inactive and no registry mount; no scan handles or I/O.

**REQ-083757BC6F1D68BEF86F-R153-02.** Façade MUST expose only qualified projection-read boundary, not logical commit authority.

**TEST-083757BC6F1D68BEF86F-R153-02 (NotRun; verifies REQ-083757BC6F1D68BEF86F-R153-02).** NotRun — Attempt to publish transaction success using ColumnBatch and stripe checksum only; no such façade capability.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Facade exposes qualified projection-read capability only, separately from registry inspection. Merely importing namespace cannot open segments or imply logical commit. Unknown field ID, codec or provider target must fail before consumer obtains a complete projection handle.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [engine.contract.md](engine.contract.md).

**REQ-083757BC6F1D68BEF86F-R193-01.** Columnar facade MUST preserve projection-only authority even when all requested stripes are valid.

**TEST-083757BC6F1D68BEF86F-R193-01 (NotRun; verifies REQ-083757BC6F1D68BEF86F-R193-01).** Inspect capabilities without provider configured: zero opens. Provide complete qualified projection for F and try submitting its handle as root mutation authority: no writer dispatch.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate columnar projection profile needs exact registry/layout/codec and row/field identity/visibility provider contract; no logical write authority..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### COL-V1 source closure
Explicit default-off private six roles lib/chunk/column/encoding/engine/segment; exact Resource/Error direct normal dependencies only. Expose narrow synthetic segment derivation, validation and same-cut projected read via opaque verified owner handles. No unchecked constructor or provider write/root API; no Arrow, generic schema/codec, persistent page layout or transaction visibility. Positive function is complete exact nullable i128 roundtrip, field/row aligned immutable segment and requested row-major projection under capacity/identity evidence; unsupported broader mode never substitutes. Same-source private tests and actual graph/runtime remain NotRun.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [engine.contract.md](engine.contract.md) · [segment.contract.md](segment.contract.md).

**REQ-083757BC6F1D68BEF86F-R195-01.** COL-V1 library MUST distinguish its complete positive derived projection interface from public type registry, primary committed state and unverified frame admission.

**TEST-083757BC6F1D68BEF86F-R195-01 (NotRun; verifies REQ-083757BC6F1D68BEF86F-R195-01).** CO-06: explicit selected fixture can derive and return CO-05; default import creates no segment/reader, unverified generation bytes cannot forge projected view or writer permission. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-columnar/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): COL-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-083757BC6F1D68BEF86F-R196-01.** Preserve exact approved role crates/samueldb-storage-columnar/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-083757BC6F1D68BEF86F-R196-01 (NotRun; verifies REQ-083757BC6F1D68BEF86F-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-columnar/src/lib.contract.md membership and scope COL-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-083757BC6F1D68BEF86F-R234-01.** Default-off COL-V1 facade permits only verified synthetic immutable derived segment and exact projection. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-083757BC6F1D68BEF86F-R234-01 (NotRun in design; verifies REQ-083757BC6F1D68BEF86F-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
