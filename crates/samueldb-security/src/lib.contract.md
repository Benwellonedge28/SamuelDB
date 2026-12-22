---
document_id: "SDB-DOC-FCDD48502AC6CA333DC8"
title: "Rust contract: crates/samueldb-security/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-security/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/lib.contract.md"
implementation_path: "crates/samueldb-security/src/lib.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-FCDD48502AC6CA333DC8-813FFB0E44","REQ-FCDD48502AC6CA333DC8-6D2BA34116","REQ-FCDD48502AC6CA333DC8-R153-01","REQ-FCDD48502AC6CA333DC8-R153-02","REQ-FCDD48502AC6CA333DC8-R162-01","REQ-FCDD48502AC6CA333DC8-R195-01","REQ-FCDD48502AC6CA333DC8-R196-01"]
test_ids: ["TEST-FCDD48502AC6CA333DC8-A2E94225D0","TEST-FCDD48502AC6CA333DC8-9FC8F8A341","TEST-FCDD48502AC6CA333DC8-FCECD3959D","TEST-FCDD48502AC6CA333DC8-R153-01","TEST-FCDD48502AC6CA333DC8-R153-02","TEST-FCDD48502AC6CA333DC8-R162-01","TEST-FCDD48502AC6CA333DC8-R195-01","TEST-FCDD48502AC6CA333DC8-R196-01"]
referenced_requirement_ids: ["F21","F22","F23","F70","P099"]
prior_document_sha256: "104edc5e6f5b9a878f34ce35dfa70f0a39d4fcd75fc1f857f7dec463d06879e8"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a39e754a29dda02a0f9c076f3cc690972306eb94fc536b2db4a9bf03c90b7ceb"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-FCDD48502AC6CA333DC8-813FFB0E44","REQ-FCDD48502AC6CA333DC8-6D2BA34116"],"dependency":["TEST-FCDD48502AC6CA333DC8-FCECD3959D"],"verification":["TEST-FCDD48502AC6CA333DC8-FCECD3959D"]}}
paired_requirement_tests: [{"requirement":"REQ-FCDD48502AC6CA333DC8-R153-01","test":"TEST-FCDD48502AC6CA333DC8-R153-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R153-02","test":"TEST-FCDD48502AC6CA333DC8-R153-02","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R162-01","test":"TEST-FCDD48502AC6CA333DC8-R162-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R195-01","test":"TEST-FCDD48502AC6CA333DC8-R195-01","status":"NotRun"},{"requirement":"REQ-FCDD48502AC6CA333DC8-R196-01","test":"TEST-FCDD48502AC6CA333DC8-R196-01","status":"NotRun"}]
r195_review: {"disposition":"SEC0-FACT-PROJECTION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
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
