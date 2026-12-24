---
document_id: "SDB-DOC-0948EFBA3FECAE51825A"
title: "Rust contract: crates/samueldb-extension-api/src/capability.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-extension-api/src/capability.rs"
contract_level: 4
design_path: "crates/samueldb-extension-api/src/capability.contract.md"
implementation_path: "crates/samueldb-extension-api/src/capability.rs"
parent_contract: "docs/implementation/crates/extension-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0948EFBA3FECAE51825A-813FFB0E44","REQ-0948EFBA3FECAE51825A-6D2BA34116","REQ-0948EFBA3FECAE51825A-R153-01","REQ-0948EFBA3FECAE51825A-R153-02","REQ-0948EFBA3FECAE51825A-R193-01","REQ-0948EFBA3FECAE51825A-R195-01","REQ-0948EFBA3FECAE51825A-R196-01","REQ-0948EFBA3FECAE51825A-R233-01"]
test_ids: ["TEST-0948EFBA3FECAE51825A-A2E94225D0","TEST-0948EFBA3FECAE51825A-880BE89DB8","TEST-0948EFBA3FECAE51825A-B42D054B72","TEST-0948EFBA3FECAE51825A-R153-01","TEST-0948EFBA3FECAE51825A-R153-02","TEST-0948EFBA3FECAE51825A-R193-01","TEST-0948EFBA3FECAE51825A-R195-01","TEST-0948EFBA3FECAE51825A-R196-01","TEST-0948EFBA3FECAE51825A-R233-01"]
referenced_requirement_ids: ["F53","F63","P099"]
prior_document_sha256: "0896a55b3d399a5dda91cdcdb226648777256e69483f24e2682579cbfa6eeb53"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f5d56dabf8160bc5d42917a1011035244d6988b4cd6fafe68e8d161fdcf2530e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-0948EFBA3FECAE51825A-813FFB0E44","REQ-0948EFBA3FECAE51825A-6D2BA34116"],"dependency":["TEST-0948EFBA3FECAE51825A-B42D054B72"],"verification":["TEST-0948EFBA3FECAE51825A-B42D054B72"]}}
paired_requirement_tests: [{"requirement":"REQ-0948EFBA3FECAE51825A-R153-01","test":"TEST-0948EFBA3FECAE51825A-R153-01","status":"NotRun"},{"requirement":"REQ-0948EFBA3FECAE51825A-R153-02","test":"TEST-0948EFBA3FECAE51825A-R153-02","status":"NotRun"},{"requirement":"REQ-0948EFBA3FECAE51825A-R193-01","test":"TEST-0948EFBA3FECAE51825A-R193-01","status":"NotRun"},{"requirement":"REQ-0948EFBA3FECAE51825A-R195-01","test":"TEST-0948EFBA3FECAE51825A-R195-01","status":"NotRun"},{"requirement":"REQ-0948EFBA3FECAE51825A-R196-01","test":"TEST-0948EFBA3FECAE51825A-R196-01","status":"NotRun"},{"requirement":"REQ-0948EFBA3FECAE51825A-R233-01","test":"TEST-0948EFBA3FECAE51825A-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact opaque loan and capability registry types plus host qualification."}
r195_review: {"disposition":"EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["EXT0-BOOL-DESC: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-extension-api/src/capability.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-extension-api/src/capability.rs` · **Owner:** [extension-api authority](../../../docs/implementation/crates/extension-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F53](../../../docs/implementation/features/F53.md), [F63](../../../docs/implementation/features/F63.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Caller authorization, scoped resource grant and candidate export requests → opaque permitted method handles

This file operates inside the extension-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Intersect required scopes/capabilities with host policy; deny ambient network/files/keys/clock/entropy; bind handles to invocation/session epochs and meter independently of guest-reported counters.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
CapabilityDenied; StaleHandle; FuelExhausted; HostEffectUnsupported.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Guest asks for undeclared file/path access and no handle is created; replay-sensitive execution cannot acquire entropy; an expired host handle rejects.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Hard extension revocation with persistent dependents (R073)

Required executable semantics or decoding that has no currently qualified provider returns a scoped dependency-unavailable outcome, before index evaluation or mutation. Do not disable constraints, accept new generated columns without evaluation, or substitute a different comparator. Inert canonical material remains independently readable where current policy allows.

## Extension identity and pure execution (R081)

Return only the intersection of invoked method, declared effect and current host entitlement. Require handle owner, invocation generation and resource meter to match on each use, rather than treating retained handle possession as authority. A handle copied into a later invocation fails before host dispatch even for the same principal.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M29-005](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m29-005), [M29-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m29-006).

Compression and encryption provider descriptors do not confer access to stored cleartext or key material. Only qualified storage authority can request a bounded operation under the named generation and confidentiality policy. If required crypto evidence is absent, refuse open; do not invoke compression or no-op encryption as substitution.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M22-010](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m22-010).

Reject imported host methods outside the invocation's explicit capability intersection before execution. Expose no arbitrary file, process, environment, network or raw memory handles to this profile. A candidate that declares no imports but reaches an undeclared host method must trap without host-side effect.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**BorrowHostPort(activated method, pinned invocation/runtime generation, current grant, child budget) → owned capability loan or refusal.** Verify both declared and requested effect, then reserve resources before exposing the scoped port. Reusing the loan after invocation end rejects without dispatch; host budget accounting remains independent of guest-reported usage.

## Paired interface R089 · O06

[Integration rule O06](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o06) · [Counterpart](../../../crates/samueldb-registry/src/provider.contract.md).

**O06 consumer ← Registry Provider (crates/samueldb-registry/src/provider.rs).** A qualified port is a prerequisite, not a guest entitlement. Check same invocation, declared and granted effect, current generation and child budget before lending one scoped method handle. Valid qualified read loan releases on scope exit; same loan reused in a later invocation refuses before host dispatch.

## Implementation acceptance R095-OPS-11

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B11.** Invocation I has qualified pure context and one approved host-port method only if the optional method profile is explicitly enabled in the fixture. Valid method can borrow one bounded lease; sibling method or same lease in invocation J refuses before host dispatch. Return resource loan once on exit; no native fallback or ambient additional privileges.

## End-to-end schedule R101-O08-3

[Implementation schedule O08](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o08) · [Step 1](../../../crates/samueldb-registry/src/compatibility.contract.md#end-to-end-schedule-r101-o08-1) · [Step 2](../../../crates/samueldb-extension-api/src/lib.contract.md#end-to-end-schedule-r101-o08-2). Documentary acceptance only; not executed.

**O08 · Borrow only live approved invocation.** After independent activation and current invocation entitlement, borrow matching scoped approved port under finite resource grant. Description, a prior invocation's loan, or wrong effect fails before host dispatch; release candidate port/grant on refusal and end, and do not activate or upgrade optional profiles.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Host-port sign-off.** Optional admitted fixture binds a loan to exact active artifact, invocation, scope/effect and resource grant. Instrument actual host method execution separately. Transfer a valid loan to a second invocation or request a non-entitled method and require zero dispatch with all borrowed quotas retired. Guest-observed return status alone does not prove isolation.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Require activated PluginState with exact declared method, current invocation scope and security-approved purpose before reserving delegated resource budget and issuing narrow HostCapability. Use existing registry port evidence only as prerequisite, not guest entitlement. Missing qualification or grant refuses before host use; pure profile gains no ambient file/clock/network or native fallback.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Capability request outside declared effect or current invocation grant refuses before host dispatch; release provisional child resources and do not borrow ambient host methods. Reusing an expired loan in another invocation cannot reactivate it. Subsequent valid invocation needs exact current binding, scope and reserved budget; dropping shared transport alone does not undo a separately admitted effect.

## Master clause reconciliation R118 M22-004

[Pinned master clause M22-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1102-L1102) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m22-004). Reviewed-partial; design only, runtime NotRun.

Declared capabilities are a prospective upper bound on effects, separate from qualified host surfaces and active invocation permissions. A declaration for row reads cannot be used as an implied grant to read files, source credentials or previous invocation state. Match exact declared operation and live invocation grant before lending each resource; missing host capability fails without elevating or emulating via ambient access.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Host-capability loans are optional and outside G1-V; qualified PEX1 pure evaluation advertises no ambient host access. Require approved exact effect/invocation profile and stale/foreign-loan refusal at real provider boundary before any additional loan. Leave unqualified entirely disabled, not exposing raw host handles, native fallback, or registration-derived execution before requalification.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Use admitted registry port evidence plus security/resource inputs to narrow scoped HostCapability; no platform, socket, foreign runtime or storage implementation imports to implement denied host methods. Missing effect qualification/current grant yields no loan or fallback. Capability ownership remains per invocation, not implied by manifest or past registration.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Host capability scope worksheet.** Under separately admitted optional fixture, request one exactly qualified method under live invocation I with bounded loan. A second invocation J presents I's loan or different method permission; independently instrument host execution, expecting one valid call and zero unauthorized calls plus loan cleanup. Pure PEX1 must not gain this host-effect qualification.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-extension-api/src/capability.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L39: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L83: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L95: Release qualification relevance R124 | Review section |
| Observability | L71: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0948EFBA3FECAE51825A-813FFB0E44 | 12 | requirement_group |
| REQ-0948EFBA3FECAE51825A-6D2BA34116 | 17 | requirement_group |
| TEST-0948EFBA3FECAE51825A-A2E94225D0 | 22 | evidence_group |
| TEST-0948EFBA3FECAE51825A-880BE89DB8 | 71 | evidence_group |
| TEST-0948EFBA3FECAE51825A-B42D054B72 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/extension-api.md](../../../docs/implementation/crates/extension-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L48–53, Implementation handoff R086; L52: **BorrowHostPort(activated method, pinned invocation/runtime generation, current grant, child budget) → owned capability loan or refusal.** Verify both declared and requested effect, then reserve resources before exposing the scoped port. Reusing the loan after invocation end rejects without dispatch; host budget accounting remains independent of guest-reported usage. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Intersect required scopes/capabilities with host policy; deny ambient network/files/keys/clock/entropy; bind handles to invocation/session epochs and meter independently of guest-reported counters.; existing IDs REQ-0948EFBA3FECAE51825A-813FFB0E44, REQ-0948EFBA3FECAE51825A-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L102–107, Dependency and authority boundary R127; L106: **Dependency/authority guard:** Use admitted registry port evidence plus security/resource inputs to narrow scoped HostCapability; no platform, socket, foreign runtime or storage implementation imports to implement denied host methods. Missing effect qualification/current grant yields no loan or fallback. Capability ownership remains per invocation, not implied by manifest or past registration.; existing IDs TEST-0948EFBA3FECAE51825A-B42D054B72 | Review applicability and completeness |
| Failure/recovery | L84–89, Failure decisions R114; L88: **Failure decisions:** Capability request outside declared effect or current invocation grant refuses before host dispatch; release provisional child resources and do not borrow ambient host methods. Reusing an expired loan in another invocation cannot reactivate it. Subsequent valid invocation needs exact current binding, scope and reserved budget; dropping shared transport alone does not undo a separately admitted effect. | Review applicability and completeness |
| Acceptance evidence | L108–114, Implementation evidence packet R134; L112: **Host capability scope worksheet.** Under separately admitted optional fixture, request one exactly qualified method under live invocation I with bounded loan. A second invocation J presents I's loan or different method permission; independently instrument host execution, expecting one valid call and zero unauthorized calls plus loan cleanup. Pure PEX1 must not gain this host-effect qualification.; existing IDs TEST-0948EFBA3FECAE51825A-B42D054B72 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-0948EFBA3FECAE51825A-813FFB0E44, REQ-0948EFBA3FECAE51825A-6D2BA34116 and existing verification identifiers TEST-0948EFBA3FECAE51825A-B42D054B72 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

BorrowHostPort consumes activated method, pinned invocation generation, current scoped grant and child budget; returns a scoped opaque loan or refusal.

Controlling and related design paths: [permission.contract.md](permission.contract.md) · [extension.contract.md](extension.contract.md) · [provider.contract.md](../../samueldb-registry/src/provider.contract.md).

### Normative behaviour and paired acceptance

**REQ-0948EFBA3FECAE51825A-R153-01.** The host MUST verify declared and granted effects independently before creating a capability handle.

**TEST-0948EFBA3FECAE51825A-R153-01 (NotRun; verifies REQ-0948EFBA3FECAE51825A-R153-01).** NotRun: Grant a read method, request a filesystem write not declared by the candidate; assert no handle, dispatch or quota debit remains.

**REQ-0948EFBA3FECAE51825A-R153-02.** Loan reuse MUST NOT cross invocation epochs, even when caller and method are identical.

**TEST-0948EFBA3FECAE51825A-R153-02 (NotRun; verifies REQ-0948EFBA3FECAE51825A-R153-02).** NotRun: Complete invocation I with a borrowed read handle; start I+1 and present old handle. Assert StaleHandle and no host operation.

### Applicability and remaining decisions

Host independently meters work; guest counters and ambient capabilities are not authoritative.

**Open before D4:** Runtime representation and grant release under traps remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Treat a capability handle as an opaque invocation-owned loan; assign it only after intersecting declared effect, current granted effect and bounded scope. An invocation can return only loans it owns; rejection of a sibling loan cannot alter another invocation's accounting or authorization.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [extension.contract.md](extension.contract.md) · [permission.contract.md](permission.contract.md).

**REQ-0948EFBA3FECAE51825A-R193-01.** Capability loan custody is confined to one invocation identity even for equal effect descriptors.

**TEST-0948EFBA3FECAE51825A-R193-01 (NotRun; verifies REQ-0948EFBA3FECAE51825A-R193-01).** I1 and I2 have same caller/method and each a loan. I1 traps; only its loan drains; an I2 operation using I1's retired handle refuses, with I2's own loan unaffected.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact opaque loan and capability registry types plus host qualification..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### EXT0-BOOL-DESC selected local contract

Own validation of declared effects as None for this pure Boolean scope; no capability loan constructed and no host/provider types selected. Positive NoEffects proof is a local marker bound to exact descriptor; required effect Other refuses without any invocation.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md) · [181-pure-extension-budgets-and-determinism.md](../../../docs/implementation/181-pure-extension-budgets-and-determinism.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [183-pure-extension-evidence-and-boundaries.md](../../../docs/implementation/183-pure-extension-evidence-and-boundaries.md) · [manifest.contract.md](manifest.contract.md) · [version.contract.md](version.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [pure_validation.contract.md](pure_validation.contract.md) · [pure_eval.contract.md](pure_eval.contract.md) · [portable_function.contract.md](portable_function.contract.md) · [extension.contract.md](extension.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-0948EFBA3FECAE51825A-R195-01.** Capability-free descriptor MUST NOT manufacture host effects or loans.

**TEST-0948EFBA3FECAE51825A-R195-01 (NotRun; verifies REQ-0948EFBA3FECAE51825A-R195-01).** None passes effect-free check; Other rejects; same-scope compatibility cannot create network/filesystem capability or registry activation.

**Design handoff disposition:** EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-extension-api/src/capability.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): EXT0-BOOL-DESC. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-0948EFBA3FECAE51825A-R196-01.** Preserve exact approved role crates/samueldb-extension-api/src/capability.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-0948EFBA3FECAE51825A-R196-01 (NotRun; verifies REQ-0948EFBA3FECAE51825A-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-extension-api/src/capability.contract.md membership and scope EXT0-BOOL-DESC with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 233 — Borrowed absence-of-effects proof

**REQ-0948EFBA3FECAE51825A-R233-01.** Only the exact immutable descriptor declaring None may produce a private NoEffects marker borrowing it. Other returns UnsupportedEffect. This marker is not authorization, provider access or effect capability.

**TEST-0948EFBA3FECAE51825A-R233-01 (NotRun; verifies REQ-0948EFBA3FECAE51825A-R233-01).** Try an otherwise matching effectful descriptor; verify compatibility/evaluation refuse before work or effect and no host surface is compiled.

Prior approved design body preserved. Local selected test evidence is tracked separately from design traceability; no production profile, registry, deployment or repository build activation follows.
