---
document_id: "SDB-DOC-FCDD48502AC6CA333DC8"
title: "Rust contract: crates/samueldb-security/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 22
package_revision: 252
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/lib.contract.md"
implementation_path: "crates/samueldb-security/src/lib.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-FCDD48502AC6CA333DC8-813FFB0E44","REQ-FCDD48502AC6CA333DC8-6D2BA34116","REQ-FCDD48502AC6CA333DC8-R153-01","REQ-FCDD48502AC6CA333DC8-R153-02","REQ-FCDD48502AC6CA333DC8-R162-01","REQ-FCDD48502AC6CA333DC8-R195-01","REQ-FCDD48502AC6CA333DC8-R196-01","REQ-FCDD48502AC6CA333DC8-R215-01","REQ-FCDD48502AC6CA333DC8-R216-01","REQ-FCDD48502AC6CA333DC8-R219-01","REQ-FCDD48502AC6CA333DC8-R220-01","REQ-FCDD48502AC6CA333DC8-R220-02","REQ-FCDD48502AC6CA333DC8-R221-01","REQ-FCDD48502AC6CA333DC8-R221-02","REQ-FCDD48502AC6CA333DC8-R223-01","REQ-FCDD48502AC6CA333DC8-R225-01","REQ-FCDD48502AC6CA333DC8-R235-01","REQ-FCDD48502AC6CA333DC8-R241-01","REQ-FCDD48502AC6CA333DC8-R243-01","REQ-FCDD48502AC6CA333DC8-R249-01","REQ-FCDD48502AC6CA333DC8-R250-01","REQ-FCDD48502AC6CA333DC8-R251-01","REQ-FCDD48502AC6CA333DC8-R252-01"]
test_ids: ["TEST-FCDD48502AC6CA333DC8-A2E94225D0","TEST-FCDD48502AC6CA333DC8-9FC8F8A341","TEST-FCDD48502AC6CA333DC8-FCECD3959D","TEST-FCDD48502AC6CA333DC8-R153-01","TEST-FCDD48502AC6CA333DC8-R153-02","TEST-FCDD48502AC6CA333DC8-R162-01","TEST-FCDD48502AC6CA333DC8-R195-01","TEST-FCDD48502AC6CA333DC8-R196-01","TEST-FCDD48502AC6CA333DC8-R215-01","TEST-FCDD48502AC6CA333DC8-R216-01","TEST-FCDD48502AC6CA333DC8-R219-01","TEST-FCDD48502AC6CA333DC8-R220-01","TEST-FCDD48502AC6CA333DC8-R220-02","TEST-FCDD48502AC6CA333DC8-R221-01","TEST-FCDD48502AC6CA333DC8-R221-02","TEST-FCDD48502AC6CA333DC8-R223-01","TEST-FCDD48502AC6CA333DC8-R225-01","TEST-FCDD48502AC6CA333DC8-R235-01","TEST-FCDD48502AC6CA333DC8-R241-01","TEST-FCDD48502AC6CA333DC8-R243-01","TEST-FCDD48502AC6CA333DC8-R249-01","TEST-FCDD48502AC6CA333DC8-R250-01","TEST-FCDD48502AC6CA333DC8-R251-01","TEST-FCDD48502AC6CA333DC8-R252-01"]
referenced_requirement_ids: ["F21","F22","F23","F70","P099"]
prior_document_sha256: "1076f62d8877d38bff7a4fdf73cd4d277fd5d716550b57c6073319befc24929a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a39e754a29dda02a0f9c076f3cc690972306eb94fc536b2db4a9bf03c90b7ceb"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-FCDD48502AC6CA333DC8-813FFB0E44","REQ-FCDD48502AC6CA333DC8-6D2BA34116"],"dependency":["TEST-FCDD48502AC6CA333DC8-FCECD3959D"],"verification":["TEST-FCDD48502AC6CA333DC8-FCECD3959D"]}}
paired_requirement_tests: [{"requirement":"REQ-FCDD48502AC6CA333DC8-R153-01","test":"TEST-FCDD48502AC6CA333DC8-R153-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R153-02","test":"TEST-FCDD48502AC6CA333DC8-R153-02","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R162-01","test":"TEST-FCDD48502AC6CA333DC8-R162-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R195-01","test":"TEST-FCDD48502AC6CA333DC8-R195-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R196-01","test":"TEST-FCDD48502AC6CA333DC8-R196-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R215-01","test":"TEST-FCDD48502AC6CA333DC8-R215-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R216-01","test":"TEST-FCDD48502AC6CA333DC8-R216-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R219-01","test":"TEST-FCDD48502AC6CA333DC8-R219-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R220-01","test":"TEST-FCDD48502AC6CA333DC8-R220-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R220-02","test":"TEST-FCDD48502AC6CA333DC8-R220-02","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R221-01","test":"TEST-FCDD48502AC6CA333DC8-R221-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R221-02","test":"TEST-FCDD48502AC6CA333DC8-R221-02","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R223-01","test":"TEST-FCDD48502AC6CA333DC8-R223-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R225-01","test":"TEST-FCDD48502AC6CA333DC8-R225-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R235-01","test":"TEST-FCDD48502AC6CA333DC8-R235-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R241-01","test":"TEST-FCDD48502AC6CA333DC8-R241-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R243-01","test":"TEST-FCDD48502AC6CA333DC8-R243-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R249-01","test":"TEST-FCDD48502AC6CA333DC8-R249-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R250-01","test":"TEST-FCDD48502AC6CA333DC8-R250-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R251-01","test":"TEST-FCDD48502AC6CA333DC8-R251-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R252-01","test":"TEST-FCDD48502AC6CA333DC8-R252-01","status":"NotRun"}]
r195_review: {"disposition":"SEC0-FACT-PROJECTION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
r219_prior_document_sha256: "5422714640f46c9264cbb189bfc9f1c8cc1524a27af56951f2e797be0619ff42"
r220_prior_document_sha256: "83174e7ecd509364beda0ab82bb8a987f51d62ed9185bc769d0727fe0ef6849f"
r249_prior_document_sha256: "035f6c4af5ca5c2cace705a1b8d26265b3bc4a8901fe604c8708dcc5cdf97a81"
r250_prior_document_sha256: "707401fa5a504b31628097071f5316c6c6285e591769d7ddbed5b39fbd7bd15f"
r251_prior_document_sha256: "a60ccbc593043f4846962cbb0bb16430dace70a89d1ae4a6d1231355aeb6bc2d"
---

# Rust contract: crates/samueldb-security/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-security/src/lib.rs` · **Owner:** [security authority](../../../docs/implementation/crates/security.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F22](../../../docs/implementation/features/F22.md), [F23](../../../docs/implementation/features/F23.md), [F70](../../../docs/implementation/features/F70.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the security boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for security; bind declared sibling modules (audit, authorization, classification, encryption, key_management, masking, permission, policy, principal, privacy and other declared peers), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Owned harnesses and deterministic assurance (R081)

Export structured decisions and checked admission handles, not public constructors for certified identity, policy release or bypass tokens. A policy evaluation result cannot authorize a differently scoped operation. Verify the public façade preserves the latest required checks without exposing private facts or switching to permissive behavior on unsupported profiles.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M20-001](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m20-001).

Bind required verification and admission policy before any backend access; no empty provider registry, unsupported feature selection or test helper may imply permissive semantics. Test minimal embedding with an unavailable required security provider and expect typed refusal before opening or reporting protected facts, without claiming production identity activation for synthetic modes.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**InspectSecurityDescriptor(current authorized snapshot, requested safe projection, budget) → inert scope and policy description.** Keep descriptor shape parse separate from session/permission constructors. An inspection can display the allowed policy revision; a forged policy record with identical fields cannot create a grant. Never start credential lookup by importing the façade.

## Paired interface R093 · U09

[Integration rule U09](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u09) · [Counterpart](../../../crates/samueldb-security/src/authorization.contract.md).

**U09 consumer ← Security Authorization (crates/samueldb-security/src/authorization.rs).** Keep inert descriptor inspection separate from borrowing opaque authority context. Even visible context summary plus a caller-provided role cannot reconstruct the grant. Reject wrong scope before provider borrowing and release references without side effects.

## Implementation acceptance R097-OPS-26

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D26.** Declared profile may inspect redacted security metadata without starting credential resolution. Supplying an allowed policy descriptor as proof of apply authority gives no execution context and results in zero provider use. Release descriptor pins; public façades must not allow raw grants to be reconstructed from diagnostic fields.

## End-to-end schedule R102-O04-1

[Implementation schedule O04](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#o04) · [Step 2](../../../crates/samueldb-governance/src/private_releases.contract.md#end-to-end-schedule-r102-o04-2) · [Step 3](../../../crates/samueldb-observability/src/lib.contract.md#end-to-end-schedule-r102-o04-3). Documentary acceptance only; not executed.

**O04 · Prepare scoped release evidence.** Supply only allowed policy/profile description and a checked owner authorization context through separate admission path for exact privacy template, audience and domain. Inert security summary or inspection entitlement is not a privacy-spend grant. Stale context fails before private sample acquisition and releases security references.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Security façade sign-off.** Use compile/export and owner-call checks to distinguish inert policy/identity inspection from opaque grants. Approved projected policy revision may render, but reconstructing superficially identical values cannot satisfy current authority or acquire a provider lease. Track zero authorized dispatch and released inspection context on refusal.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Expose PrincipalContext, AuthorizationDecision, KeyCustodian and AuthenticatedEnvelope along qualified scoped pathways, not constructors for trusted identity from decoded metadata. Security owner passes checked authority to service/runtime queries and private evidence stays behind projection. Missing current authority/profile refuses before use; façade import cannot open custody or authenticate.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Inert policy or identity inspection cannot satisfy PrincipalContext or current authorization requirements; return nondisclosing refusal and do not obtain custody/provider loan. If scope expires before projection, release private view and render no stale facts. Retry only through exact authority/generation owner and supported projection, not reconstructed public metadata.

## Master clause reconciliation R119 M53-021

[Pinned master clause M53-021](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3061-L3061) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m53-021). Reviewed-partial; design only, runtime NotRun.

Application policy and database authorization are complementary, not interchangeable. The database owns scoped decision/tenant controls and cannot embed business-specific approval rules or grant write authority simply because a consumer claims it checked them. An approved consumer action still needs current database context; a generic engine permit does not certify business correctness or end-user approval.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

**Release relevance:** The G1-V first profile requires only admitted typed local scope, not remote authentication or protected custody. Verify façade exposes inert facts separately from scoped authority and no startup on import. Missing proof disables affected hosted/protected capabilities without falling back to anonymous identity; requalify exact owner/context path before any public enablement claim.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Expose PrincipalContext, AuthorizationDecision, KeyCustodian and AuthenticatedEnvelope from allowed security seams; no direct CLI, client, protocol, catalog or transaction-owner import to turn inert descriptions into grants. Caller receives already qualified scoped evidence only. Missing current identity/custody authority stays refused; no ready session or writer capability may be inferred.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Inspect actual allowed exports/qualified crate closure and exercise G1-V local instantiation with transport, credential, and key-custody factories instrumented. They must stay unused; constructing descriptor-shaped metadata cannot mint a scoped grant. Store selected exports, approved synthetic scope observations and unsupported mode output; no protected or hosted claim follows from build success.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L41: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L1: Rust contract: crates/samueldb-security/src/lib.rs | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R126 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-FCDD48502AC6CA333DC8-813FFB0E44 | 12 | requirement_group |
| REQ-FCDD48502AC6CA333DC8-6D2BA34116 | 17 | requirement_group |
| TEST-FCDD48502AC6CA333DC8-A2E94225D0 | 22 | evidence_group |
| TEST-FCDD48502AC6CA333DC8-9FC8F8A341 | 61 | evidence_group |
| TEST-FCDD48502AC6CA333DC8-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: **InspectSecurityDescriptor(current authorized snapshot, requested safe projection, budget) → inert scope and policy description.** Keep descriptor shape parse separate from session/permission constructors. An inspection can display the allowed policy revision; a forged policy record with identical fields cannot create a grant. Never start credential lookup by importing the façade. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for security; bind declared sibling modules (audit, authorization, classification, encryption, key_management, masking, permission, policy, principal, privacy and other declared peers), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-FCDD48502AC6CA333DC8-813FFB0E44, REQ-FCDD48502AC6CA333DC8-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R130; L96: **Dependency/authority guard:** Expose PrincipalContext, AuthorizationDecision, KeyCustodian and AuthenticatedEnvelope from allowed security seams; no direct CLI, client, protocol, catalog or transaction-owner import to turn inert descriptions into grants. Caller receives already qualified scoped evidence only. Missing current identity/custody authority stays refused; no ready session or writer capability may be inferred.; existing IDs TEST-FCDD48502AC6CA333DC8-FCECD3959D | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: **Failure decisions:** Inert policy or identity inspection cannot satisfy PrincipalContext or current authorization requirements; return nondisclosing refusal and do not obtain custody/provider loan. If scope expires before projection, release private view and render no stale facts. Retry only through exact authority/generation owner and supported projection, not reconstructed public metadata. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R131; L102: **First-build evidence:** Inspect actual allowed exports/qualified crate closure and exercise G1-V local instantiation with transport, credential, and key-custody factories instrumented. They must stay unused; constructing descriptor-shaped metadata cannot mint a scoped grant. Store selected exports, approved synthetic scope observations and unsupported mode output; no protected or hosted claim follows from build success.; existing IDs TEST-FCDD48502AC6CA333DC8-FCECD3959D | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-FCDD48502AC6CA333DC8-813FFB0E44, REQ-FCDD48502AC6CA333DC8-6D2BA34116 and existing verification identifiers TEST-FCDD48502AC6CA333DC8-FCECD3959D are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

InspectSecurityDescriptor exposes only authorized inert metadata; actual authority contexts are separately obtained through gated modules.

Controlling and related design paths: [authorization.contract.md](authorization.contract.md) · [policy.contract.md](policy.contract.md) · [principal.contract.md](principal.contract.md).

### Normative behaviour and paired acceptance

**REQ-FCDD48502AC6CA333DC8-R153-01.** An inert policy descriptor MUST NOT reconstruct opaque authorization context.

**TEST-FCDD48502AC6CA333DC8-R153-01 (NotRun; verifies REQ-FCDD48502AC6CA333DC8-R153-01).** NotRun: Obtain approved policy summary and fabricate identical external record with role; assert no owner-use grant or key loan.

**REQ-FCDD48502AC6CA333DC8-R153-02.** Minimal façade import MUST NOT activate provider or perform ambient credential lookup.

**TEST-FCDD48502AC6CA333DC8-R153-02 (NotRun; verifies REQ-FCDD48502AC6CA333DC8-R153-02).** NotRun: Load planned minimal namespace, inspect supported metadata, assert zero credential network requests and unsupported provider remains unavailable.

### Applicability and remaining decisions

Public exports must remain owner-local and separate metadata from capability constructors.

**Open before D4:** Actual export allowlist and feature compile evidence remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 157 — G1-V semantic reconciliation

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `authorization.rs`, `lib.rs`, `permission.rs`, `policy.rs`, `principal.rs`. Exclude from this cell: `audit.rs`, `classification.rs`, `encryption.rs`, `key_management.rs`, `key_registry.rs`, `masking.rs`, `policy_admin.rs`, `policy_expression.rs`, `policy_fence.rs`, `privacy.rs`, `retention.rs`, `share_grant.rs`. Opaque local synthetic principal and explicit scoped permission/policy authorization only. No credential lookup, hosted issuer, protected custody, remote masking, key handling, or live-policy activation. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [security.md](../../../docs/implementation/crates/security.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [authorization.contract.md](authorization.contract.md) · [permission.contract.md](permission.contract.md) · [policy.contract.md](policy.contract.md) · [principal.contract.md](principal.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `authorization.rs`, `lib.rs`, `permission.rs`, `policy.rs`, `principal.rs`. Exclude from this cell: `audit.rs`, `classification.rs`, `encryption.rs`, `key_management.rs`, `key_registry.rs`, `masking.rs`, `policy_admin.rs`, `policy_expression.rs`, `policy_fence.rs`, `privacy.rs`, `retention.rs`, `share_grant.rs`. Role: Explicit provisioned synthetic local principal, scoped policy0 and actions, deny cross-scope lookup/effects, original-scope Resolve authority; no hosted/auth expression/crypto. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [authorization.contract.md](authorization.contract.md) · [permission.contract.md](permission.contract.md) · [policy.contract.md](policy.contract.md) · [principal.contract.md](principal.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Archive-id1 retains authorization, permission, policy, principal and lib only. Exact current synthetic source backup, isolated destination and historical lookup scope are checked through those existing owners before private input/read and again before publishing a scoped result. Later historical state is never disclosed from private extent validation; the backup facade applies authorized output projection. The general privacy/audit/retention/policy expression and protected-key modules are not activated (their contracts may state broader negative boundaries). No new hosted credential, archive promotion or share grant authority.

Controlling design references: [authorization.contract.md](authorization.contract.md) · [permission.contract.md](permission.contract.md) · [restore.contract.md](../../samueldb-backup/src/restore.contract.md).

**REQ-FCDD48502AC6CA333DC8-R162-01.** Archive mode3 security facade MUST restrict exposed scopes to existing current synthetic authorization and never infer archive or writer authority from old policy metadata.

**TEST-FCDD48502AC6CA333DC8-R162-01 (NotRun; verifies REQ-FCDD48502AC6CA333DC8-R162-01).** NotRun: valid historical archived principal but current scope denied; no archive result or later receipt detail, and no privacy/policy-expression or protected provider initialized.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 195 — Candidate design closure

For SEC0-FACT-PROJECTION alone, select only this façade and policy_expression/classification/masking leaves; local typed entry can return private predicate fact, handling observation or typed Omitted/Absent/Null/Unsigned projection. No active principal, policy, grant, host, crypto, transaction, resource or external Error route. This independent default-off selector does not add modules to G1-V, policy0, P1R1 or AUTH1. Existing scoped authority remains unchanged.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [policy_expression.contract.md](policy_expression.contract.md) · [classification.contract.md](classification.contract.md) · [masking.contract.md](masking.contract.md).

**REQ-FCDD48502AC6CA333DC8-R195-01.** Façade MUST keep sterile local facts disjoint from actual policy or grant constructors.

**TEST-FCDD48502AC6CA333DC8-R195-01 (NotRun; verifies REQ-FCDD48502AC6CA333DC8-R195-01).** Inspect valid predicate and projection through selected fixture route; no conversion to Permit or actual user result, no other source unit selected. G1-V graph alone lacks all three added leaves.

**Design handoff disposition:** SEC0-FACT-PROJECTION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

SEC1 private façade only routes local typed predecessor, fence state, privacy/share/retention planning and unsigned audit metadata; no public grants or real protected data, no actual AUTH1/SEC0/crypto provider graph. Existing security scopes unchanged.

KEY0 distinct standalone façade exports only private scalar custody metadata plans and exact identity-resolution dispositions. No real key handle, encryption module, provider, wrapper codec or cross-scope authority; SEC1 and existing protected profiles not enabled by this feature.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [policy_admin.contract.md](policy_admin.contract.md) · [policy_fence.contract.md](policy_fence.contract.md) · [privacy.contract.md](privacy.contract.md) · [share_grant.contract.md](share_grant.contract.md) · [retention.contract.md](retention.contract.md) · [audit.contract.md](audit.contract.md) · [174-auth1-live-revocation-and-publication.md](../../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [172-auth1-permission-and-policy-decision.md](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [309-governance-publication-fence-reconciliation.md](../../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [286-p048-signed-audit-records.md](../../../docs/implementation/286-p048-signed-audit-records.md) · [key_management.contract.md](key_management.contract.md) · [key_registry.contract.md](key_registry.contract.md) · [169-p1r1-key-registry-and-rotation.md](../../../docs/implementation/169-p1r1-key-registry-and-rotation.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md).

**REQ-FCDD48502AC6CA333DC8-R196-01.** SEC1 root MUST isolate private metadata records from authority-grant or durable commit/publication representations. KEY0 façade must keep local plans disjoint from real custody handles.

**TEST-FCDD48502AC6CA333DC8-R196-01 (NotRun; verifies REQ-FCDD48502AC6CA333DC8-R196-01).** SEC1-LIB: local audit or transfer observation cannot construct AUTH1 grant, remote release or protected root receipt; other selected profiles unchanged. KEY0-LIB: positive rotation plan cannot be passed as active key or used to encrypt; no protected encoder reachable.

**Design handoff disposition:** SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 215 — Separate inert Q0 declarations from live authority

**REQ-FCDD48502AC6CA333DC8-R215-01.** Export only owner-local typed inert field-policy metadata and explicit borrowed opaque field preauthorization under existing selected G1-V library surface. Neither these additions nor their import activate `q0-reference`, TypedQuery capability admission, new dependency edge, storage lookup, hosted issuer or result publication. Actual grant finality needs original attempt/pin and independently ordered Core gate. Public wire formats, protected security, credential handling and other unselected modes remain excluded.

**TEST-FCDD48502AC6CA333DC8-R215-01.** Actual selected Security unit/doctest build exercises the finite role distinctions, opaque principal and non-cloneable preauthorization. The standalone exact original Core/Registry invocation fixture checks absent optional policy and authorized roles, with no provider reads. Default-off and broader runtime/hosted acceptance are separate; whole Q0 acceptance remains NotRun.

This scoped local implementation candidate does not qualify the complete Q0 profile or alter previous source/path/owner decisions. Broad runtime evidence remains NotRun.


## Revision 216 — Static Q0-only attempt authorization export

**REQ-FCDD48502AC6CA333DC8-R216-01.** Expose only `AuthorizedQ0AttemptFields` through explicitly selected `q0-read-extension`; all existing G1-V owner-local inert declarations/preauthorization remain unchanged. The additional export is opaque, scoped, non-cloneable field authorization for a qualified Core attempt, not scan ownership, public typed query dispatch, host issuer, credential provider, security policy engine, result builder, attempt settlement or final release. Default-off/G1-V-only build MUST NOT expose this new wrapper. No edge or optional external runtime profile is activated implicitly.

**TEST-FCDD48502AC6CA333DC8-R216-01.** Selected compile-fail test checks attempt field grant is not Clone; explicit selected build exercises the exact owner boundary, and default-off/G1-V-only closure must retain absence of the new attempt export. Actual broader runtime and production acceptance remain NotRun.

This refinement applies only to the approved explicitly selected static synthetic Q0 owner. Existing G1-V semantics, document identities and unqualified profiles remain unchanged.


## Revision 219 — exact local AGG0 aggregate authority

**REQ-FCDD48502AC6CA333DC8-R219-01.** The facade MUST expose Q0AggregateFieldRequest and AuthorizedQ0AggregateAttemptFields only under existing q0-read-extension. The inert AggregateOperand role and with_aggregate_rights may be declared through the ordinary local host policy types without granting or activating an operation; old constructor aggregate facts default false. Existing Q0FieldRequest and AuthorizedQ0AttemptFields retain their types and API. No new crate dependency or feature selection, serialization format, provider or permission authority is introduced by the facade.

**TEST-FCDD48502AC6CA333DC8-R219-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Security compiled and passed warnings-as-errors Clippy for the explicit q0-read-extension and ordinary g1-v selection, with the scope-distinct proof compile-fail doctests and policy unit tests recorded on their owners. Integrated host/build qualification remains separate; broad runtime NotRun.

This amendment applies only to the approved local typed AGG0 selector and same original Q0 final gate. Prior clauses remain intact; GROUP0, SQL/SDL aggregate syntax, durable modes, remote policy, cryptography, provider and hosted activation remain outside scope.


## Revision 220 — exact local GROUP0 Security owner

**REQ-FCDD48502AC6CA333DC8-R220-01.** Under existing q0-read-extension expose only distinct inert Q0GroupedFieldRequest and opaque AuthorizedQ0GroupedAttemptFields proof; no new crate, package edge or active profile from the facade. Inert GroupingKey and with_grouped_rights extend declared host policy but cannot mint authority. Prior Q0/AGG0 types remain stable.

**TEST-FCDD48502AC6CA333DC8-R220-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Security selected q0-read-extension and ordinary g1-v compiled under warnings-as-errors lint; selected unit and privacy doctests passed. Runtime remains independently scoped.

This amendment applies only to the approved local typed GROUP0 selector and the same original Q0 final gate. Prior owner clauses and other selectors remain intact; no new format, provider, hosting, policy issuer or general production qualification.


## Revision 220 — exact local Q0-ORDER1 Security owner

**REQ-FCDD48502AC6CA333DC8-R220-02.** Under existing q0-read-extension expose only distinct inert Q0OrderFieldRequest and opaque AuthorizedQ0OrderAttemptFields proof. Inert RankingKey and with_order_rights extend declared policy without enabling a runtime or granting any rights. Original Q0/AGG0 types and package edges unchanged.

**TEST-FCDD48502AC6CA333DC8-R220-02 (NotRun for full acceptance; scoped executed evidence recorded separately).** Security selected q0-read-extension and ordinary g1-v compiled with warnings-as-errors lint; selected policy and compile-negative doctests passed. Actual host and final transfer qualification remain separate.

This amendment applies only to the approved local typed Q0-ORDER1 selector and the same original Q0 final gate. Prior owner clauses and other selectors remain intact; no new format, provider, hosting, policy issuer or general production qualification.


## Revision 221 — SQL-J1 Security facade

**REQ-FCDD48502AC6CA333DC8-R221-01.** Export JoinRole, Q0JoinRoleGrant, Q0JoinFieldGrant, Q0JoinFieldUse and Q0JoinFieldUses as inert host facts. Under the existing q0-read-extension expose distinct Q0JoinFieldRequest and opaque AuthorizedQ0JoinAttemptFields only. No public constructor or serialization for authorization, no new dependency edge or default feature, no cross-class conversion.

**TEST-FCDD48502AC6CA333DC8-R221-01 (NotRun for full acceptance; scope-specific evidence separate).** Selected-feature compile-negative controls reject ordinary proof conversion and private witness extraction; default and G1-V-only build checks preserve feature boundaries.

Applies only to the selected local synthetic volatile scope, preserving prior contracts. No production, durable, remote, credential, cryptographic or hosted activation.


## Revision 221 — SDL-K1 Security facade

**REQ-FCDD48502AC6CA333DC8-R221-02.** Expose AuthorizedK1Point under the existing q0-read-extension, with actual proof issuance conditional on the exact registered point class. When K1 registration is not selected the Core class check is false; the API cannot authorize an unrelated read. Existing declarative Q0FieldPolicy carrier retains independent default-false K1 rights, not a dynamic provider or any new capability.

**TEST-FCDD48502AC6CA333DC8-R221-02 (NotRun for full acceptance; scope-specific evidence separate).** Selected compile-negative controls reject conversion and raw witness extraction, and base/selected Clippy checks exercise no new dependency edge. Full production qualification remains NotRun.

Applies only to the selected local synthetic volatile scope, preserving prior contracts. No production, durable, remote, credential, cryptographic or hosted activation.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-FCDD48502AC6CA333DC8-R223-01.** Expose only the exact existing R160 source role set through the new distinct selector. Shared native structural algorithms reuse existing source; volatile-specific methods require original volatile owner permits which must not be issued by the mode3 cell, and neither the compiled module set nor those methods establish mode3 durable authority. The new mode3-only owner interfaces are scoped structural/proposal roles, not recovered root admission.

**TEST-FCDD48502AC6CA333DC8-R223-01 (verifies REQ-FCDD48502AC6CA333DC8-R223-01).** Independent d1c-id1 and original G1-V build/test, exact compiled role audit; real mode3 logical mutation, provider and recovery remain NotRun. Actual integrated evidence is recorded separately.


## Rev225 selected D1C-ID1 authority prerequisite

REQ-FCDD48502AC6CA333DC8-R225-01: Expose separate durable permission, policy, principal and authorization projections under d1c-id1; volatile or query authority does not substitute for them.

TEST-FCDD48502AC6CA333DC8-R225-01: Exercise selected profile and prior independent profiles, including scope mismatch and incomplete/invalid observation controls applicable to this owner. Exact local run evidence is retained separately; full durable integration and physical recovery acceptance remain NotRun.

## Revision 235 — Actual independently gated Security owner façades

**REQ-FCDD48502AC6CA333DC8-R235-01.** Apply previously tested planned selector patch to select exact SEC0/SEC1/KEY0 local metadata roles independently. Explicit incompatible selector refusal, no mixing live profiles, no encryption or actual policy/key authority. Existing G1V/Q0/D1C exports preserved.

**TEST-FCDD48502AC6CA333DC8-R235-01 (NotRun; verifies REQ-FCDD48502AC6CA333DC8-R235-01).** All three sterile selected profile tests with exact existing owners, prior live-scoped test controls unchanged; no callable key material or new capability.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.


## Revision 241 — Private fixture boundary

**REQ-FCDD48502AC6CA333DC8-R241-01.** Historical policy fixture remains private cfg(test) within authorization.rs. No export, callable API, public token or live policy factory; do not conflate with existing D1C Get/Scan. Core registered history attempt and common release gate remain held.

**TEST-FCDD48502AC6CA333DC8-R241-01 (NotRun documentary obligation; verifies REQ-FCDD48502AC6CA333DC8-R241-01).** Compile-negative import of fixture permit; existing D1C and ordinary library unchanged.

Earlier contract body preserved. Actual local verification evidence is tracked separately; no production qualification.


## Revision 243 — Historical fixture public-to-selected-host only

**REQ-FCDD48502AC6CA333DC8-R243-01.** Export distinct inert HistoricalFixtureRights and HistoricalFixturePolicy shapes, move-only original counted HistoricalPointFixtureAuthority and borrowed noncloneable HistoricalPointFixturePermit only in historical-point-policy-fixture. These names cannot serve as live authorization, source qualification, Core release witness or new capability. Prior exports unchanged.

**TEST-FCDD48502AC6CA333DC8-R243-01 (NotRun documentary obligation; verifies REQ-FCDD48502AC6CA333DC8-R243-01).** Compile-negative direct construction and cloning; fixture isolated graph and ordinary baseline.

Older contract body preserved. Local scoped actual verification evidence is separate; no production qualification.

### Rev249 — selected derived equality-only fixture interface

**REQ-FCDD48502AC6CA333DC8-R249-01.** Under the existing default-off historical-point-policy-fixture selector, export only the inert explicit comparison policy/right set, the move-only exact derived permission and opaque selected Core terminal marker alias. The marker alone is not entitlement; no ordinary comparison publication, provider activation, dependency edge, production history policy or general result API is added. All prior selectors remain independent. The Security permission verifies original both scopes/current rights, exact answer backing and genuine terminal marker; the static host owns the Boolean semantic and postterminal checked custody.

**TEST-FCDD48502AC6CA333DC8-R249-01 (NotRun documentary obligation).** Selected fixture owner unit, strict lint and actual external paired host; compile-negative cloning of the new permission, default-off and ordinary D1C checks. Actual paired refusal and positive marker paths must remain fixture-only, not ordinary result authority.

### Rev250 — inert source policy metadata and selected private point terminal interface

**REQ-FCDD48502AC6CA333DC8-R250-01.** Under existing D1C selector export only HistoricalSourceCoordinates, HistoricalReadPolicy, HistoricalReadRequest and the independently default-denied HistoricalPointRights vocabulary as inert metadata, not ordinary runtime authorization. Existing selected historical fixture aliases preserve source compatibility; under its existing default-off selector export opaque Core point terminal provenance alias and exact selected authorization/custody methods. Core remains sole terminal gate, Security returns no data, Query and actual static provider host independently verify semantic result and checked retention release/settlement. No new dependency or runtime profile, no production history authority or encryption.

**TEST-FCDD48502AC6CA333DC8-R250-01 (NotRun documentary obligation).** Ordinary D1C and selected fixture tests/strict lint, existing G1V and default-off build, actual external open identity and selected terminal fixture; no ordinary data authority inferred.

### Rev251 — inert restore scope interface under existing D1C profile

**REQ-FCDD48502AC6CA333DC8-R251-01.** Export only separate inert metadata mode/source/target/cut/governance coordinates, independent role rights/policies/request and exact scope compatibility reducer under existing D1C-ID1 selector. No ordinary restore/public export, target create/import/relocate writer, source exclusion, policy administration, new dependencies, selectors, action IDs or credential activation. Actual original open source basis remains non-authoritative prerequisite; target issuance and qualified mode-specific gates held.

**TEST-FCDD48502AC6CA333DC8-R251-01 (NotRun documentary obligation).** D1C matrix and actual original open source-basis control, ordinary history/live rights fixtures and existing default-off/G1V profile checks. No runtime provider or write activation.


## Revision 252 — Explicit selected B1 policy export

**REQ-FCDD48502AC6CA333DC8-R252-01.** Only existing default-off historical-point-policy-fixture exports HistoricalB1FixtureSourcePolicy and explicit B1 authority binding. Independent scoped expected metadata, not physical proof or public authorization. H1 and B1 gates remain distinct and ordinary production release held. No new dependency or selector.

**TEST-FCDD48502AC6CA333DC8-R252-01 (NotRun in design; verifies REQ-FCDD48502AC6CA333DC8-R252-01).** Selected external B1 linked host exercises exact expected source and permission gate; ordinary selected H1 prior profile still compiles and preserves refusal. Scoped evidence separate.

## Rev258 exact selected private policy surface

Only `private-staging-settlement-fixture` exposes the inert `PrivateSettlementScope`, independently provisioned `PrivateSettlementPolicy`, explicit `PrivateSettlementRights`, and non-copyable `BoundPrivateSettlementPolicy`. Binding requires the actual original Core selected invocation and original DurablePrincipal; this is not a new ordinary action, source/archive entitlement, writer or settlement receipt. Owner checks and physical/accounting settlement remain separate. Verify default-off isolation, selected compilation, opaque construction refusal and actual selected static host.

## Rev259 private execution surface

Only the explicit successor fixture exposes `PrivateExecutionScope`, `PrivateExecutionPolicy`, `PrivateExecutionRights` and `BoundPrivateExecutionPolicy`. Inert prior handoff metadata reused without transferring old policy or credentials. The opaque policy requires genuine S5 permit bound to exact current successor and original root; no ordinary API, writer, receipt, or execution activation. Actual dispatch needs independent future current attempt and further authorization.

## Rev260 selected actual dispatch security

Only explicit dispatch fixture exports opaque `PrivateDispatchAuthorization`; it borrows the genuine current private dispatch permit and previously bound independently current successor policy. Prepared preflight is not effect authorization. DispatchPending one-use issuance plus exact immediate pre-effect and post-effect current rechecks are required. It cannot publish, prove a file barrier/terminal, or authorize an ordinary operation. Actual unknown effects remain original Core/Registry/Transaction owner responsibility.

## Rev261 independent postterminal policy

Selected `PrivatePostterminalRights`, `PrivatePostterminalScope`, `PrivatePostterminalPolicy` and opaque `BoundPrivatePostterminalPolicy` expose only current exact authorization prerequisites for the genuine local recovered row owner and its separately selected private retirement. They do not expose data, establish physical or semantic replay, settle Resource, admit the next operation, or publish an ordinary Model root. Prior execution rights are not interchangeable. Unknown and denial never rewrite a known original commit, infer cleanup or authorize replacement/retry.

## Rev262 independent whole-plan review

Selected `PrivatePlanReviewRights`, `PrivatePlanReviewScope`, `PrivatePlannedReview`, `PrivatePlanReviewPolicy` and opaque `BoundPrivatePlanReviewPolicy` distinguish exact current complete-vs-remaining classification from prior recovery, retirement or future dispatch. Actual independently compared full source-map plan, exact retired claim/root, native current complete bytes and full typed roster observation must match independently reviewed scope. This is not an authority to continue writing, release, publish or infer an unknown outcome.

## Rev263 independent next-owner qualification

Selected `PrivateNextOwnerRights`, `PrivateNextOwnerScope`, `PrivateNextOwnerPolicy` and opaque `BoundPrivateNextOwnerPolicy` verify separately current exact nonserving successor qualification of the first remaining immutable original plan stage. Prior complete/remaining review, settlement, recovery, retirement and dispatch rights cannot convert. Full actual current physical observation and typed Transaction plan are independently required. No actual dispatch, ordinary writer, receipt, release, publication or production admission.

## Rev264 second private dispatch boundary

Expose only the selected independent dispatch right, exact current dispatch scope and policy, opaque rooted binding, and one-use dispatch authorization. Previous qualification cannot grant dispatch. No ordinary access, public receipt, publication or production activation.
