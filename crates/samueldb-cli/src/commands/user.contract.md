---
document_id: "SDB-DOC-C8F41C8C53AF87465AE9"
title: "Rust contract: crates/samueldb-cli/src/commands/user.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-cli/src/commands/user.rs"
contract_level: 4
design_path: "crates/samueldb-cli/src/commands/user.contract.md"
implementation_path: "crates/samueldb-cli/src/commands/user.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C8F41C8C53AF87465AE9-813FFB0E44","REQ-C8F41C8C53AF87465AE9-6D2BA34116","REQ-C8F41C8C53AF87465AE9-R154-01","REQ-C8F41C8C53AF87465AE9-R154-02","REQ-C8F41C8C53AF87465AE9-R193-01","REQ-C8F41C8C53AF87465AE9-R195-01","REQ-C8F41C8C53AF87465AE9-R196-01","REQ-C8F41C8C53AF87465AE9-R196-02","REQ-C8F41C8C53AF87465AE9-R235-01"]
test_ids: ["TEST-C8F41C8C53AF87465AE9-A2E94225D0","TEST-C8F41C8C53AF87465AE9-8B424E012D","TEST-C8F41C8C53AF87465AE9-65BCA1FC25","TEST-C8F41C8C53AF87465AE9-R154-01","TEST-C8F41C8C53AF87465AE9-R154-02","TEST-C8F41C8C53AF87465AE9-R193-01","TEST-C8F41C8C53AF87465AE9-R195-01","TEST-C8F41C8C53AF87465AE9-R196-01","TEST-C8F41C8C53AF87465AE9-R196-02","TEST-C8F41C8C53AF87465AE9-R235-01"]
referenced_requirement_ids: ["F20","F26","F55","F58","P099"]
prior_document_sha256: "0ed57245ac535d3a45c7771c91c95eb9983c7389a7a0ad91b00c5b9541a2e7e2"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2214e38ca7f7d739e9603c88395ecb3a6a21cd13a751343844704fcf106b6738"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C8F41C8C53AF87465AE9-813FFB0E44","REQ-C8F41C8C53AF87465AE9-6D2BA34116"],"dependency":["TEST-C8F41C8C53AF87465AE9-65BCA1FC25"],"verification":["TEST-C8F41C8C53AF87465AE9-65BCA1FC25"]}}
paired_requirement_tests: [{"requirement":"REQ-C8F41C8C53AF87465AE9-R154-01","test":"TEST-C8F41C8C53AF87465AE9-R154-01","status":"NotRun"},{"requirement":"REQ-C8F41C8C53AF87465AE9-R154-02","test":"TEST-C8F41C8C53AF87465AE9-R154-02","status":"NotRun"},{"requirement":"REQ-C8F41C8C53AF87465AE9-R193-01","test":"TEST-C8F41C8C53AF87465AE9-R193-01","status":"NotRun"},{"requirement":"REQ-C8F41C8C53AF87465AE9-R195-01","test":"TEST-C8F41C8C53AF87465AE9-R195-01","status":"NotRun"},{"requirement":"REQ-C8F41C8C53AF87465AE9-R196-01","test":"TEST-C8F41C8C53AF87465AE9-R196-01","status":"NotRun"},{"requirement":"REQ-C8F41C8C53AF87465AE9-R196-02","test":"TEST-C8F41C8C53AF87465AE9-R196-02","status":"NotRun"},{"requirement":"REQ-C8F41C8C53AF87465AE9-R235-01","test":"TEST-C8F41C8C53AF87465AE9-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact identity-management command representation, owner policy-admin interfaces and privacy error projection."}
r195_review: {"disposition":"CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["CLI0-CATALOG: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cli/src/commands/user.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cli/src/commands/user.rs` · **Owner:** [cli authority](../../../../docs/implementation/crates/cli.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F20](../../../../docs/implementation/features/F20.md), [F26](../../../../docs/implementation/features/F26.md), [F55](../../../../docs/implementation/features/F55.md), [F58](../../../../docs/implementation/features/F58.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated user identity, tenant and role binding context → scoped principal data

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Resolve verified current auth and policy; never treat caller-provided tenant or display name as authority

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Denied/Expired when identity or required attributes missing

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Expired/mismatched tenant user cannot enumerate another scope
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Separate lookup authorization from role mutation authorization; bind mutation to a verified subject ID and expected binding revision. Duplicate display name is ambiguous; stale revocation may not remove a newer binding.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M25-005](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m25-005), [M25-006](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m25-006).

Model role binding and permission grant as separately authorized admin effects with expected policy revision. A user allowed to enumerate roles cannot reassign one by submitting the same visible binding projection. Compare resulting policy revision and resolved receipt, not a successful CLI request status.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**SubmitRoleBinding(target stable subject ID, exact binding operation, current revision, action grant) → policy receipt or conflict.** Validate the actor's ability to perform the proposed grant/revoke independently from inspection. A permitted same-revision grant acts once; display alias reused for another subject creates no mutation. Drop subject lookup handles before reporting.

## Paired interface R089 · O11

[Integration rule O11](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o11) · [Counterpart](../../../../crates/samueldb-security/src/policy_admin.contract.md).

**O11 producer → Security Policy Admin (crates/samueldb-security/src/policy_admin.rs).** Send inert typed proposal with exact stable subject binding, canonical change identity, expected revision and admitted action scope. A display alias alone grants no subject selection. Drop temporary user lookups after proposal preparation; there is no role change until owner decision.

## Implementation acceptance R095-OPS-06

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B06.** Two scoped subject records share display label S and distinct stable IDs. Exact authorized change for ID A at expected revision updates A only. Alias-only change or unauthorized apply under inspection grant causes zero dispatch and returns no details about hidden matches. Typed result lookup releases subject handles.

## End-to-end schedule R101-O02-1

[Implementation schedule O02](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o02) · [Step 2](../../../../crates/samueldb-security/src/permission.contract.md#end-to-end-schedule-r101-o02-2) · [Step 3](../../../../crates/samueldb-security/src/policy_admin.contract.md#end-to-end-schedule-r101-o02-3). Documentary acceptance only; not executed.

**O02 · Prepare role request.** Bind grant/revoke for exact stable subject and expected binding revision; scope approval independently of display lookup. Same alias across two subjects is insufficient to mutate either. Return one inert proposal or refusal, closing lookup refs without policy changes.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Role management sign-off.** Resolve distinct stable subject identities sharing an alias and capture independent security owner binding records. An authorized exact-ID change mutates only the named binding; alias-only or inspect-only permission yields no writes and no scoped existence detail beyond allowed projection. Close all subject-related lookup refs.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Start from verified stable subject and scope through approved owner-facing adapter; convert grant/revoke intent into exact scoped proposal with current binding revision. Apply requires its own authorization and actual owner result; read listing does not supply either. Ambiguous alias, changed policy or stale binding refuses before mutation without trying another subject.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Ambiguous alias or inspect-only entitlement gives no binding dispatch, releases lookups and reveals no hidden matches. A concurrent policy revision invalidates exact approved change before CAS; obtain new scoped approval and current evidence. If committed submission may already exist and response is lost, resolve original operation instead of applying role change again.

## Master clause reconciliation R118 M25-005

[Pinned master clause M25-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1165-L1165) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m25-005). Reviewed-partial; design only, runtime NotRun.

Role-management proposals shall distinguish binding to stable subject/role identity and revision from editing descriptive names. Apply must compare exact approved role-binding delta at live policy generation, with grant and revoke separate permissions. Ambiguous subject alias or changed role membership semantics invalidates cached preview and cannot retarget or widen a qualified owner request.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Admin role and binding editing are optional, not part of first G1-V synthetic principal admission. Need actual scoped actor/target evidence, grant/revoke-specific authorization and stable subject plus expected-revision checks. Missing evidence disables mutation rather than using alias or local operator status; verify owner policy transition independently from inspection privileges.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Resolve authorized scoped user change via existing client/core and owner-facing interfaces; no new direct security, policy registry or transaction dependency to change roles. CLI owns requested stable-ID and preview rendering only. Missing exact authorization/owner stance blocks apply, preserving nondisclosure and avoiding alias fallback.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**Admin role worksheet.** Under independently qualified scoped admin owner, two stable synthetic subjects share name but one exact approved role operation applies to specified ID/revision. Alias-only or stale predecessor cases produce no CAS/role change. Record independent before/after effective bindings and receipt/disclosure witnesses with fixture identities, not protected subjects. Inspection and render permissions alone do not qualify role mutation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L47: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C8F41C8C53AF87465AE9-813FFB0E44 | 12 | requirement_group |
| REQ-C8F41C8C53AF87465AE9-6D2BA34116 | 17 | requirement_group |
| TEST-C8F41C8C53AF87465AE9-A2E94225D0 | 22 | evidence_group |
| TEST-C8F41C8C53AF87465AE9-8B424E012D | 61 | evidence_group |
| TEST-C8F41C8C53AF87465AE9-65BCA1FC25 | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: **SubmitRoleBinding(target stable subject ID, exact binding operation, current revision, action grant) → policy receipt or conflict.** Validate the actor's ability to perform the proposed grant/revoke independently from inspection. A permitted same-revision grant acts once; display alias reused for another subject creates no mutation. Drop subject lookup handles before reporting. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Resolve verified current auth and policy; never treat caller-provided tenant or display name as authority; existing IDs REQ-C8F41C8C53AF87465AE9-813FFB0E44, REQ-C8F41C8C53AF87465AE9-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R127; L96: **Dependency/authority guard:** Resolve authorized scoped user change via existing client/core and owner-facing interfaces; no new direct security, policy registry or transaction dependency to change roles. CLI owns requested stable-ID and preview rendering only. Missing exact authorization/owner stance blocks apply, preserving nondisclosure and avoiding alias fallback.; existing IDs TEST-C8F41C8C53AF87465AE9-65BCA1FC25 | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R114; L78: **Failure decisions:** Ambiguous alias or inspect-only entitlement gives no binding dispatch, releases lookups and reveals no hidden matches. A concurrent policy revision invalidates exact approved change before CAS; obtain new scoped approval and current evidence. If committed submission may already exist and response is lost, resolve original operation instead of applying role change again. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R132; L102: **Admin role worksheet.** Under independently qualified scoped admin owner, two stable synthetic subjects share name but one exact approved role operation applies to specified ID/revision. Alias-only or stale predecessor cases produce no CAS/role change. Record independent before/after effective bindings and receipt/disclosure witnesses with fixture identities, not protected subjects. Inspection and render permissions alone do not qualify role mutation.; existing IDs TEST-C8F41C8C53AF87465AE9-65BCA1FC25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C8F41C8C53AF87465AE9-813FFB0E44, REQ-C8F41C8C53AF87465AE9-6D2BA34116 and existing verification identifiers TEST-C8F41C8C53AF87465AE9-65BCA1FC25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

CLI user command adapter from verified authentication and current scoped role binding.

Controlling and related design paths: [cli.md](../../../../docs/implementation/crates/cli.md).

### Normative behaviour and paired acceptance

**REQ-C8F41C8C53AF87465AE9-R154-01.** MUST refuse tenant scope selection based solely on caller argument or matching display name; owner verification is required

**TEST-C8F41C8C53AF87465AE9-R154-01 (NotRun; verifies REQ-C8F41C8C53AF87465AE9-R154-01).** NotRun: authenticate tenant A then pass tenant B with same user display name; assert no B membership enumeration

**REQ-C8F41C8C53AF87465AE9-R154-02.** MUST handle expired identity as denial without returning hidden principal existence through fallback lookup

**TEST-C8F41C8C53AF87465AE9-R154-02 (NotRun; verifies REQ-C8F41C8C53AF87465AE9-R154-02).** NotRun: present expired credential for known and unknown scoped users; compare visible denial shape and assert no principal records

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Resolve identity administration target through the existing authoritative tenant/principal binding before staging changes; the selector text is never the target identifier. Present approval, predecessor generation and proposed changes as references to Security's own decision rather than applying locally.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [policy_admin.contract.md](../../../samueldb-security/src/policy_admin.contract.md) · [share_grant.contract.md](../../../samueldb-security/src/share_grant.contract.md).

**REQ-C8F41C8C53AF87465AE9-R193-01.** A user command must bind exact principal identity and predecessor policy generation on dispatch.

**TEST-C8F41C8C53AF87465AE9-R193-01 (NotRun; verifies REQ-C8F41C8C53AF87465AE9-R193-01).** Two principals have identical display name in distinct tenants. A scoped admin supplies the other tenant's identifier; owner request withheld and no second lookup revealing existence.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact identity-management command representation, owner policy-admin interfaces and privacy error projection..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### CLI0-CATALOG selected local contract

Own static discriminator user, exact ordered mode enum list [Inspect, Preview, Apply], capability category IdentityAdmin, executable=false. For successful catalog parse of user describe return that descriptor; no external inputs beyond the already parsed group. No tenant or principal identity; owner scopes remain required. Fixed static view, no dynamic descriptors, owner call or effect grammar.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [backup.contract.md](backup.contract.md) · [cluster.contract.md](cluster.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [restore.contract.md](restore.contract.md) · [schema.contract.md](schema.contract.md) · [status.contract.md](status.contract.md) · [mod.contract.md](mod.contract.md) · [lib.contract.md](../lib.contract.md) · [output.contract.md](../output.contract.md).

**REQ-C8F41C8C53AF87465AE9-R195-01.** The user static shape MUST match its exact named modes and category, while remaining inert and never acting as owner authorization.

**TEST-C8F41C8C53AF87465AE9-R195-01 (NotRun; verifies REQ-C8F41C8C53AF87465AE9-R195-01).** Fixture user describe returns [Inspect, Preview, Apply] and IdentityAdmin; executable=false; user apply (or inspect) returns UnsupportedVerb at parser and never enters this leaf or owner dispatch.

**Design handoff disposition:** CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cli/src/commands/user.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLI0-CATALOG. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C8F41C8C53AF87465AE9-R196-01.** Preserve exact approved role crates/samueldb-cli/src/commands/user.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C8F41C8C53AF87465AE9-R196-01 (NotRun; verifies REQ-C8F41C8C53AF87465AE9-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cli/src/commands/user.contract.md membership and scope CLI0-CATALOG with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

CLI1 presents the existing user group descriptor without changing its modes or capability category. Static descriptor must carry executable=false regardless of OS invocation. It is not an owner request, current target, stage or activation.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [mod.contract.md](mod.contract.md) · [backup.contract.md](backup.contract.md) · [cluster.contract.md](cluster.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [restore.contract.md](restore.contract.md) · [schema.contract.md](schema.contract.md) · [status.contract.md](status.contract.md) · [output.contract.md](../output.contract.md) · [main.contract.md](../main.contract.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md).

**REQ-C8F41C8C53AF87465AE9-R196-02.** CLI1 inherited commands/user role MUST preserve its CLI0 catalog-only authority and exact output boundary.

**TEST-C8F41C8C53AF87465AE9-R196-02 (NotRun; verifies REQ-C8F41C8C53AF87465AE9-R196-02).** CLI1-INHERIT-commands-user: compare this exact role result against original CLI0 descriptor/parse behavior; native caller cannot widen it or turn metadata into a dispatch; unchanged selected library alone remains valid.

**Design handoff disposition:** CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Exact static user catalogue descriptor

**REQ-C8F41C8C53AF87465AE9-R235-01.** Only the selected closed user group maps to IdentityAdmin and exact ordered Inspect/Preview/Apply mode slice. The descriptor is immutable, executable=false, never a real operation or grant; no provider or raw caller input.

**TEST-C8F41C8C53AF87465AE9-R235-01 (NotRun; verifies REQ-C8F41C8C53AF87465AE9-R235-01).** All nine native selected catalogue groups are compared to exact group/category/mode order including user, no executable path.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
