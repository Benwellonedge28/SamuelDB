---
document_id: "SDB-DOC-9D04F9A610B2CFF212EB"
title: "Contract: crates/samueldb-composition/src/ports/provider_set.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-composition/src/ports/provider_set.rs"
contract_level: 4
design_path: "crates/samueldb-composition/src/ports/provider_set.contract.md"
implementation_path: "crates/samueldb-composition/src/ports/provider_set.rs"
parent_contract: "docs/implementation/crates/composition.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9D04F9A610B2CFF212EB-R153-01","REQ-9D04F9A610B2CFF212EB-R153-02","REQ-9D04F9A610B2CFF212EB-R159-01","REQ-9D04F9A610B2CFF212EB-R160-01","REQ-9D04F9A610B2CFF212EB-R161-01","REQ-9D04F9A610B2CFF212EB-R235-01"]
test_ids: ["TEST-9D04F9A610B2CFF212EB-2A70AFFECD","TEST-9D04F9A610B2CFF212EB-BDA2FF574D","TEST-9D04F9A610B2CFF212EB-R153-01","TEST-9D04F9A610B2CFF212EB-R153-02","TEST-9D04F9A610B2CFF212EB-R159-01","TEST-9D04F9A610B2CFF212EB-R160-01","TEST-9D04F9A610B2CFF212EB-R161-01","TEST-9D04F9A610B2CFF212EB-R235-01"]
referenced_requirement_ids: ["F02","P099"]
prior_document_sha256: "42eb12ec256a9aaac5190d4cadaab077154a1765f834f5b058a4cf44910346c0"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "669aae9e3cb95a42d545c5e5c56d6ef813c2192c5123e5e2c7a1c4301d27d7ac"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-9D04F9A610B2CFF212EB-BDA2FF574D"],"verification":["TEST-9D04F9A610B2CFF212EB-BDA2FF574D"]}}
paired_requirement_tests: [{"requirement":"REQ-9D04F9A610B2CFF212EB-R153-01","test":"TEST-9D04F9A610B2CFF212EB-R153-01","status":"NotRun"},{"requirement":"REQ-9D04F9A610B2CFF212EB-R153-02","test":"TEST-9D04F9A610B2CFF212EB-R153-02","status":"NotRun"},{"requirement":"REQ-9D04F9A610B2CFF212EB-R159-01","test":"TEST-9D04F9A610B2CFF212EB-R159-01","status":"NotRun"},{"requirement":"REQ-9D04F9A610B2CFF212EB-R160-01","test":"TEST-9D04F9A610B2CFF212EB-R160-01","status":"NotRun"},{"requirement":"REQ-9D04F9A610B2CFF212EB-R161-01","test":"TEST-9D04F9A610B2CFF212EB-R161-01","status":"NotRun"},{"requirement":"REQ-9D04F9A610B2CFF212EB-R235-01","test":"TEST-9D04F9A610B2CFF212EB-R235-01","status":"NotRun"}]
---

# Contract: crates/samueldb-composition/src/ports/provider_set.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: composition. [Crate design](../../../../docs/implementation/crates/composition.md) and [Safe Rust policy](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
BoundProviderSet.

## Behavior and failure contract
Freeze typed scoped port handles and matching evidence; reject mismatched identity, duplicate provider registration and unbound required roles.

## Required verification
Mix trusted metadata from one provider and a different handle; reject before construction and clean owned reservations. Do not return success on an unsupported mode or when evidence is missing.

## Sealed profile wiring and provider boundaries (R080)

Seal each live handle together with provider identity, generation, role and scope; the same provider may satisfy two roles only when both are independently qualified and the combination meets shared-use constraints. If the provider generation changes before activation, discard the entire candidate. Verify an unchanged display name cannot admit a substituted generation.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M04-008](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m04-008), [M05-041](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-041), [M56-021](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-021).

Freeze exact provider identity, role, descriptor edition, grant and test evidence in an assembled candidate. Different role providers must be jointly qualified under the selected logical guarantees, not independently stitched after startup. An adapter for index candidates cannot furnish an authoritative row reader merely because both share an address space.

## Implementation handoff R085

[Build order and qualification evidence](../../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: configured role slots plus frozen exact providers, scopes and build qualification. Output: sealed coherent set or inert unsupported report. Resolve every required role before invoking open, with any optional absent evidence recorded. Test same provider name with different artifact fingerprint and ensure old qualification cannot activate the new slot; failed bound set retains no new writer or listener.

## Paired interface R090 · F02

[Integration rule F02](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f02) · [Counterpart](../../../../crates/samueldb-core/src/database_descriptor.contract.md).

F02 consumer of core/src/database_descriptor: qualify exact role prerequisites and immutable binding evidence before seal. Verify independently that offered read access and volatile write do not satisfy durable writer requirements; release privately initialized unaccepted resources without modifying adopted configuration. Do not require composition for the explicitly injected G1-V path.

## Implementation acceptance R095-ROOT-07

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-07. Prepare scoped provider evidence for read-only role R and unrelated layout writer W with different host media. Request atomic strong activation using both in one qualified profile. Any backend/evidence mismatch must refuse rather than unioning capabilities. Same media and matching role/identity pair may form a sealed plan, not proof of actual runtime Ready.

## End-to-end schedule R098-T01-2

[Implementation schedule T01](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t01) · [Step 1](../../../../crates/samueldb-core/src/database_builder.contract.md#end-to-end-schedule-r098-t01-1) · [Step 3](../../../../crates/samueldb-core/src/database.contract.md#end-to-end-schedule-r098-t01-3). Documentary acceptance only; not executed.

T01 · Step 2 of 3, bind privately. In the G1-V fixture use the optional assembly path, compare the exact config and provider tuple, and issue a provisional owned bundle for G only if still matched. Pause after obtaining owned reservation but before activation, then observe G+1. Return obsolete or unreadiness with exact lease release when unpublished. Positive separate generation G+1 attempt binds once without importing network/WAL.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R098-T01 compare the activated factory's observed tuple against the private provider set sealed for the original request. Inject a configuration replacement while the set is borrowed. Record independently the stale verdict, destructor/cleanup count and new-instance starts: only the exact admitted generation may create an instance, and no old callback may adopt the successor's provider set.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build from already qualified injected port contracts, not concrete hidden dependencies in core. Freeze the current complete provider/host tuple with the intended profile, verify capability proofs, and hand a private set to the composition builder. A set that changed before adoption must be rejected or rebuilt only from current qualification; no mix of old and new capabilities.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A single current provider/host tuple with matching required proofs can be frozen and offered privately to the builder. If any generation changes before adoption, refuse mixed-old/new construction and release only the attempt's unadopted ports. Rebuild from one newly qualified coherent set, not by patching only the visible handle or swapping the active serving set on failure.

## Master clause reconciliation R119 M18-009

[Pinned master clause M18-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L965-L965) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m18-009). Reviewed-partial; design only, runtime NotRun.

Assemble only the exact selected profile's already qualified ports, freeze their generation and ownership proof, and keep non-required providers inactive even if the target discovered them. No linking or implicit fallback can make network, durable, extension or hardware facilities part of the volatile path merely because a different profile could load them.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

For the G1-V vertical slice, a complete approved volatile port set must remain generation-matched to the open plan; dormant installed alternatives are not fallbacks. Record the rejection and cleanup when a provider changes before adoption. Without an exact proof of unchanged authority at the publication point, keep the candidate private and unopened.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Qualified host ports arrive as scoped values through permitted interface crates; composition's job is to reconcile the required capability set, not implement concrete storage, network or crypto. No reverse edge to its host application or server just to discover defaults. Missing member proof leaves the selected candidate unavailable.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-W04: Supply qualified memory for requested volatile mode and duplicate conflicting candidates for an independently requested durable port. Retain exact variant and descriptor IDs as an oracle for unambiguous selection/refusal; a qualified memory port must not satisfy durability. No partial acquired resource is left owned by a rejected tentative set.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L16: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L88: literal candidate | Review context |
| Dependencies | L54: Build prerequisites and handoff R108 | Review section |
| Data model | L9: literal candidate | Review context |
| Interfaces | L1: Contract: crates/samueldb-composition/src/ports/provider_set.rs | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L24: Implementation handoff R085 | Review section |
| Concurrency | L28: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L46: literal candidate | Review context |
| Security | L16: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L60: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L72: Release qualification relevance R123 | Review section |
| Observability | L48: Implementation sign-off evidence R105 | Review section |
| Testing | L11: Required verification | Review section |
| Acceptance criteria | L36: Implementation acceptance R095-ROOT-07 | Review section |
| Traceability | L18: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-9D04F9A610B2CFF212EB-2A70AFFECD | 48 | evidence_group |
| TEST-9D04F9A610B2CFF212EB-BDA2FF574D | 84 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/composition.md](../../../../docs/implementation/crates/composition.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L25–30, Implementation handoff R085; L29: Inputs: configured role slots plus frozen exact providers, scopes and build qualification. Output: sealed coherent set or inert unsupported report. Resolve every required role before invoking open, with any optional absent evidence recorded. Test same provider name with different artifact fingerprint and ensure old qualification cannot activate the new slot; failed bound set retains no new writer or listener. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L79–84, Dependency and authority boundary R127; L83: Qualified host ports arrive as scoped values through permitted interface crates; composition's job is to reconcile the required capability set, not implement concrete storage, network or crypto. No reverse edge to its host application or server just to discover defaults. Missing member proof leaves the selected candidate unavailable.; existing IDs TEST-9D04F9A610B2CFF212EB-BDA2FF574D | Review applicability and completeness |
| Failure/recovery | L61–66, Failure decisions R115; L65: A single current provider/host tuple with matching required proofs can be frozen and offered privately to the builder. If any generation changes before adoption, refuse mixed-old/new construction and release only the attempt's unadopted ports. Rebuild from one newly qualified coherent set, not by patching only the visible handle or swapping the active serving set on failure. | Review applicability and completeness |
| Acceptance evidence | L85–91, Implementation evidence packet R134; L89: R134-W04: Supply qualified memory for requested volatile mode and duplicate conflicting candidates for an independently requested durable port. Retain exact variant and descriptor IDs as an oracle for unambiguous selection/refusal; a qualified memory port must not satisfy durability. No partial acquired resource is left owned by a rejected tentative set.; existing IDs TEST-9D04F9A610B2CFF212EB-BDA2FF574D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Configured exact role slots and matching provider identity/evidence/scope -> frozen coherent bound provider set.

Controlling and related design paths: [composition.md](../../../../docs/implementation/crates/composition.md) · [mod.contract.md](mod.contract.md) · [negotiation.contract.md](../profile/negotiation.contract.md).

### Normative behaviour and paired acceptance

**REQ-9D04F9A610B2CFF212EB-R153-01.** The provider set MUST reject two binding candidates for the same required role unless unique selection has already been resolved by authority.

**TEST-9D04F9A610B2CFF212EB-R153-01 (NotRun; verifies REQ-9D04F9A610B2CFF212EB-R153-01).** NotRun: Present two qualified storage read candidates with no resolving decision; no sealed set provided.

**REQ-9D04F9A610B2CFF212EB-R153-02.** The provider set MUST retain exact binding evidence with the associated handle, not an equivalent role label from another provider.

**TEST-9D04F9A610B2CFF212EB-R153-02 (NotRun; verifies REQ-9D04F9A610B2CFF212EB-R153-02).** NotRun: Pair provider A witness with provider B handle for index mutation; reject as mismatched even when both advertise matching guarantee labels.

### Applicability and remaining decisions

Binding not qualification, activation or transaction authority.

**Open before D4:** Handle representation and lifecycle ownership remain to be verified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Use the existing role-set binding for the exact D1C profile; each mandatory role must be qualified as a coherent admissible set under one selected build and one intended root/scope. Mode declaration is independent of provider capability.

Controlling design references: [70-d1c-typed-embedded-profile.md](../../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [89-d1c-safe-provider-and-fencing.md](../../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [92-d1c-provider-qualification-dossier.md](../../../../docs/implementation/92-d1c-provider-qualification-dossier.md).

**REQ-9D04F9A610B2CFF212EB-R159-01.** MUST refuse a provider set whose evidence mixes different cell, root or profile identities.

**TEST-9D04F9A610B2CFF212EB-R159-01 (NotRun; verifies REQ-9D04F9A610B2CFF212EB-R159-01).** Proposed NotRun: supply an inert complete set whose barrier descriptor belongs to another synthetic root; return no admitted set.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

A D1C-ID1 candidate receives the exact mode-3 scope and qualified coherent provider/factory role set from the host. Capability mask is a requirement, never proof; all role bindings and evidence reference one profile/build/root. Existing authority owners prove allocation/recovery continuity; composition only carries their evidence through existing public interfaces.

Controlling design references: [lib.contract.md](../lib.contract.md) · [Cargo.toml.contract.md](../../../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../../examples/embedded/Cargo.toml.contract.md) · [70-d1c-typed-embedded-profile.md](../../../../docs/implementation/70-d1c-typed-embedded-profile.md).

**REQ-9D04F9A610B2CFF212EB-R160-01.** MUST refuse any mixed mode/provider/root or incompatible role set before assembly without minting an allocation authority.

**TEST-9D04F9A610B2CFF212EB-R160-01 (NotRun; verifies REQ-9D04F9A610B2CFF212EB-R160-01).** Proposed NotRun: provide a mode-3 opaque plan with a mode-2 qualified role descriptor; require refusal and no usable adopted port.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Mode3 carries the same counted pending registry lease and exact qualified factory/provider reference through provisional owner startup, verification and adoption. The factory opens one scoped fenced provider; recovery observes that instance and returns the owner stamp through the same encapsulated adapter. The composition port set neither reacquires another provider nor copies the lease. Reject substitution even if metadata and StoreID match; if recovery/cleanup cannot prove drain, retain original obligation and count, do not release on mere error. No serialized live binding, no new owner or edge.

Controlling design references: [builder.contract.md](../builder.contract.md) · [database.contract.md](../../../samueldb-core/src/database.contract.md) · [provider.contract.md](../../../samueldb-registry/src/provider.contract.md) · [registry.contract.md](../../../samueldb-registry/src/registry.contract.md) · [89-d1c-safe-provider-and-fencing.md](../../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-9D04F9A610B2CFF212EB-R161-01.** MUST preserve exact live binding and provider-instance identity across the recovery-to-serving handoff with one counted lease.

**TEST-9D04F9A610B2CFF212EB-R161-01 (NotRun; verifies REQ-9D04F9A610B2CFF212EB-R161-01).** Proposed NotRun: create two abstract provider-reference identities with equal descriptors and root labels; recover instance A, return B to assembly, require no adoption/Ready and original A liability remains charged until actual drain.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.

## Revision 235 — Coherent exact Registry offer and media tuple

**REQ-9D04F9A610B2CFF212EB-R235-01.** Match descriptor edition/role, requested scope and complete offer; config MediaTuple and independently compared MediaReview exactly equal, StoreID/provider fingerprint and generation match. No claim that inert review qualifies actual physical media. ProviderSet carries no live binding or duplicate lease.

**TEST-9D04F9A610B2CFF212EB-R235-01 (NotRun; verifies REQ-9D04F9A610B2CFF212EB-R235-01).** Wrong fence or mismatching review fails; exact same tuple and offer required at consume.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
