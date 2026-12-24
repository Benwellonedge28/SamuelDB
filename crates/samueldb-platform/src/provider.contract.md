---
document_id: "SDB-DOC-03400A96B7AE0B1B9180"
title: "Rust contract: crates/samueldb-platform/src/provider.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-platform/src/provider.rs"
contract_level: 4
design_path: "crates/samueldb-platform/src/provider.contract.md"
implementation_path: "crates/samueldb-platform/src/provider.rs"
parent_contract: "docs/implementation/crates/platform.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-03400A96B7AE0B1B9180-813FFB0E44","REQ-03400A96B7AE0B1B9180-6D2BA34116","REQ-03400A96B7AE0B1B9180-R153-01","REQ-03400A96B7AE0B1B9180-R153-02","REQ-03400A96B7AE0B1B9180-R158-01","REQ-03400A96B7AE0B1B9180-R160-01","REQ-03400A96B7AE0B1B9180-R223-01"]
test_ids: ["TEST-03400A96B7AE0B1B9180-A2E94225D0","TEST-03400A96B7AE0B1B9180-9FC8F8A341","TEST-03400A96B7AE0B1B9180-462CB555EF","TEST-03400A96B7AE0B1B9180-R153-01","TEST-03400A96B7AE0B1B9180-R153-02","TEST-03400A96B7AE0B1B9180-R158-01","TEST-03400A96B7AE0B1B9180-R160-01","TEST-03400A96B7AE0B1B9180-R223-01"]
referenced_requirement_ids: ["F03","F20","F50","F79","P099"]
prior_document_sha256: "3645580bf765bf8a42b674b65b4b20e26f395733867ed0019e8bd8217b861329"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "97f3a2830bccea3718df59d9f104c3b8f7fe0376e1d13bc42b8a57c95c88de3a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-03400A96B7AE0B1B9180-813FFB0E44","REQ-03400A96B7AE0B1B9180-6D2BA34116"],"dependency":["TEST-03400A96B7AE0B1B9180-462CB555EF"],"verification":["TEST-03400A96B7AE0B1B9180-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-03400A96B7AE0B1B9180-R153-01","test":"TEST-03400A96B7AE0B1B9180-R153-01","status":"NotRun"},{"requirement":"REQ-03400A96B7AE0B1B9180-R153-02","test":"TEST-03400A96B7AE0B1B9180-R153-02","status":"NotRun"},{"requirement":"REQ-03400A96B7AE0B1B9180-R158-01","test":"TEST-03400A96B7AE0B1B9180-R158-01","status":"NotRun"},{"requirement":"REQ-03400A96B7AE0B1B9180-R160-01","test":"TEST-03400A96B7AE0B1B9180-R160-01","status":"NotRun"},{"requirement":"REQ-03400A96B7AE0B1B9180-R223-01","test":"TEST-03400A96B7AE0B1B9180-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-platform/src/provider.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-platform/src/provider.rs` · **Owner:** [platform authority](../../../docs/implementation/crates/platform.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F20](../../../docs/implementation/features/F20.md), [F50](../../../docs/implementation/features/F50.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved descriptor, capability and owner contract → scoped qualified port

This file operates inside the platform boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify identity/version/provenance, restrict feature selection to Safe Rust evidence and deny default downgrade

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported/Denied when unsafe, incompatible or not authorized

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reference and qualified provider produce matching semantics even when layouts differ
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Memory backing lease and physical identity (R078)

Qualify provider result with exact backing generation, immutable read bounds and independent lifetime guard. File size checked once is not proof against truncation. If provider cannot preserve safe immutable view, refuse mapped mode and choose distinct owned-read plan only before publication.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M05-041](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-041), [M56-022](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-022).

Provider descriptors select lifecycle and verification evidence by role, identity and generation rather than vendor strings. If identity changes while a qualified handle stays pinned, only the previously admitted operation may retain old authority where eligible; new admission requires current evidence. Address or vendor reuse cannot authenticate replacement media.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

LeaseProvider accepts an immutable approved provider fingerprint, expected generation and permitted role. Acquire only the scoped role, then verify that the returned handle's fingerprint matches before exposure; dispose incomplete acquisitions under their owners. Same artifact with a different host mount/role is not interchangeable despite equal display name. A candidate provider must not acquire a writer merely to prove inspect eligibility.

## Paired interface R091 · M02

[Integration rule M02](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m02) · [Counterpart](../../../crates/samueldb-composition/src/profile/negotiation.contract.md).

M02 producer for composition/src/profile/negotiation: offer exact candidate role, immutable deployed identity and epoch, versioned mechanical guarantees and the qualified target dossier. Do not represent discovery or available host handle as current activation evidence. A moved path with same deployment label but different stable media identity cannot reuse the old qualified provider tuple.

## Implementation acceptance R096-ROOT-05

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C05. Authorize a provider under build/configuration generation 9 and an exact scoped root, then inject same vendor label and executable digest with replacement mount/incarnation at validation. Candidate cannot claim the earlier qualified media properties; require refusal and close only candidate-owned handles. Independent accepted identity proves the requested role only, not active authorization of other capabilities loaded.

## End-to-end schedule R101-T06-1

[Implementation schedule T06](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t06) · [Step 2](../../../crates/samueldb-platform/src/processor.contract.md#end-to-end-schedule-r101-t06-2) · [Step 3](../../../crates/samueldb-platform/src/accelerator.contract.md#end-to-end-schedule-r101-t06-3). Documentary acceptance only; not executed.

T06 · Step 1 of 3. Admit an optional read-only exact operator for one named target with separately checked scoped provider version and Safe Rust closure. Unsupported linkage or absent evidence is refused before a port opens. Keep qualification separate from model and transaction authority.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Design sign-off NotRun: qualification fixture captures descriptor version, owner-approved operation scopes, trusted identity/provenance and exact target closure before port construction. Independent approved provider ledger includes a same-label untrusted descriptor and stale qualification. Any effect from rejected port, default fallback without fresh admission or compiled linkage bypassing Safe Rust gate blocks sign-off. Close refused candidate handle without consuming remaining provider leases.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Before offering any port, bind the exact owner contract, implementation fingerprint, host scope and qualified Safe Rust closure. Return a scoped adapter to composition only after capability checks; authority to activate remains there. An installed library, device report or fast path cannot replace parity, managed resource evidence or provider profile proof.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Matching owner contract, implementation/host fingerprint, Safe Rust closure and required capability proofs allow a scoped unactivated port. An installed library or fast device report without parity or resource qualification produces no adapter acceptance or effect. Discard rejected private injection state and retry composition only with freshly attested matching evidence, never a stronger wrapper over an unqualified provider.

## Master clause reconciliation R120 M18-003

[Pinned master clause M18-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L958-L958) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m18-003). Reviewed-partial; design only, runtime NotRun.

A separately selected standalone-server profile may receive an exact qualified provider port with matching implementation/host evidence; the provider owns qualification, server lifecycle owns activation. Discovery of network hardware does not open the listener or start a daemon. In-process G1-V cannot acquire standalone behavior by a provider fallback.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

In-process G1-V consumes qualified volatile provider ports only. A standalone-server or other advanced provider earns its own route only with exact owner/profile/host proof, Safe Rust closure and activation authority. A discovered library or device that opens a listener or stronger adapter without that proof blocks release. Keep the later provider and service off until independently qualified.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Keep the platform crate's direct internal edges only error and resource. A provider can expose tested host capabilities and exact implementation evidence through its existing output, but registry owns actual registration and composition owns adoption. Missing independent Safe Rust/qualification evidence keeps capability unavailable, not an invitation to import registry or bind a default adapter.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-H10: Construct two descriptors with the same human-readable provider name and different qualification identities. Suppose only the first covers the requested mode; the independently issued evidence must bind its exact identity. Retain selected descriptor and reject the second without provider effect; do not accept labels as trust.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-03400A96B7AE0B1B9180-813FFB0E44 | 12 | requirement_group |
| REQ-03400A96B7AE0B1B9180-6D2BA34116 | 17 | requirement_group |
| TEST-03400A96B7AE0B1B9180-A2E94225D0 | 22 | evidence_group |
| TEST-03400A96B7AE0B1B9180-9FC8F8A341 | 61 | evidence_group |
| TEST-03400A96B7AE0B1B9180-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/platform.md](../../../docs/implementation/crates/platform.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: LeaseProvider accepts an immutable approved provider fingerprint, expected generation and permitted role. Acquire only the scoped role, then verify that the returned handle's fingerprint matches before exposure; dispose incomplete acquisitions under their owners. Same artifact with a different host mount/role is not interchangeable despite equal display name. A candidate provider must not acquire a writer merely to prove inspect eligibility. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Verify identity/version/provenance, restrict feature selection to Safe Rust evidence and deny default downgrade; existing IDs REQ-03400A96B7AE0B1B9180-813FFB0E44, REQ-03400A96B7AE0B1B9180-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R128; L96: Keep the platform crate's direct internal edges only error and resource. A provider can expose tested host capabilities and exact implementation evidence through its existing output, but registry owns actual registration and composition owns adoption. Missing independent Safe Rust/qualification evidence keeps capability unavailable, not an invitation to import registry or bind a default adapter.; existing IDs TEST-03400A96B7AE0B1B9180-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: Matching owner contract, implementation/host fingerprint, Safe Rust closure and required capability proofs allow a scoped unactivated port. An installed library or fast device report without parity or resource qualification produces no adapter acceptance or effect. Discard rejected private injection state and retry composition only with freshly attested matching evidence, never a stronger wrapper over an unqualified provider. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: R134-H10: Construct two descriptors with the same human-readable provider name and different qualification identities. Suppose only the first covers the requested mode; the independently issued evidence must bind its exact identity. Retain selected descriptor and reject the second without provider effect; do not accept labels as trust.; existing IDs TEST-03400A96B7AE0B1B9180-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-03400A96B7AE0B1B9180-813FFB0E44, REQ-03400A96B7AE0B1B9180-6D2BA34116 and existing verification identifiers TEST-03400A96B7AE0B1B9180-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Approved immutable provider fingerprint, generation, requested role and scoped grant -> leased qualified provider port or typed refusal.

Controlling and related design paths: [platform.md](../../../docs/implementation/crates/platform.md) · [capabilities.contract.md](capabilities.contract.md) · [platform.contract.md](platform.contract.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

### Normative behaviour and paired acceptance

**REQ-03400A96B7AE0B1B9180-R153-01.** Provider leasing MUST validate returned role identity and scope against exact requested witness before returning the handle.

**TEST-03400A96B7AE0B1B9180-R153-01 (NotRun; verifies REQ-03400A96B7AE0B1B9180-R153-01).** NotRun: Request read port in scope alpha; backend returns read port scoped beta under same provider ID; release provisional lease and deny.

**REQ-03400A96B7AE0B1B9180-R153-02.** Provider leasing MUST reject an expired or replaced evidence generation without converting the request to an unqualified default.

**TEST-03400A96B7AE0B1B9180-R153-02 (NotRun; verifies REQ-03400A96B7AE0B1B9180-R153-02).** NotRun: Approve provider incarnation 6, register 7 before acquisition; old request fails and no fallback leased handle appears.

### Applicability and remaining decisions

Provider qualification is not composition readiness, storage writer proof or logical transaction outcome.

**Open before D4:** Independent build, scope and role witness checks remain pending.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

### First-profile host proof handoff

Platform provider produces scoped evidence of its exact host resource role, instance identity/generation and qualified capability; it checks its own approved host context without importing registry, core or storage. This evidence is consumed by the embedding/registry/core admission path, where authoritative descriptor binding, current instance and operation scope are checked separately. An equal display label or an allocated buffer is not registry admission. No dynamic factory discovery, credential lookup or persistence is enabled by the evidence.

Controlling design references: [capabilities.contract.md](capabilities.contract.md) · [provider.contract.md](../../samueldb-registry/src/provider.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md).

**REQ-03400A96B7AE0B1B9180-R158-01.** MUST keep platform host capability evidence separate from registry-qualified provider admission and actual instance binding.

**TEST-03400A96B7AE0B1B9180-R158-01 (NotRun; verifies REQ-03400A96B7AE0B1B9180-R158-01).** NotRun: present valid host memory evidence for instance A with an unrelated admitted descriptor for B of the same display name; owner admission must refuse mismatched binding while the host evidence alone grants no operation.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [92-d1c-provider-qualification-dossier.md](../../../docs/implementation/92-d1c-provider-qualification-dossier.md).

**REQ-03400A96B7AE0B1B9180-R160-01.** A provider receipt MUST retain the exact admitted root, qualification generation, live fence, operation sequence and checked target separately; reacquiring a lock MUST NOT transfer old queued work to the new fence.

**TEST-03400A96B7AE0B1B9180-R160-01 (NotRun; verifies REQ-03400A96B7AE0B1B9180-R160-01).** NotRun: Stage an operation at fence 9, enqueue without submission, then retire fence 9 and acquire fence 10. Old queued work never reaches the target; its receipt cannot be minted by fence 10.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 223 — Native closed fixture mechanics prerequisite

**REQ-03400A96B7AE0B1B9180-R223-01.** Physical receipt scope is owned by filesystem.rs; existing volatile ProviderEvidence remains unchanged. The move-only OperationReceipt binds root, provider, qualification generation, live fence, sequence, exact target/file extent and actual directory barrier; no nominal host, label or old queued operation can mint a new receipt. Rechecking yields private fixture observation only, not full durable provider admission.

**TEST-03400A96B7AE0B1B9180-R223-01 (verifies REQ-03400A96B7AE0B1B9180-R223-01).** Actual filesystem tests reject stale queued request under successor generation and stale receipt after replacement and fence reacquire; existing volatile independent host identity test unchanged. The actual scoped observations are recorded in the separate verification register; production durability, hosted CI and D1C activation remain NotRun.
