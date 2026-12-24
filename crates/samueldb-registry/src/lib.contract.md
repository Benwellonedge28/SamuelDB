---
document_id: "SDB-DOC-07794CC7855B2879D2A2"
title: "Rust contract: crates/samueldb-registry/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-registry/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-registry/src/lib.contract.md"
implementation_path: "crates/samueldb-registry/src/lib.rs"
parent_contract: "docs/implementation/crates/registry.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-07794CC7855B2879D2A2-813FFB0E44","REQ-07794CC7855B2879D2A2-6D2BA34116","REQ-07794CC7855B2879D2A2-R149-01","REQ-07794CC7855B2879D2A2-R149-02","REQ-07794CC7855B2879D2A2-R196-01","REQ-07794CC7855B2879D2A2-R216-01","REQ-07794CC7855B2879D2A2-R219-01","REQ-07794CC7855B2879D2A2-R220-GROUP-01","REQ-07794CC7855B2879D2A2-R220-ORDER-01","REQ-07794CC7855B2879D2A2-R221-JOIN-01","REQ-07794CC7855B2879D2A2-R221-K1-01","REQ-07794CC7855B2879D2A2-R223-01"]
test_ids: ["TEST-07794CC7855B2879D2A2-A2E94225D0","TEST-07794CC7855B2879D2A2-55116AEEF9","TEST-07794CC7855B2879D2A2-3C46EDE415","TEST-07794CC7855B2879D2A2-R149-01","TEST-07794CC7855B2879D2A2-R149-02","TEST-07794CC7855B2879D2A2-R196-01","TEST-07794CC7855B2879D2A2-R216-01","TEST-07794CC7855B2879D2A2-R219-01","TEST-07794CC7855B2879D2A2-R220-GROUP-01","TEST-07794CC7855B2879D2A2-R220-ORDER-01","TEST-07794CC7855B2879D2A2-R221-JOIN-01","TEST-07794CC7855B2879D2A2-R221-K1-01","TEST-07794CC7855B2879D2A2-R223-01"]
referenced_requirement_ids: ["F01","F53"]
prior_document_sha256: "7ec8c8ff47db0640af254476b7dc52fd4ba745d2c681a098c82cee6d77d1d895"
source_revision: "Rev145"
coverage_status: "R216 owner-approved Q0 static qualification; selected owner tests Pass; whole-runtime/host qualification separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e23e8a5bc192f54fa1cee8494420fe1502eda543bb86ed0891f442b299804293"
paired_requirement_tests: [{"requirement":"REQ-07794CC7855B2879D2A2-R149-01","test":"TEST-07794CC7855B2879D2A2-R149-01","status":"NotRun"},{"requirement":"REQ-07794CC7855B2879D2A2-R149-02","test":"TEST-07794CC7855B2879D2A2-R149-02","status":"NotRun"},{"requirement":"REQ-07794CC7855B2879D2A2-R196-01","test":"TEST-07794CC7855B2879D2A2-R196-01","status":"NotRun"},{"requirement":"REQ-07794CC7855B2879D2A2-R216-01","test":"TEST-07794CC7855B2879D2A2-R216-01","status":"Pass"},{"requirement":"REQ-07794CC7855B2879D2A2-R219-01","test":"TEST-07794CC7855B2879D2A2-R219-01","status":"Pass"},{"requirement":"REQ-07794CC7855B2879D2A2-R220-GROUP-01","test":"TEST-07794CC7855B2879D2A2-R220-GROUP-01","status":"Pass"},{"requirement":"REQ-07794CC7855B2879D2A2-R220-ORDER-01","test":"TEST-07794CC7855B2879D2A2-R220-ORDER-01","status":"Pass"},{"requirement":"REQ-07794CC7855B2879D2A2-R221-JOIN-01","test":"TEST-07794CC7855B2879D2A2-R221-JOIN-01","status":"Pass"},{"requirement":"REQ-07794CC7855B2879D2A2-R221-K1-01","test":"TEST-07794CC7855B2879D2A2-R221-K1-01","status":"Pass"},{"requirement":"REQ-07794CC7855B2879D2A2-R223-01","test":"TEST-07794CC7855B2879D2A2-R223-01","status":"NotRun"}]
r196_review: {"disposition":"REG0-OBSERVATION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
---

# Rust contract: crates/samueldb-registry/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-registry/src/lib.rs` · **Owner:** [registry authority](../../../docs/implementation/crates/registry.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F53](../../../docs/implementation/features/F53.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the registry boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for registry; bind declared sibling modules (compatibility, descriptor, discovery, negotiation, provider, registration, registry), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## AP1 verdict composition and lifecycle façades (R082)

Distinguish discovery metadata from qualified provider selection evidence. Registering a declared name exposes no ready provider; enforce approved version, profile and generation checks on owner selection. An unaudited replacement with the same name must not become runtime-default by import or re-export.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**InspectProviderView(immutable registry snapshot, scope, requested display fields) → inert listing or refusal.** Scope and project before materializing unapproved effects or identity information. An eligible descriptor in the listing carries no activation handle; unsupported discovery detail remains unavailable. Release the view pin if output is aborted.

## Paired interface R092 · U10

[Integration rule U10](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u10) · [Counterpart](../../../crates/samueldb-extension-api/src/lib.contract.md).

**U10 producer → Extension API Library (crates/samueldb-extension-api/src/lib.rs).** Provide inert ScopedDescriptorView with recorded registry generation and supported projection; no activation or runnable handle in the exported description. Same-name candidate from unrelated scope is absent or refused without disclosing its details. End listing releases the view pin.

## Implementation acceptance R097-OPS-21

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D21.** A snapshot at E exposes allowed staged/active distinction to an approved administrator; listing an active provider by name returns no owned port. A narrower caller cannot infer hidden entries from listing size/order unless separately permitted. Dispose listing pin upon close or refusal without activation.

## End-to-end schedule R102-O03-1

[Implementation schedule O03](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#o03) · [Step 2](../../../crates/samueldb-cli/src/commands/cluster.contract.md#end-to-end-schedule-r102-o03-2) · [Step 3](../../../crates/samueldb-error/src/lib.contract.md#end-to-end-schedule-r102-o03-3). Documentary acceptance only; not executed.

**O03 · Observe approved topology metadata.** Return a bounded inert observation view with stable identity, observation generation and allowed projection; sanitized display names are not membership proofs. Staged/discovered entries carry no active topology authority, and terminating inspection drops the view pin without fencing a writer.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Registry façade sign-off.** Capture generation-pinned scoped listing and independently inspect port/activation counters. A permitted descriptor view has only inert metadata; unapproved scope must not reveal names/counts and staged item cannot be invoked via the listing. Scope refusal or early close returns the snapshot loan with zero factory starts.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Expose inert FeatureId, ProviderDescriptor and InstallPlan separately from qualified NegotiatedCapabilities evidence. Bind generation and current owner registration before presenting scoped registry view; actual port acquisition follows provider admission. Discovery/manifest inspection cannot activate a provider or yield a writable handle. Unsupported option remains absent or refused, without ambient selection.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unscoped/superseded view cannot activate or lend provider port; refuse without leaking hidden descriptors or kept lease. A rendered active-name listing cannot adjudicate a failed owner activation response. Resolve original operation and current authoritative binding using approved owner access; then renew scoped view, rather than guessing from listing text or startup.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/crates/registry.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

The registry facade shall keep descriptor, inert plan and activated binding as separate visibility classes. Listing or improving discovery rank may not grant port borrowing. Consumers with current registry view still need qualifying effect, target and scope proofs at the actual boundary, and unsupported metadata must not auto-load dynamic providers or expose hidden activation diagnostics.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

**Release relevance:** Static qualified provider metadata can support explicit G1-V composition; optional listing, registration and runtime provider access qualify separately. Need exact versioned visible descriptor proof and rejection of any inspection-to-activation shortcut. Without evidence keep unsupported interfaces inert/disabled, never auto-import executables or suggest listing authorizes effects.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Public registry view exposes projections of inert descriptors/plans and qualified selection evidence; keep allowed internal edges resource/error only. No dependency on executor, core or security internals to activate or sign grants through listing. If owner proof or scope is absent, return no usable binding or disclose only eligible metadata.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Compare approved immutable qualification descriptors with runtime lookup/export view. Registry list or display-name reuse must not initialize a second provider; demonstrate via distinct factory counters at actual facade boundary. Keep evidence to explicit G1-V memory binding and scoped metadata, recording dynamic registration/negotiation and hosted capabilities as unqualified, not passed by nonexecution.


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
| Dependencies | L61: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L53: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| REQ-07794CC7855B2879D2A2-813FFB0E44 | 12 | requirement_group |
| REQ-07794CC7855B2879D2A2-6D2BA34116 | 17 | requirement_group |
| TEST-07794CC7855B2879D2A2-A2E94225D0 | 22 | evidence_group |
| TEST-07794CC7855B2879D2A2-55116AEEF9 | 55 | evidence_group |
| TEST-07794CC7855B2879D2A2-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Registry façade binds declared sibling modules and exposes the named owned stable semantic surfaces FeatureId, ProviderDescriptor, InstallPlan and NegotiatedCapabilities plus reviewed scoped view. Descriptor listings and inert plans are separate from actual current active qualified port access; importing a crate causes no runtime side effect.

Controlling and related design paths: [registry.md](../../../docs/implementation/crates/registry.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [registry.contract.md](registry.contract.md) · [provider.contract.md](provider.contract.md) · [descriptor.contract.md](descriptor.contract.md) · [discovery.contract.md](discovery.contract.md) · [registration.contract.md](registration.contract.md) · [negotiation.contract.md](negotiation.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [16-extensions-foreign-interfaces.md](../../../docs/implementation/16-extensions-foreign-interfaces.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired verification

**REQ-07794CC7855B2879D2A2-R149-01.** MUST keep raw descriptor/discovery, inert InstallPlan, active qualified binding and borrowed port as separate authority classes in the exposed interface. A caller can project only authorized fields from a generation-pinned view; hidden entries must not be inferred from unapproved names/count/order. No raw constructors or broad re-export enabling bypass.

**TEST-07794CC7855B2879D2A2-R149-01 (NotRun; verifies REQ-07794CC7855B2879D2A2-R149-01).** Build a synthetic authorized view containing staged S, active A and hidden H. Inspect render for administrator then narrower viewer: permitted projection distinguishes S/A without exposing H name/count (including ordering/pagination metadata where forbidden); no active port/factory is obtainable from either listing. Cancel projection and confirm view pin released once.

**REQ-07794CC7855B2879D2A2-R149-02.** MUST permit only reviewed crate exports and dependency closure (error/resource); importing namespace or reading metadata never scans, installs, creates provider or widens features. Unsupported optional interface remains inert/disabled, not a fallback to unnamed provider.

**TEST-07794CC7855B2879D2A2-R149-02 (NotRun; verifies REQ-07794CC7855B2879D2A2-R149-02).** Compile planned minimal façade after actual source exists, separately inspect export/dependency closure and invoke a synthetic listing. Negative import of private unchecked activation helper or concrete provider module fails review; fixture observes zero startup/network/file/activation calls and no unqualified provider visibility.

### Applicability and open decisions

Applies initially to static qualified metadata for explicit G1-V composition; broader listing, registration and provider access remain profile-gated. No transport, topology, security authority or provider effect manufactured.

**Open before D4:** Freeze actual exported symbol/type visibility and permitted projection policy, with independent Safe Rust closure and side-effect counters; all build and runtime acceptance remain NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 157 — G1-V semantic reconciliation

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `compatibility.rs`, `descriptor.rs`, `lib.rs`, `negotiation.rs`, `provider.rs`, `registration.rs`, `registry.rs`. Exclude from this cell: `discovery.rs`. Static approved descriptor, compatibility/negotiation and qualified provider identity; registration only immutable local binding required for first open, not install, discovery or dynamic plugin activation. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [registry.md](../../../docs/implementation/crates/registry.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [compatibility.contract.md](compatibility.contract.md) · [descriptor.contract.md](descriptor.contract.md) · [negotiation.contract.md](negotiation.contract.md) · [provider.contract.md](provider.contract.md) · [registration.contract.md](registration.contract.md) · [registry.contract.md](registry.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `compatibility.rs`, `descriptor.rs`, `lib.rs`, `negotiation.rs`, `provider.rs`, `registration.rs`, `registry.rs`. Exclude from this cell: `discovery.rs`. Role: Static eligible provider role, exact Pending/Adopted lease, current selected cell and no dynamic discovery or runtime install. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [descriptor.contract.md](descriptor.contract.md) · [negotiation.contract.md](negotiation.contract.md) · [provider.contract.md](provider.contract.md) · [registration.contract.md](registration.contract.md) · [registry.contract.md](registry.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

REG0 root exposes only private fixed observation normalization and outcome, no provider, registry mutation, discovery network or qualified-origin constructor. Other Registry roles are unselected for this cell.

Controlling design references: [registry.md](../../../docs/implementation/crates/registry.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [discovery.contract.md](discovery.contract.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md) · [16-extensions-foreign-interfaces.md](../../../docs/implementation/16-extensions-foreign-interfaces.md).

**REQ-07794CC7855B2879D2A2-R196-01.** REG0 root MUST preserve passive observation authority and not manufacture connection, trust or enrollment.

**TEST-07794CC7855B2879D2A2-R196-01 (NotRun; verifies REQ-07794CC7855B2879D2A2-R196-01).** REG0-LIB: normalize positive observation; no convert to provider descriptor registration or network open route; base registry profile unchanged.

**Design handoff disposition:** REG0-OBSERVATION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 216 — Registry facade and feature boundary

Samuel approved the Rev215 static Q0 binding direction. This amendment records the selected native owner implementation and narrow evidence; all unqualified broader runtime/hosting/cryptographic claims and older NotRun evidence remain distinct.

**REQ-07794CC7855B2879D2A2-R216-01.** The Registry facade exposes immutable StaticSpecialization, ReviewedQ0StaticRecord and Q0ConformanceEvidence only when its existing g1-v module is selected. Its specialized approval creates no Q0 API availability in a consumer that has not explicitly selected its Q0 extension; no new Registry role, edition, package or dependency is introduced. Baseline API remains available unmodified and rejects ordinary attempts to qualify Q0. All original root/borrowed lease authority boundaries remain.

**TEST-07794CC7855B2879D2A2-R216-01.** Registry selected g1-v passed fourteen units and three compile-fail doctests, including private ApprovedStaticBinding external constructor refusal. Default-off build/test selected zero modules/tests and passed. No separate production/host qualification inferred.

Prior document SHA-256 before this amendment: `233a08ebd83252c74ae80f9075b0bb13fda606c07f798df3df579e9575135814`.


## Revision 219 — Aggregate review facade only

Owner-approved narrow native AGG0 integration, not hosted or production qualification. Existing design text and historical NotRun scopes retained.

**REQ-07794CC7855B2879D2A2-R219-01.** The existing g1-v Registry facade MUST expose the separate static aggregate descriptor label, Q0AggregateConformanceEvidence and ReviewedQ0AggregateStaticRecord as trusted-host-review inputs only. These do not expose runtime query, data, typed permission, or provider activation. Existing query projection and ordinary baseline review types remain separate, and no new graph edge, module path, role or serialized label is introduced.

**TEST-07794CC7855B2879D2A2-R219-01 (Pass for the named local controls only; verifies REQ-07794CC7855B2879D2A2-R219-01).** Actual local Registry suites passed sixteen units and four compile-fail doctests under both g1-v and selected Q0 composition. Separate aggregate record cannot be obtained by returning projection review record in a compile-negative fixture. Full runtime and hosted qualification remain separate.

Prior document SHA-256 before this amendment: `4f78bd1c571008a9f6213a98c26cf2b9cf126a473f7cbad42525701b5fde662a`.


## Revision 220 — Separate GROUP0 inert review facade

Owner-approved narrow native GROUP0 static qualification only. Original contract body and historical readiness/NotRun scopes retained.

**REQ-07794CC7855B2879D2A2-R220-GROUP-01.** Existing g1-v Registry facade MUST expose Q0GroupedConformanceEvidence, ReviewedQ0GroupedStaticRecord and separate static descriptor label only as inputs to trusted host review. No query implementation or permission follows from these declarations or from compiling baseline g1-v. Existing review types remain disjoint and no new role, crate/dependency edge, source position or wire representation is introduced.

**TEST-07794CC7855B2879D2A2-R220-GROUP-01 (Pass for named local controls only; verifies REQ-07794CC7855B2879D2A2-R220-GROUP-01).** Registry local ordinary and selected suites each passed 20 units and eight compile-fail doctests, including GROUP0 cross-specialization, exact original lease and disjoint record compile-negatives. No runtime result or hosted qualification inferred.


## Revision 220 — Separate Q0-ORDER1 inert review facade

Owner-approved narrow native Q0-ORDER1 static qualification only. Original contract body and historical readiness/NotRun scopes retained.

**REQ-07794CC7855B2879D2A2-R220-ORDER-01.** Existing g1-v Registry facade MUST expose Q0OrderedConformanceEvidence, ReviewedQ0OrderedStaticRecord and separate static descriptor label only as inputs to trusted host review. No query implementation or permission follows from these declarations or from compiling baseline g1-v. Existing review types remain disjoint and no new role, crate/dependency edge, source position or wire representation is introduced.

**TEST-07794CC7855B2879D2A2-R220-ORDER-01 (Pass for named local controls only; verifies REQ-07794CC7855B2879D2A2-R220-ORDER-01).** Registry local ordinary and selected suites each passed 20 units and eight compile-fail doctests, including Q0-ORDER1 cross-specialization, exact original lease and disjoint record compile-negatives. No runtime result or hosted qualification inferred.

Prior document SHA-256 before both amendments: `29d86f37ed0c284cf987f5a541d3ed2c00e8421329fc7c0cb699b4b8c1bb9c97`.


## Revision 221 — Inert separate SQL-J1 static review facade

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-07794CC7855B2879D2A2-R221-JOIN-01.** Existing g1-v Registry facade MUST expose its independent Q0JoinConformanceEvidence, ReviewedQ0JoinStaticRecord and static label only as reviewed-host inputs. They create no new provider, public operation, dependency or source role or runtime feature availability. Prior ordinary and specialized classes remain disjoint.

**TEST-07794CC7855B2879D2A2-R221-JOIN-01 (Pass for named local owner controls only; verifies REQ-07794CC7855B2879D2A2-R221-JOIN-01).** Local Registry ordinary/selected suites each passed twenty-four units and twelve compile-fail doctests, including SQL-J1 review, exact counted lease verification and private conversion controls. No actual query execution attestation follows.


## Revision 221 — Inert separate SDL-K1 static review facade

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-07794CC7855B2879D2A2-R221-K1-01.** Existing g1-v Registry facade MUST expose its independent K1PointConformanceEvidence, ReviewedK1PointStaticRecord and static label only as reviewed-host inputs. They create no new provider, public operation, dependency or source role or runtime feature availability. Prior ordinary and specialized classes remain disjoint.

**TEST-07794CC7855B2879D2A2-R221-K1-01 (Pass for named local owner controls only; verifies REQ-07794CC7855B2879D2A2-R221-K1-01).** Local Registry ordinary/selected suites each passed twenty-four units and twelve compile-fail doctests, including SDL-K1 review, exact counted lease verification and private conversion controls. No actual query execution attestation follows.

Prior document SHA-256 before this amendment: `7ec8c8ff47db0640af254476b7dc52fd4ba745d2c681a098c82cee6d77d1d895`.


## Revision 223 — Scoped D1C-ID1 static Registry qualification

**REQ-07794CC7855B2879D2A2-R223-01.** D1C-ID1 selects exactly compatibility, descriptor, lib, negotiation, provider, registration and registry; no discovery. Existing G1-V specialized Owner review functions and tests are cfg-excluded from mode3. Core receives the same opaque counted lease type with distinct edition, role and negotiation, not a physical provider execution permit.

**TEST-07794CC7855B2879D2A2-R223-01 (verifies REQ-07794CC7855B2879D2A2-R223-01).** Compile only named cell, test Registry adapter/lease lifecycle and attempt mixed profile. Independent final evidence is recorded separately; real provider qualification, actual durable recovery, runtime and hosted activation remain NotRun.


## Revision 235 — Local workspace integration

The previously tested exact reg0-observation owner cell now has an explicit, default-off manifest selector and private module selection in the local workspace candidate. It provides passive observation normalization only; incompatible D1C/G1-V unions refuse (schema-draft1 explicitly inherits the approved G1-V base). Existing runtime/default scope and dependency edges unchanged; no public capability, runtime/provider activation, new dependency or production qualification. Exact graph and tests recorded in the separate verification register.

## Rev252 selected inert relocation module
Only explicit relocation-fixture selects public inert relocation record/candidate/codec types. Public candidate shapes do not confer physical writer authority; opaque structural transition is not an ordinary permit, and readback intent cannot mint it. Ordinary D1C registry local lease and G1-V/static provider interfaces unchanged.

## Revision 258 — selected private settlement

Selected exports opaque nonserving private handoff/reservation only. No ordinary QualifiedPort is minted for pending successor.

Traceability: Doc79 SETTLE-01–06; selected local execution evidence separately recorded, production and S5 NotRun.

## Revision 259 — selected nonserving successor custody

Exports only selected private successor selection from actual original S4 handoff; no diagnostic reconstruction or ordinary port.

Traceability: Doc79 SETTLE-02/04/05/06 and SETTLE-04 future admission acceptance. Scoped fixture custody evidence separately recorded; actual private write/StageNext, production and publication NotRun.

## Revision 260 — selected exact private dispatch

Selected genuine move-only exact qualified private claim and local disposition only. No ordinary QualifiedPort, writer or receipt from selected lookup or outcome.

Traceability: Doc79 CONT-02/05/06/07. Selected fixture evidence separately recorded; production, serving Model adoption, subsequent stages and PublishImport NotRun.

## Revision 261 — exact post-row recovery and owner retirement

Selected PrivateRowPhase local postrow gate only. Actual prior qualified claim remains nonserving; no ordinary QualifiedPort or next owner from coordinates.

Traceability: Doc79 CONT-06/07; actual selected local owner recovery/disposition evidence separately recorded, new next-operation owner and production/publication NotRun.

### Rev263 actual next private owner admission (selected local fixture)

**REQ-R263-PRIVATE-NEXT-OWNER-01.** Separate default-off `private-staging-next-owner-fixture` extends exact prior plan disposition only via existing Core → Registry dependency. Fresh static reviewed adapter binding MUST have strictly greater generation and distinct runtime owner/lease sequence, while same original StoreID and scope stay continuously held. Original S4/create and first-row disposition, immutable reviewed full plan and exact previously selected first unsubmitted operation record remain unchanged. Exact old PlanRemainingHeld one committed stage and nonempty suffix, exact original typed terminal and full record, genuine current separately reviewed active binding, distinct grant root, separately charged lease and child MUST be checked before one gate changes the existing counted nonserving slot to fresh pending-private owner. Prior lease identities are never reused; ordinary store claim remains unavailable. Actual static owner MUST independently retain and recheck exact physical current read custody, current independent authorization and original full semantic roster, exact new next-only intent; no append or writer capability. Typed actual custody is moved only after exact current permit and observed next identity validation; produced custody and exact new child/lease remain held when any later result is unknown. Stale, foreign, complete, duplicate, changed record or operation, revoked current proof cannot yield new positive qualification. No public receipt, ordinary open, second stage execution, or production authority. Separate future dispatch and subsequent-stage owner recovery/retirement require independently qualified owner interfaces. Tests cover actual linked remaining and hostile controls; source evidence only, not production validation.
