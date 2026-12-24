---
document_id: "SDB-DOC-41B7B9257ECA4DF06A60"
title: "Rust contract: crates/samueldb-platform/src/platform.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-platform/src/platform.rs"
contract_level: 4
design_path: "crates/samueldb-platform/src/platform.contract.md"
implementation_path: "crates/samueldb-platform/src/platform.rs"
parent_contract: "docs/implementation/crates/platform.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-41B7B9257ECA4DF06A60-813FFB0E44","REQ-41B7B9257ECA4DF06A60-6D2BA34116","REQ-41B7B9257ECA4DF06A60-R153-01","REQ-41B7B9257ECA4DF06A60-R153-02","REQ-41B7B9257ECA4DF06A60-R160-01","REQ-41B7B9257ECA4DF06A60-R161-01","REQ-41B7B9257ECA4DF06A60-R223-01"]
test_ids: ["TEST-41B7B9257ECA4DF06A60-A2E94225D0","TEST-41B7B9257ECA4DF06A60-55116AEEF9","TEST-41B7B9257ECA4DF06A60-83E15902D6","TEST-41B7B9257ECA4DF06A60-R153-01","TEST-41B7B9257ECA4DF06A60-R153-02","TEST-41B7B9257ECA4DF06A60-R160-01","TEST-41B7B9257ECA4DF06A60-R161-01","TEST-41B7B9257ECA4DF06A60-R223-01"]
referenced_requirement_ids: ["F03","F20","F50","F79"]
prior_document_sha256: "ecaeb24749bf54f84ed2906b35d35a16060987b7eeaea121e4e085725c90e49e"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f3482456c079b631f1d21a6f9f82d01667fbc50a703e10f204c8372b5e2b4c24"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-41B7B9257ECA4DF06A60-813FFB0E44","REQ-41B7B9257ECA4DF06A60-6D2BA34116"],"dependency":["TEST-41B7B9257ECA4DF06A60-83E15902D6"],"verification":["TEST-41B7B9257ECA4DF06A60-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-41B7B9257ECA4DF06A60-R153-01","test":"TEST-41B7B9257ECA4DF06A60-R153-01","status":"NotRun"},{"requirement":"REQ-41B7B9257ECA4DF06A60-R153-02","test":"TEST-41B7B9257ECA4DF06A60-R153-02","status":"NotRun"},{"requirement":"REQ-41B7B9257ECA4DF06A60-R160-01","test":"TEST-41B7B9257ECA4DF06A60-R160-01","status":"NotRun"},{"requirement":"REQ-41B7B9257ECA4DF06A60-R161-01","test":"TEST-41B7B9257ECA4DF06A60-R161-01","status":"NotRun"},{"requirement":"REQ-41B7B9257ECA4DF06A60-R223-01","test":"TEST-41B7B9257ECA4DF06A60-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-platform/src/platform.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-platform/src/platform.rs` · **Owner:** [platform authority](../../../docs/implementation/crates/platform.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F20](../../../docs/implementation/features/F20.md), [F50](../../../docs/implementation/features/F50.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved deployment profile, safe host adapters and qualification evidence → scoped host runtime with effective guarantees

This file operates inside the platform boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Match OS/media/runtime fingerprints and requested guarantees before obtaining handles; expose actual provider and fail on missing required classes; no unsafe or FFI exception even for platform adapters.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PlatformUnsupported; DurabilityUnqualified; StaleQualification.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A provider measured only for volatile memory cannot open a durable store; rejection occurs before any write or endpoint binding.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Sealed profile wiring and provider boundaries (R080)

Record host qualification as guarantees scoped to runtime and media identity, not solely to an OS name. A provider replacement or storage relocation invalidates evidence that depended on the old mount even when flags are unchanged. If mutable prerequisites cannot be verified, refuse operations requiring them; do not present a memory emulation as equivalent durability.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

QualifyTarget accepts requested deployment profile, scoped provider facts, approved locked build target and current qualification dossier. Output is exact matched evidence or a typed unavailable/unsupported status. Match each required attribute independently, then recheck provider generation at activation. A readable replacement mount with identical label but absent directory barrier does not qualify existing writer profile; release candidate handles before refusal and never reuse old proof based on path.

## Paired interface R091 · M03

[Integration rule M03](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m03) · [Counterpart](../../../crates/samueldb-platform/src/filesystem.contract.md).

M03 consumer of platform/src/filesystem: qualify only the exact target, stable root and admitted barrier/fence semantics. A host-width refusal is not corruption, and a structurally valid rooted read gives no write-qualification proof. Changed root/media identity after qualification refuses ordinary protected/durable activation rather than translating it to another profile.

## Implementation acceptance R097-ROOT-06

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D06. Under exact trusted input, same named mount and same contents are presented through two opened verified targets, A with qualified directory barrier and B without. Authorized durable A proceeds to its own open prerequisites; B refuses the durable role before optimistic publication. Mutating A's qualification generation after readiness must fence affected writes as defined; do not recast ambiguous outstanding write as definitely aborted.

## End-to-end schedule R102-S03-2

[Implementation schedule S03](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#s03) · [Step 1](../../../crates/samueldb-platform/src/lib.contract.md#end-to-end-schedule-r102-s03-1) · [Step 3](../../../crates/samueldb-platform/src/network.contract.md#end-to-end-schedule-r102-s03-3). Documentary acceptance only; not executed.

S03 host qualification phase 2: check exact registered provider/host fingerprints, profile and capability grant before allocating network transport; valid control delivers scoped host runtime, not a session or remote authority. Fault replace the host evidence generation after initial check but before handle transfer; reject stale qualification and drain any acquired private handle. Reject unsupported embedded case before allocation, with no fallback to an unrequested transport or native code.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Design sign-off NotRun: record effective capability and fingerprint of exact OS/media/runtime instance through host-profile admission. Independently replace host evidence after initial matching but before privileged handle acceptance; same labels do not repair stale identity. Refusal must unwind candidate handles and leave serving profile unchanged. Control qualified host handle still does not grant application authentication, storage approval or new native extension; no downgrade on failure.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Accept native provider owners' evidence only when OS/media/runtime fingerprint, target and qualification generation all describe the exact intended host. Select handles privately, then recheck identification before delivering the admitted profile to composition. Changed evidence or matching labels backed by another instance stops acceptance and drains candidate handles without changing the serving profile.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A native proof tuple matching exact OS, media, runtime and host generation can authorize a selected scoped handle for composition. Equal labels from another instance or changes before acceptance refuse without exposing privileged handles or changing the serving profile. Drain private candidate handles; rebuild only from fresh qualification matching the intended host, not by copying proof from old runtime state.

## Master clause reconciliation R120 M05-039

[Pinned master clause M05-039](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L138-L138) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m05-039). Reviewed-partial; design only, runtime NotRun.

Platform selection consumes scoped quantitative capabilities and conformance evidence, then advertises only matching execution ability for the named profile. Output semantics and canonical effect ordering remain with their engine owners across host/provider choices; unknown medium, processor or network cannot justify weakening exact semantics, durability or access control.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

For first G1-V, composition may obtain only the exact current volatile host identity and matching handles; later D1C/network profiles need their own provider proofs. Accepting a stale native handle after OS/media/runtime evidence changes blocks profile activation. Leave that profile unadmitted, drain private candidates, then requalify the intended host fingerprint without substituting deployment guarantees.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Bind exact host/provider witness and charge admitted resources using the platform crate's approved error/resource edges. Composition consumes the selected scoped handles; platform must not import core or concrete storage/transport service owners to assemble a default profile. Stale fingerprint or missing required proof stops acceptance and drains only private candidates without changing the active profile.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-H08: Wire identical memory and transport test adapters into an explicitly local setup and request a network-dependent profile without its qualified transport decision. Independent profile-to-required-port matrix dictates refusal rather than a local success under the old label. Retain final effective guarantees only from complete, scoped evidence.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-PRI-017 · Primitive Native size/index view](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-017)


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
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L77: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L95: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-41B7B9257ECA4DF06A60-813FFB0E44 | 12 | requirement_group |
| REQ-41B7B9257ECA4DF06A60-6D2BA34116 | 17 | requirement_group |
| TEST-41B7B9257ECA4DF06A60-A2E94225D0 | 22 | evidence_group |
| TEST-41B7B9257ECA4DF06A60-55116AEEF9 | 55 | evidence_group |
| TEST-41B7B9257ECA4DF06A60-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/platform.md](../../../docs/implementation/crates/platform.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: QualifyTarget accepts requested deployment profile, scoped provider facts, approved locked build target and current qualification dossier. Output is exact matched evidence or a typed unavailable/unsupported status. Match each required attribute independently, then recheck provider generation at activation. A readable replacement mount with identical label but absent directory barrier does not qualify existing writer profile; release candidate handles before refusal and never reuse old proof base […] | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Match OS/media/runtime fingerprints and requested guarantees before obtaining handles; expose actual provider and fail on missing required classes; no unsafe or FFI exception even for platform adapters.; existing IDs REQ-41B7B9257ECA4DF06A60-813FFB0E44, REQ-41B7B9257ECA4DF06A60-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Bind exact host/provider witness and charge admitted resources using the platform crate's approved error/resource edges. Composition consumes the selected scoped handles; platform must not import core or concrete storage/transport service owners to assemble a default profile. Stale fingerprint or missing required proof stops acceptance and drains only private candidates without changing the active profile.; existing IDs TEST-41B7B9257ECA4DF06A60-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: A native proof tuple matching exact OS, media, runtime and host generation can authorize a selected scoped handle for composition. Equal labels from another instance or changes before acceptance refuse without exposing privileged handles or changing the serving profile. Drain private candidate handles; rebuild only from fresh qualification matching the intended host, not by copying proof from old runtime state. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R134; L96: R134-H08: Wire identical memory and transport test adapters into an explicitly local setup and request a network-dependent profile without its qualified transport decision. Independent profile-to-required-port matrix dictates refusal rather than a local success under the old label. Retain final effective guarantees only from complete, scoped evidence.; existing IDs TEST-41B7B9257ECA4DF06A60-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-41B7B9257ECA4DF06A60-813FFB0E44, REQ-41B7B9257ECA4DF06A60-6D2BA34116 and existing verification identifiers TEST-41B7B9257ECA4DF06A60-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Requested deployment profile and locked host/provider dossier -> exact scoped host adapter eligibility and guarantee facts.

Controlling and related design paths: [platform.md](../../../docs/implementation/crates/platform.md) · [capabilities.contract.md](capabilities.contract.md) · [provider.contract.md](provider.contract.md) · [330-r049-platform-qualification-contract.md](../../../docs/implementation/330-r049-platform-qualification-contract.md).

### Normative behaviour and paired acceptance

**REQ-41B7B9257ECA4DF06A60-R153-01.** Platform MUST match qualified build/host/medium tuple before any resource-bearing provider handles are accepted.

**TEST-41B7B9257ECA4DF06A60-R153-01 (NotRun; verifies REQ-41B7B9257ECA4DF06A60-R153-01).** NotRun: Swap approved media identity to same-capacity but unqualified replacement after dossier creation; reject before read-write handle acquisition.

**REQ-41B7B9257ECA4DF06A60-R153-02.** Platform MUST report unsupported required capability independently of observed hardware success.

**TEST-41B7B9257ECA4DF06A60-R153-02 (NotRun; verifies REQ-41B7B9257ECA4DF06A60-R153-02).** NotRun: Observe CPU and file provider with successful byte I/O but absent required fence; no durable eligibility reported.

### Applicability and remaining decisions

Platform does not decide configuration, provider assembly activation or logical storage commit.

**Open before D4:** Host qualification matrix and safe provider proof remain implementation evidence requirements.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [92-d1c-provider-qualification-dossier.md](../../../docs/implementation/92-d1c-provider-qualification-dossier.md).

**REQ-41B7B9257ECA4DF06A60-R160-01.** The candidate MUST record x86_64-unknown-linux-gnu and exact toolchain build (initial candidate rustc 1.89.0), OS/kernel, filesystem/mount, medium/cache and provisioned-root identity separately. A missing or differing element is unqualified; this proposal enables none.

**TEST-41B7B9257ECA4DF06A60-R160-01 (NotRun; verifies REQ-41B7B9257ECA4DF06A60-R160-01).** NotRun: Change only the candidate kernel or mount after a synthetic evidence record was admitted. The new tuple cannot obtain a writable handle from the old record.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

### Corrected ID1 pinned design toolchain
Rust 1.89.0 was only the minimum availability of safe File::try_lock, not compatible with the actual selected dependency's declared rust-version 1.97. For this distinct mode3 cell, select rustc 1.97.1 (8bab26f4f 2026-07-14; official 2026-07-16 patch fixes a 1.97.0 LLVM miscompilation), native x86_64-unknown-linux-gnu build host and target, SamuelDB's own edition 2021 and resolver 2 unchanged; the external crate uses edition 2024. No change to G1-V or earlier profile build basis. Verify exact runtime toolchain and locked units before execution; no compiler is installed or invoked in this review. Primary [release note](https://blog.rust-lang.org/2026/07/16/Rust-1.97.1/) and [release manifest](https://static.rust-lang.org/dist/channel-rust-1.97.1.toml) document the chosen candidate.

Controlling design references: [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../samueldb-encoding/Cargo.toml.contract.md).

**REQ-41B7B9257ECA4DF06A60-R161-01.** The selected platform candidate MUST require the exact corrected ID1 toolchain basis; the 1.89 API minimum alone cannot build the selected package.

**TEST-41B7B9257ECA4DF06A60-R161-01 (NotRun; verifies REQ-41B7B9257ECA4DF06A60-R161-01).** NotRun: compare an ID1 candidate on 1.89.0 with one on 1.97.1; the former is blocked by declared package MSRV, the latter still requires exact observed source/target/host/linked inputs and provider proof.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 223 — Native closed fixture mechanics prerequisite

**REQ-41B7B9257ECA4DF06A60-R223-01.** Existing VolatileHost remains an independently local memory assembly and never grants DurableStorage. D1C fixture scope and safe-file mechanics are separate from host capability qualification; no actual storage provider tuple admission is implied.

**TEST-41B7B9257ECA4DF06A60-R223-01 (verifies REQ-41B7B9257ECA4DF06A60-R223-01).** Actual selected same native host tests preserve volatile-only and unsupported durable/network refusal; mode3 requirement recognition does not qualify host. The actual scoped observations are recorded in the separate verification register; production durability, hosted CI and D1C activation remain NotRun.
