---
document_id: "SDB-DOC-B6A7DC29BA42378B3EC9"
title: "Rust contract: crates/samueldb-platform/src/capabilities.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-platform/src/capabilities.rs"
contract_level: 4
design_path: "crates/samueldb-platform/src/capabilities.contract.md"
implementation_path: "crates/samueldb-platform/src/capabilities.rs"
parent_contract: "docs/implementation/crates/platform.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B6A7DC29BA42378B3EC9-813FFB0E44","REQ-B6A7DC29BA42378B3EC9-6D2BA34116","REQ-B6A7DC29BA42378B3EC9-R153-01","REQ-B6A7DC29BA42378B3EC9-R153-02","REQ-B6A7DC29BA42378B3EC9-R160-01","REQ-B6A7DC29BA42378B3EC9-R223-01"]
test_ids: ["TEST-B6A7DC29BA42378B3EC9-A2E94225D0","TEST-B6A7DC29BA42378B3EC9-DCB9B47944","TEST-B6A7DC29BA42378B3EC9-374CE85C3B","TEST-B6A7DC29BA42378B3EC9-R153-01","TEST-B6A7DC29BA42378B3EC9-R153-02","TEST-B6A7DC29BA42378B3EC9-R160-01","TEST-B6A7DC29BA42378B3EC9-R223-01"]
referenced_requirement_ids: ["F01","F03","F20","F50","F79","P099"]
prior_document_sha256: "c20af0b47e6ea368cededf7ef731189b106ac26f39fc1ed313a6f37978fc9029"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "357f39ce671705426c0b79f72ea84567b419401077422c0408b1d880bedd02af"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-B6A7DC29BA42378B3EC9-813FFB0E44","REQ-B6A7DC29BA42378B3EC9-6D2BA34116"],"dependency":["TEST-B6A7DC29BA42378B3EC9-374CE85C3B"],"verification":["TEST-B6A7DC29BA42378B3EC9-374CE85C3B"]}}
paired_requirement_tests: [{"requirement":"REQ-B6A7DC29BA42378B3EC9-R153-01","test":"TEST-B6A7DC29BA42378B3EC9-R153-01","status":"NotRun"},{"requirement":"REQ-B6A7DC29BA42378B3EC9-R153-02","test":"TEST-B6A7DC29BA42378B3EC9-R153-02","status":"NotRun"},{"requirement":"REQ-B6A7DC29BA42378B3EC9-R160-01","test":"TEST-B6A7DC29BA42378B3EC9-R160-01","status":"NotRun"},{"requirement":"REQ-B6A7DC29BA42378B3EC9-R223-01","test":"TEST-B6A7DC29BA42378B3EC9-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-platform/src/capabilities.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-platform/src/capabilities.rs` · **Owner:** [platform authority](../../../docs/implementation/crates/platform.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F20](../../../docs/implementation/features/F20.md), [F50](../../../docs/implementation/features/F50.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Host descriptor and scoped evidence → advertised mode/version/limit ledger

This file operates inside the platform boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate hardware discovery, declared mechanisms and actually qualified contract; intersect required/project policy and retain evidence epoch; unknown required flags reject rather than silently weaken.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
UnsupportedCapability; ProfileMismatch; CapabilityEvidenceExpired.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A detected persistent-memory device does not advertise durable mapping absent scoped evidence; when requested by a caller it yields UnsupportedCapability, not volatile mode.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific artifact portability (R079)

Publish mandatory typed-role, codec and semantic capabilities conjunctively. Unsupported Boolean-only target may offer qualified opaque waveform copy, but cannot advertise WAVE1 ExactLogical when X/Z is lost.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M05-039](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-039), [M05-040](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-040), [M06-015](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-015), [M57-029](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-029).

Discover actual host features at a named provider edition and keep raw discovery separate from approved profile guarantees. For example, a host with advertised accelerator capacity but no exact parity proof must not execute an exact request via that device; a separately qualified reference path can run only with the same semantics.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ResolveHostWitness accepts required observation roles and exact dossier version; collect advertised capability, independently measured evidence and live approved policy in separate fields. Reject a required unknown attribute before any writable attachment. Fixture an advertised barrier with missing qualified observation may be reported as advertised only; adding a current matching qualified observation is needed before eligible writer reasoning.

## Paired interface R090 · F01

[Integration rule F01](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f01) · [Counterpart](../../../crates/samueldb-platform/src/processor.contract.md).

F01 producer for platform/src/processor: carry observed feature flags as host facts plus separately approved operation/profile parity evidence. Bind by exact target fingerprint, provider role and evidence edition. Fixture CPU advertises vector operations with no exact signed-zero/ordering parity for the requested numerical domain; report advertised support only and produce no authorized executable descriptor.

## Paired interface R093 · R08

[Integration rule R08](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r08) · [Counterpart](../../../crates/samueldb-composition/src/profile/negotiation.contract.md).

R08 producer paired with composition/src/profile/negotiation: provide operation-specific qualified target evidence apart from device or thread discovery. Report when safe exact reference is available but a named native parallel/accelerated profile lacks independent parity. No advertised SIMD or runtime flag can confer permission to change resource bounds or numerical guarantee.

## Implementation acceptance R097-ROOT-04

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D04. Test two observations from same nominal hardware: target build E1 independently qualifies exact reference arithmetic but no accelerator, E2 advertises accelerator and lacks named numeric parity. In both cases a requested required exact accelerator target refuses; explicit reference-only request on E1 qualifies independently. Record advertised, observed and qualified facts separately; architecture label equality and compiler-compatible build do not allow qualification reuse.

## End-to-end schedule R099-T01-1

[Implementation schedule T01](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t01) · [Step 2](../../../crates/samueldb-composition/src/profile/negotiation.contract.md#end-to-end-schedule-r099-t01-2) · [Step 3](../../../crates/samueldb-composition/src/readiness.contract.md#end-to-end-schedule-r099-t01-3). Documentary acceptance only; not executed.

T01 · Step 1 of 3. Fixture hardware tuple H reports matched volatile exact type kernels and an advertised directory barrier without independently verified durability dossier. Freeze host capability observations and qualify only approved evidence. Loose vendor labels or health success cannot return a durability witness. Positive synthetic host H2 has independently qualified exact required barrier and matching provider identity; observations alone do not open a writer.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

R099-T01 sign-off captures a target/provider fingerprint and each independently verified evidence kind before constructing capabilities. In control H2 require real owner observation of the intended barrier class; H without its own matching dossier never advertises durable qualification. Verify absence of durable adapter calls separately from the reported optional/required bits.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

First receive individually observed capability evidence from each native-provider owner, all tied to the exact host/provider fingerprint and qualification generation. Classify required versus optional before handing the admitted tuple to platform profile selection. Missing or cross-host barrier proof cannot advertise durability, and a same-named feature is not a substitute.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A complete matching host/provider fingerprint with its own separately observed file and directory barriers may advertise that qualified durability capability. Missing or cross-host barrier proof withholds it and refuses required durable admission; optional misses are not grants. Release private evaluation state and retry only on a fresh same-host dossier without switching profile or promoting labels to proof.

## Master clause reconciliation R119 M30-012

[Pinned master clause M30-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1275-L1275) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m30-012). Reviewed-partial; design only, runtime NotRun.

Describe independently discoverable hardware facts and currently qualified capability witnesses as distinct kinds. Unknown parent-directory durability, missing device parity or unmatched access scope must not be copied from another host and reported supported. The core uses exact immutable named-profile proof, not assumptions about register width, processor brand or deployment memory.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V may advertise only the exact qualified volatile capability tuple; later D1C requires the same host/provider's property-specific durable evidence. Copying a file or directory barrier witness from another comparable host, or treating discovered hardware as supported, stops advertisement. Keep missing required features disabled and requalify under the current target fingerprint with observed evidence for each requirement.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Platform may depend on resource and error only among internal crates. Gather host/provider observations and bounded resource facts without reading core lifecycle or registry state. Higher-level owners decide qualification and assembly using these facts; missing provenance or advertised-only support cannot create a typed operational capability grant.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-H02: Advertise memory support with verified host evidence but provide only a provider declaration for durable barrier behavior. An independent capability ledger marks memory admissible for its exact profile and durability unqualified. Retain target fingerprint and provenance of each claim; combine neither evidence sets across scopes nor availability with authorization.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L101: literal candidate | Review context |
| Determinism | L47: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R115 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R124 | Review section |
| Observability | L67: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-B6A7DC29BA42378B3EC9-813FFB0E44 | 12 | requirement_group |
| REQ-B6A7DC29BA42378B3EC9-6D2BA34116 | 17 | requirement_group |
| TEST-B6A7DC29BA42378B3EC9-A2E94225D0 | 22 | evidence_group |
| TEST-B6A7DC29BA42378B3EC9-DCB9B47944 | 67 | evidence_group |
| TEST-B6A7DC29BA42378B3EC9-374CE85C3B | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/platform.md](../../../docs/implementation/crates/platform.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: ResolveHostWitness accepts required observation roles and exact dossier version; collect advertised capability, independently measured evidence and live approved policy in separate fields. Reject a required unknown attribute before any writable attachment. Fixture an advertised barrier with missing qualified observation may be reported as advertised only; adding a current matching qualified observation is needed before eligible writer reasoning. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Separate hardware discovery, declared mechanisms and actually qualified contract; intersect required/project policy and retain evidence epoch; unknown required flags reject rather than silently weaken.; existing IDs REQ-B6A7DC29BA42378B3EC9-813FFB0E44, REQ-B6A7DC29BA42378B3EC9-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R127; L102: Platform may depend on resource and error only among internal crates. Gather host/provider observations and bounded resource facts without reading core lifecycle or registry state. Higher-level owners decide qualification and assembly using these facts; missing provenance or advertised-only support cannot create a typed operational capability grant.; existing IDs TEST-B6A7DC29BA42378B3EC9-374CE85C3B | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R115; L84: A complete matching host/provider fingerprint with its own separately observed file and directory barriers may advertise that qualified durability capability. Missing or cross-host barrier proof withholds it and refuses required durable admission; optional misses are not grants. Release private evaluation state and retry only on a fresh same-host dossier without switching profile or promoting labels to proof. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R134; L108: R134-H02: Advertise memory support with verified host evidence but provide only a provider declaration for durable barrier behavior. An independent capability ledger marks memory admissible for its exact profile and durability unqualified. Retain target fingerprint and provenance of each claim; combine neither evidence sets across scopes nor availability with authorization.; existing IDs TEST-B6A7DC29BA42378B3EC9-374CE85C3B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-B6A7DC29BA42378B3EC9-813FFB0E44, REQ-B6A7DC29BA42378B3EC9-6D2BA34116 and existing verification identifiers TEST-B6A7DC29BA42378B3EC9-374CE85C3B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Requested guarantees plus exact host/provider dossier and measured evidence -> effective qualified mode/version/budget description or refusal.

Controlling and related design paths: [platform.md](../../../docs/implementation/crates/platform.md) · [provider.contract.md](provider.contract.md) · [platform.contract.md](platform.contract.md) · [330-r049-platform-qualification-contract.md](../../../docs/implementation/330-r049-platform-qualification-contract.md).

### Normative behaviour and paired acceptance

**REQ-B6A7DC29BA42378B3EC9-R153-01.** Capability ledger MUST distinguish detected equipment and measured provider evidence at exact generation.

**TEST-B6A7DC29BA42378B3EC9-R153-01 (NotRun; verifies REQ-B6A7DC29BA42378B3EC9-R153-01).** NotRun: Discover persistent device with barrier claim from prior firmware; no current durable capability advertised.

**REQ-B6A7DC29BA42378B3EC9-R153-02.** Capability resolution MUST preserve required conjunction and enforce freshness of independent evidence rather than relying on labels.

**TEST-B6A7DC29BA42378B3EC9-R153-02 (NotRun; verifies REQ-B6A7DC29BA42378B3EC9-R153-02).** NotRun: Offer qualified storage barrier and expired directory barrier; required complete durable profile refused, with exact missing proof identified.

### Applicability and remaining decisions

Capability advertisement is not composition activation, storage mutation or writer custody.

**Open before D4:** Dossier schema and qualification freshness implementation remain unavailable.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [92-d1c-provider-qualification-dossier.md](../../../docs/implementation/92-d1c-provider-qualification-dossier.md).

**REQ-B6A7DC29BA42378B3EC9-R160-01.** Capability admission MUST preserve existing physical mask 7 and distinguish candidate mode recognition from each independently evidenced portable-mechanics property. Host architecture, OS type or successful readback MUST NOT qualify any guarantee.

**TEST-B6A7DC29BA42378B3EC9-R160-01 (NotRun; verifies REQ-B6A7DC29BA42378B3EC9-R160-01).** NotRun: Return support for reading a candidate header but omit directory sync qualification; refuse durable admission despite recognised mode and advertised mask 7.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 223 — Native closed fixture mechanics prerequisite

**REQ-B6A7DC29BA42378B3EC9-R223-01.** Mode3Requirements recognizes mode3 physical mask exactly 7 without claiming any durable support. Local VolatileHost remains only memory qualified; synthetic mechanics evidence does not substitute for an independent matching root/provider/media/cache/build dossier. No mode1/2 change.

**TEST-B6A7DC29BA42378B3EC9-R223-01 (verifies REQ-B6A7DC29BA42378B3EC9-R223-01).** Recognized mode3/7 returns explicit unadmitted durable state; mode2/mask3 refuse; old volatile unsupported controls remain. The actual scoped observations are recorded in the separate verification register; production durability, hosted CI and D1C activation remain NotRun.
