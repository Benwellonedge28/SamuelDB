---
document_id: "SDB-DOC-63BCAEFB8ADC0AAEAF5E"
title: "Rust contract: crates/samueldb-extension-api/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-extension-api/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-extension-api/src/lib.contract.md"
implementation_path: "crates/samueldb-extension-api/src/lib.rs"
parent_contract: "docs/implementation/crates/extension-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-63BCAEFB8ADC0AAEAF5E-813FFB0E44","REQ-63BCAEFB8ADC0AAEAF5E-6D2BA34116","REQ-63BCAEFB8ADC0AAEAF5E-R153-01","REQ-63BCAEFB8ADC0AAEAF5E-R153-02","REQ-63BCAEFB8ADC0AAEAF5E-R193-01","REQ-63BCAEFB8ADC0AAEAF5E-R195-01","REQ-63BCAEFB8ADC0AAEAF5E-R196-01","REQ-63BCAEFB8ADC0AAEAF5E-R196-02","REQ-63BCAEFB8ADC0AAEAF5E-R196-03","REQ-63BCAEFB8ADC0AAEAF5E-R233-01"]
test_ids: ["TEST-63BCAEFB8ADC0AAEAF5E-A2E94225D0","TEST-63BCAEFB8ADC0AAEAF5E-E3641F06A0","TEST-63BCAEFB8ADC0AAEAF5E-83E15902D6","TEST-63BCAEFB8ADC0AAEAF5E-R153-01","TEST-63BCAEFB8ADC0AAEAF5E-R153-02","TEST-63BCAEFB8ADC0AAEAF5E-R193-01","TEST-63BCAEFB8ADC0AAEAF5E-R195-01","TEST-63BCAEFB8ADC0AAEAF5E-R196-01","TEST-63BCAEFB8ADC0AAEAF5E-R196-02","TEST-63BCAEFB8ADC0AAEAF5E-R196-03","TEST-63BCAEFB8ADC0AAEAF5E-R233-01"]
referenced_requirement_ids: ["F53","F63"]
prior_document_sha256: "b784cdb65da6b36721e6663001e43b839ec7e59676be283085bd19c5d9a6c918"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "847a7d4a59b8b4f8d76ecc29cf59ec04e26b7f794bd024d520ba85722f5c4061"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-63BCAEFB8ADC0AAEAF5E-813FFB0E44","REQ-63BCAEFB8ADC0AAEAF5E-6D2BA34116"],"dependency":["TEST-63BCAEFB8ADC0AAEAF5E-83E15902D6"],"verification":["TEST-63BCAEFB8ADC0AAEAF5E-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-63BCAEFB8ADC0AAEAF5E-R153-01","test":"TEST-63BCAEFB8ADC0AAEAF5E-R153-01","status":"NotRun"},{"requirement":"REQ-63BCAEFB8ADC0AAEAF5E-R153-02","test":"TEST-63BCAEFB8ADC0AAEAF5E-R153-02","status":"NotRun"},{"requirement":"REQ-63BCAEFB8ADC0AAEAF5E-R193-01","test":"TEST-63BCAEFB8ADC0AAEAF5E-R193-01","status":"NotRun"},{"requirement":"REQ-63BCAEFB8ADC0AAEAF5E-R195-01","test":"TEST-63BCAEFB8ADC0AAEAF5E-R195-01","status":"NotRun"},{"requirement":"REQ-63BCAEFB8ADC0AAEAF5E-R196-01","test":"TEST-63BCAEFB8ADC0AAEAF5E-R196-01","status":"NotRun"},{"requirement":"REQ-63BCAEFB8ADC0AAEAF5E-R196-02","test":"TEST-63BCAEFB8ADC0AAEAF5E-R196-02","status":"NotRun"},{"requirement":"REQ-63BCAEFB8ADC0AAEAF5E-R196-03","test":"TEST-63BCAEFB8ADC0AAEAF5E-R196-03","status":"NotRun"},{"requirement":"REQ-63BCAEFB8ADC0AAEAF5E-R233-01","test":"TEST-63BCAEFB8ADC0AAEAF5E-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact public descriptor versus handle API inventory and feature selection."}
r195_review: {"disposition":"EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["EXT0-BOOL-DESC: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-extension-api/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-extension-api/src/lib.rs` · **Owner:** [extension-api authority](../../../docs/implementation/crates/extension-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F53](../../../docs/implementation/features/F53.md), [F63](../../../docs/implementation/features/F63.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the extension-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for extension-api; bind declared sibling modules (capability, compatibility, extension, lifecycle, manifest, permission, portable_function, version), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Extension identity and pure execution (R081)

Keep manifest inspection and typed candidate construction inert; export no constructor capable of forging an activated handle from inspection output. Minimal build without a qualified sandbox still parses declared inert metadata if supported but must refuse executable profile activation.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**DescribeExtensionArtifact(inert signed metadata, supported profile registry, bounded inspection grant) → candidate description or refusal.** Decode only admitted metadata before constructing immutable output. Valid inspection does not open a sandbox or issue an executable capability; unknown critical feature yields unsupported and frees inspection state without loading code.

## Paired interface R092 · U10

[Integration rule U10](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u10) · [Counterpart](../../../crates/samueldb-registry/src/lib.contract.md).

**U10 consumer ← Registry Library (crates/samueldb-registry/src/lib.rs).** Accept ScopedDescriptorView for inspection only and recheck the exact caller profile; an inspected extension still cannot execute without qualified binding. Minimal profile can render inert security-reviewed metadata only if supported, otherwise refuse before loading runtime and dispose inspected view.

## Implementation acceptance R097-OPS-12

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D12.** An approved metadata-only profile may inspect inert artifact capabilities with zero sandbox starts. Request evaluation using that view where the optional runtime is unqualified: unsupported before resource admission and no process/native fallback. A manifest inspection pass is not runtime success evidence.

## End-to-end schedule R101-O08-2

[Implementation schedule O08](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o08) · [Step 1](../../../crates/samueldb-registry/src/compatibility.contract.md#end-to-end-schedule-r101-o08-1) · [Step 3](../../../crates/samueldb-extension-api/src/capability.contract.md#end-to-end-schedule-r101-o08-3). Documentary acceptance only; not executed.

**O08 · Inspect boundary only.** Export typed artifact description from current authorized metadata and supported projection; passed compatibility cannot itself produce an invoking method. An unqualified optional candidate remains inspectable only where allowed, with zero sandbox calls and no retained executable capability.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Artifact inspection sign-off.** Export approved immutable artifact metadata from a qualified inspection fixture and compare independent runtime counters before/after. Attempt execute through inert candidate description with unqualified profile; zero sandbox/native factories or executable handles. Drop metadata leases, record inspection success separately from runtime readiness.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Expose inert ExtensionManifest inspection separately from qualified PluginState, HostCapability and FuelBudget paths. Require registry and security evidence before optional execution; public description is received by inspection tooling only and cannot furnish an invoking handle. If execution profile is unqualified, reject without sandbox/host startup or native compatibility branch.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unsupported critical artifact form refuses even metadata if unsafe to interpret; compatible inert description still cannot open an unqualified executable provider. Release inspection refs without grant. A supported qualified runtime requires separate activation and current scope before retrying an executable request; do not silently invoke an alternate native or host path.

## Master clause reconciliation R120 M29-014

[Pinned master clause M29-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1253-L1253) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m29-014). Reviewed-partial; design only, runtime NotRun.

Keep exported stable typed extension surface deliberately narrower than host implementation: inert descriptors, scoped qualified handles and bounded state are separate. Provider addition must not require exposing root runtime internals or silently changing existing canonical storage/transaction semantics. Unsupported optional capabilities remain disabled and cannot be compiled in as a privileged fallback under the common façade.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional extension facade does not gate G1-V direct profile. Qualify inert inspection separately from PEX1 or qualified invocation, verifying zero host startup on import and refusal of unapproved evaluator. Leave unsupported paths disabled without native fallback, and require later exact artifact/profile closure and current permissions before widening public surface.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Existing registry/types/core/security/resource/error seams may supply qualified artifacts, grants and bounded state. Do not add concrete storage, network runtime or native module dependencies to activate unsupported profiles through the facade. Absent live qualified binding, metadata remains inert and executable interface refuses.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Extension facade worksheet.** Minimal non-executing profile may inspect existing approved inert manifest schema with scoped metadata. Ask executable invocation from that alone: no evaluator or sandbox startup, independently observed, and no runtime/admission handle. Capture actual build features/effective exports separately from runtime proof; fixture does not qualify optional native loading or hosted extensions.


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
| Interfaces | L1: Rust contract: crates/samueldb-extension-api/src/lib.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | L77: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L35: literal candidate | Review context |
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
| REQ-63BCAEFB8ADC0AAEAF5E-813FFB0E44 | 12 | requirement_group |
| REQ-63BCAEFB8ADC0AAEAF5E-6D2BA34116 | 17 | requirement_group |
| TEST-63BCAEFB8ADC0AAEAF5E-A2E94225D0 | 22 | evidence_group |
| TEST-63BCAEFB8ADC0AAEAF5E-E3641F06A0 | 55 | evidence_group |
| TEST-63BCAEFB8ADC0AAEAF5E-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/extension-api.md](../../../docs/implementation/crates/extension-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: **DescribeExtensionArtifact(inert signed metadata, supported profile registry, bounded inspection grant) → candidate description or refusal.** Decode only admitted metadata before constructing immutable output. Valid inspection does not open a sandbox or issue an executable capability; unknown critical feature yields unsupported and frees inspection state without loading code. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for extension-api; bind declared sibling modules (capability, compatibility, extension, lifecycle, manifest, permission, portable_function, version), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-63BCAEFB8ADC0AAEAF5E-813FFB0E44, REQ-63BCAEFB8ADC0AAEAF5E-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: **Dependency/authority guard:** Existing registry/types/core/security/resource/error seams may supply qualified artifacts, grants and bounded state. Do not add concrete storage, network runtime or native module dependencies to activate unsupported profiles through the facade. Absent live qualified binding, metadata remains inert and executable interface refuses.; existing IDs TEST-63BCAEFB8ADC0AAEAF5E-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: **Failure decisions:** Unsupported critical artifact form refuses even metadata if unsafe to interpret; compatible inert description still cannot open an unqualified executable provider. Release inspection refs without grant. A supported qualified runtime requires separate activation and current scope before retrying an executable request; do not silently invoke an alternate native or host path. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: **Extension facade worksheet.** Minimal non-executing profile may inspect existing approved inert manifest schema with scoped metadata. Ask executable invocation from that alone: no evaluator or sandbox startup, independently observed, and no runtime/admission handle. Capture actual build features/effective exports separately from runtime proof; fixture does not qualify optional native loading or hosted extensions.; existing IDs TEST-63BCAEFB8ADC0AAEAF5E-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-63BCAEFB8ADC0AAEAF5E-813FFB0E44, REQ-63BCAEFB8ADC0AAEAF5E-6D2BA34116 and existing verification identifiers TEST-63BCAEFB8ADC0AAEAF5E-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

DescribeExtensionArtifact exposes bounded inert metadata; private runtime and capability constructors remain internal.

Controlling and related design paths: [manifest.contract.md](manifest.contract.md) · [capability.contract.md](capability.contract.md) · [extension.contract.md](extension.contract.md).

### Normative behaviour and paired acceptance

**REQ-63BCAEFB8ADC0AAEAF5E-R153-01.** Inspection of artifact descriptors MUST NOT start execution or grant a host capability.

**TEST-63BCAEFB8ADC0AAEAF5E-R153-01 (NotRun; verifies REQ-63BCAEFB8ADC0AAEAF5E-R153-01).** NotRun: Inspect a qualified descriptor with metadata-only grant; assert descriptor visible but no sandbox instance or method handle exists.

**REQ-63BCAEFB8ADC0AAEAF5E-R153-02.** Façade MUST NOT expose unsupported provider implementations through broad re-exports or import side effects.

**TEST-63BCAEFB8ADC0AAEAF5E-R153-02 (NotRun; verifies REQ-63BCAEFB8ADC0AAEAF5E-R153-02).** NotRun: Compile planned minimal feature configuration, query unsupported provider and verify it is unavailable without any native bridge or loading attempt.

### Applicability and remaining decisions

Public façade is intentionally smaller than implementation module namespace.

**Open before D4:** Export inventory and actual minimal feature unit graph remain to be verified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Separate public inert artifact descriptors from invocable handles. Descriptor parsing and validation may produce evidence but cannot be used to synthesize loans, activate host, or bypass lifecycle admission; actual callable surface is selected only by exact declared profile.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [extension.contract.md](extension.contract.md) · [manifest.contract.md](manifest.contract.md).

**REQ-63BCAEFB8ADC0AAEAF5E-R193-01.** The descriptor surface must not express or expose active execution authority.

**TEST-63BCAEFB8ADC0AAEAF5E-R193-01 (NotRun; verifies REQ-63BCAEFB8ADC0AAEAF5E-R193-01).** Inspect an artifact descriptor for an unavailable host and serialize allowed metadata: zero execution, host/connections or capability issuance; attempt to invoke metadata alone fails.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact public descriptor versus handle API inventory and feature selection..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### EXT0-BOOL-DESC selected local contract

Own passive selected module surface for version/manifest/compatibility/capability/pure_validation/pure_eval/portable_function/extension. Local typed fixture inspection or Boolean evaluation only. No lifecycle, permission, registry, host, foreign ABI, serialization, runtime grant or effectful callback. Export only local typed values, not proof constructors or scratch internals.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md) · [181-pure-extension-budgets-and-determinism.md](../../../docs/implementation/181-pure-extension-budgets-and-determinism.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [183-pure-extension-evidence-and-boundaries.md](../../../docs/implementation/183-pure-extension-evidence-and-boundaries.md) · [manifest.contract.md](manifest.contract.md) · [version.contract.md](version.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [capability.contract.md](capability.contract.md) · [pure_validation.contract.md](pure_validation.contract.md) · [pure_eval.contract.md](pure_eval.contract.md) · [portable_function.contract.md](portable_function.contract.md) · [extension.contract.md](extension.contract.md).

**REQ-63BCAEFB8ADC0AAEAF5E-R195-01.** Façade MUST expose only closed capability-free descriptor/Boolean scope and no active-host path.

**TEST-63BCAEFB8ADC0AAEAF5E-R195-01 (NotRun; verifies REQ-63BCAEFB8ADC0AAEAF5E-R195-01).** Inspect matching descriptor then eval valid graph through selected local typed path; cannot activate registration, execute foreign effect or fabricate durable receipt. Invalid graph not silently retried.

**Design handoff disposition:** EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-extension-api/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): EXT0-BOOL-DESC. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-63BCAEFB8ADC0AAEAF5E-R196-01.** Preserve exact approved role crates/samueldb-extension-api/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-63BCAEFB8ADC0AAEAF5E-R196-01 (NotRun; verifies REQ-63BCAEFB8ADC0AAEAF5E-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-extension-api/src/lib.contract.md membership and scope EXT0-BOOL-DESC with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Only selected EXT1 façade routes private transition planning and two independent permission-proposal reducers. No execution, manifest verification, mutable registry or opaque live capability surface; not EXT0 and no automatic effect profile.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lifecycle.contract.md](lifecycle.contract.md) · [permission.contract.md](permission.contract.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md).

**REQ-63BCAEFB8ADC0AAEAF5E-R196-02.** EXT1 root MUST expose only proposal types and selected reducers, never actual artifact permission/activation constructor.

**TEST-63BCAEFB8ADC0AAEAF5E-R196-02 (NotRun; verifies REQ-63BCAEFB8ADC0AAEAF5E-R196-02).** EXT1-LIB: active candidate proposal cannot invoke Boolean fixture or provider; separate EXT0 graph unchanged; stale permission proposal has no artifact entry-point.

**Design handoff disposition:** EXT1-METADATA-PLAN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. ext0-bool-desc -> tests/integration/policy_extension_profiles.rs (relative ../../../tests/integration/policy_extension_profiles.rs).

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [policy_extension_profiles.contract.md](../../../tests/integration/policy_extension_profiles.contract.md).

**REQ-63BCAEFB8ADC0AAEAF5E-R196-03.** crates/samueldb-extension-api/src/lib.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-63BCAEFB8ADC0AAEAF5E-R196-03 (NotRun; verifies REQ-63BCAEFB8ADC0AAEAF5E-R196-03).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/policy_extension_profiles.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 233 — Independent EXT0 and EXT1 selected local façades

**REQ-63BCAEFB8ADC0AAEAF5E-R233-01.** Default off; exact ext0-bool-desc and ext1-metadata-plan mutually exclusive. EXT0 normal nine roles, EXT1 normal three roles, no external/normal/dev/build dependency, no runtime artifact or effect authority. Named four approved EXT0 private test children only under cfg(test); preserve actual module paths, no public proof constructor or combined union. Scratch-only Cargo harness verifies this selected graph while repository Cargo root/lock remain unchanged and unactivated.

**TEST-63BCAEFB8ADC0AAEAF5E-R233-01 (NotRun; verifies REQ-63BCAEFB8ADC0AAEAF5E-R233-01).** Inspect normal versus test dep-info and metadata for exact role sets, zero deps, default-off compilation, combined-selector refusal; both independent tests and strict Clippy. No production runtime or workspace release claim.

Prior approved design body preserved. Local selected test evidence is tracked separately from design traceability; no production profile, registry, deployment or repository build activation follows.
