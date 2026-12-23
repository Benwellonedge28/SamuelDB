---
document_id: "SDB-DOC-5F6CB0377C7BBFAEEF32"
title: "Rust contract: crates/samueldb-registry/src/registry.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 13
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-registry/src/registry.rs"
contract_level: 4
design_path: "crates/samueldb-registry/src/registry.contract.md"
implementation_path: "crates/samueldb-registry/src/registry.rs"
parent_contract: "docs/implementation/crates/registry.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5F6CB0377C7BBFAEEF32-813FFB0E44","REQ-5F6CB0377C7BBFAEEF32-6D2BA34116","REQ-5F6CB0377C7BBFAEEF32-R149-01","REQ-5F6CB0377C7BBFAEEF32-R149-02","REQ-5F6CB0377C7BBFAEEF32-R156-01","REQ-5F6CB0377C7BBFAEEF32-R157-01","REQ-5F6CB0377C7BBFAEEF32-R158-01","REQ-5F6CB0377C7BBFAEEF32-R161-01","REQ-5F6CB0377C7BBFAEEF32-R167-01","REQ-5F6CB0377C7BBFAEEF32-R213-01","REQ-5F6CB0377C7BBFAEEF32-R216-01","REQ-5F6CB0377C7BBFAEEF32-R219-01","REQ-5F6CB0377C7BBFAEEF32-R220-GROUP-01","REQ-5F6CB0377C7BBFAEEF32-R220-ORDER-01","REQ-5F6CB0377C7BBFAEEF32-R221-JOIN-01","REQ-5F6CB0377C7BBFAEEF32-R221-K1-01","REQ-5F6CB0377C7BBFAEEF32-R223-01"]
test_ids: ["TEST-5F6CB0377C7BBFAEEF32-A2E94225D0","TEST-5F6CB0377C7BBFAEEF32-E3641F06A0","TEST-5F6CB0377C7BBFAEEF32-83E15902D6","TEST-5F6CB0377C7BBFAEEF32-R149-01","TEST-5F6CB0377C7BBFAEEF32-R149-02","TEST-5F6CB0377C7BBFAEEF32-R156-01","TEST-5F6CB0377C7BBFAEEF32-R157-01","TEST-5F6CB0377C7BBFAEEF32-R158-01","TEST-5F6CB0377C7BBFAEEF32-R161-01","TEST-5F6CB0377C7BBFAEEF32-R167-01","TEST-5F6CB0377C7BBFAEEF32-R213-01","TEST-5F6CB0377C7BBFAEEF32-R216-01","TEST-5F6CB0377C7BBFAEEF32-R219-01","TEST-5F6CB0377C7BBFAEEF32-R220-GROUP-01","TEST-5F6CB0377C7BBFAEEF32-R220-ORDER-01","TEST-5F6CB0377C7BBFAEEF32-R221-JOIN-01","TEST-5F6CB0377C7BBFAEEF32-R221-K1-01","TEST-5F6CB0377C7BBFAEEF32-R223-01"]
referenced_requirement_ids: ["F01","F53"]
prior_document_sha256: "45f34382f802ace47903bb1b7b665d6798805386b16e75b820d10a8c03473db2"
source_revision: "Rev145"
coverage_status: "R216 owner-approved Q0 static qualification; selected owner tests Pass; whole-runtime/host qualification separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "149ada107e73343f35eddae9acfa332f454457cc5027e6ef58a30faac592aced"
paired_requirement_tests: [{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R149-01","test":"TEST-5F6CB0377C7BBFAEEF32-R149-01","status":"NotRun"},{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R149-02","test":"TEST-5F6CB0377C7BBFAEEF32-R149-02","status":"NotRun"},{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R156-01","test":"TEST-5F6CB0377C7BBFAEEF32-R156-01","status":"NotRun"},{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R157-01","test":"TEST-5F6CB0377C7BBFAEEF32-R157-01","status":"NotRun"},{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R158-01","test":"TEST-5F6CB0377C7BBFAEEF32-R158-01","status":"NotRun"},{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R161-01","test":"TEST-5F6CB0377C7BBFAEEF32-R161-01","status":"NotRun"},{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R167-01","test":"TEST-5F6CB0377C7BBFAEEF32-R167-01","status":"NotRun"},{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R213-01","test":"TEST-5F6CB0377C7BBFAEEF32-R213-01","status":"Pass"},{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R216-01","test":"TEST-5F6CB0377C7BBFAEEF32-R216-01","status":"Pass"},{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R219-01","test":"TEST-5F6CB0377C7BBFAEEF32-R219-01","status":"Pass"},{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R220-GROUP-01","test":"TEST-5F6CB0377C7BBFAEEF32-R220-GROUP-01","status":"Pass"},{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R220-ORDER-01","test":"TEST-5F6CB0377C7BBFAEEF32-R220-ORDER-01","status":"Pass"},{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R221-JOIN-01","test":"TEST-5F6CB0377C7BBFAEEF32-R221-JOIN-01","status":"Pass"},{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R221-K1-01","test":"TEST-5F6CB0377C7BBFAEEF32-R221-K1-01","status":"Pass"},{"requirement":"REQ-5F6CB0377C7BBFAEEF32-R223-01","test":"TEST-5F6CB0377C7BBFAEEF32-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-registry/src/registry.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-registry/src/registry.rs` · **Owner:** [registry authority](../../../docs/implementation/crates/registry.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F53](../../../docs/implementation/features/F53.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Validated registration and approved activation input yield a versioned lookup view with uniquely bound provider identities.

This file operates inside the registry boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate staged descriptors from active ones, and keep retired bindings resolvable only by preexisting qualified pinned uses as policy permits.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Conflicting identity or stale activation epoch preserves the previous active binding and reports conflict.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Stage provider P2 under a different validated revision while a P1 snapshot is pinned; new lookup cannot replace P1 until activation.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Migration and provider handoff (R080)

Publish bindings atomically under the expected authority generation and retain old immutable evidence only for eligible pins. A losing activation started from the same generation has no active answers, and retirement cannot erase persistent dependencies.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**PublishProviderBinding(staged candidate, exact expected generation, owner approval) → authoritative new generation or conflict.** Revalidate digest and expected predecessor atomically before binding visibility. If candidates A and B share expected epoch 4 only one advances it; return stale to the loser and release its transient staging references according to owner policy, never reuse its authority at epoch 5.

## Paired interface R091 · K12

[Integration rule K12](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k12) · [Counterpart](../../../crates/samueldb-registry/src/negotiation.contract.md).

**K12 producer → Registry Negotiation (crates/samueldb-registry/src/negotiation.rs).** Capture QualifiedRegistryView after binding generation and proof for actual activated candidates, excluding staged entries. Rotation issues a separate view; close expired snapshot instead of exposing mixed generations.

## Implementation acceptance R094-OPS-24

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**REG-A01.** Stage two different qualified values for the same stable provider ID at expected generation E. Activation owner may publish one successor; loser returns stale/conflict and never becomes queryable as active. Duplicate retrieval of winner must not increment catalog generation or mint a second activation. Drop candidate refs as owner policy requires.

## End-to-end schedule R100-O04-3

[Implementation schedule O04](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o04) · [Step 1](../../../crates/samueldb-registry/src/discovery.contract.md#end-to-end-schedule-r100-o04-1) · [Step 2](../../../crates/samueldb-registry/src/negotiation.contract.md#end-to-end-schedule-r100-o04-2). Documentary acceptance only; not executed.

**O04 · Confirm live binding.** Verify selected candidate against the current authoritative registry generation before providing active binding evidence to later owner. Replace A generation after selection in variant and require fresh negotiation; do not activate B. Evidence read changes neither generation nor selected owner and closes the view reference.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Registry publication sign-off.** Capture live generation and actual owner CAS for one approved candidate, comparing against independently acquired registry view. Interleave generation change after route selection; refuse stale binding and do not activate observed alternate. Each denied candidate closes staging references as allowed; displaying matching descriptor does not prove active authority.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Bind approved exact staged InstallPlan and current generation at the registry owner, then publish one immutable binding under explicit authority. Provide only generation-pinned lookup view to selection, with owner revalidation for port use. Missing activation approval or stale predecessor blocks publication; reading metadata or discovering a descriptor cannot start provider.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Staged candidate with mismatched expected active generation refuses before publication and retires provisional lookup refs. Confirmed owner publication remains active even if response failed; unknown publication needs exact original identity lookup under allowed scope, not another CAS. Runtime borrower must revalidate actual active binding, not infer activation from staging metadata.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/crates/registry.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Publish registry binding only under same predecessor generation and exact staged identity after owner evaluates required approvals. Expose successful activation as bounded generation evidence to subsequent lookup, distinct from discovery names and proposal state. A stale stage can be reviewed again but not auto-applied; changed provider identity never retains old leases solely through labels.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

**Release relevance:** Dynamic provider publication lies beyond first G1-V static admitted provider. Independently confirm exact staged approval and owner CAS, generation-bound visibility, stale and staged-only controls before advertising activation. If absent, staged descriptors remain inert, and requalifying a new generation cannot be inferred from prior listing or default selection.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Registry owns immutable provider bindings and qualified views but cannot import core/catalog/transaction or concrete implementation for external owner effect. Stage and activation evidence arrive via admitted interface. Stale or missing approval leaves prior binding intact; registry metadata cannot issue a ready session or approve use of protected writer.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Binding publication worksheet.** Two distinct approved staged candidates for same stable provider binding contend under one predecessor E in fixture. Independent registry CAS observation shows one advance, stale loser no lookup visibility; winner confirmed preserving exact approved artifact. Record actual activated and inert views separately and generation before/after, without exercising arbitrary provider code.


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
| Integration | L27: Migration and provider handoff (R080) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L77: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5F6CB0377C7BBFAEEF32-813FFB0E44 | 12 | requirement_group |
| REQ-5F6CB0377C7BBFAEEF32-6D2BA34116 | 17 | requirement_group |
| TEST-5F6CB0377C7BBFAEEF32-A2E94225D0 | 22 | evidence_group |
| TEST-5F6CB0377C7BBFAEEF32-E3641F06A0 | 55 | evidence_group |
| TEST-5F6CB0377C7BBFAEEF32-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Exact validated staged InstallPlan and explicit owner approval plus immutable expected predecessor generation → one atomically published active binding/versioned lookup view or conflict/refusal. Registry owns binding lifecycle and visibility; referenced catalog semantics, policy gates, provider ports and external data effects retain their owning authorities.

Controlling and related design paths: [registry.md](../../../docs/implementation/crates/registry.md) · [registration.contract.md](registration.contract.md) · [negotiation.contract.md](negotiation.contract.md) · [provider.contract.md](provider.contract.md) · [16-extensions-foreign-interfaces.md](../../../docs/implementation/16-extensions-foreign-interfaces.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md).

### Normative behaviour and paired verification

**REQ-5F6CB0377C7BBFAEEF32-R149-01.** MUST stage separately from active visibility, revalidate exact artifact, current expected generation and authorization in one publication boundary, and publish at most one approved successor per predecessor. Stale or duplicate conflicting identity leaves prior/winning active binding unchanged; no live code or port creation by lookup or publish metadata alone.

**TEST-5F6CB0377C7BBFAEEF32-R149-01 (NotRun; verifies REQ-5F6CB0377C7BBFAEEF32-R149-01).** At active generation 9, contend two separately approved staged successors A/B for the same binding under the same expected generation. Exactly one CAS publishes generation 10; losing candidate remains nonactive/conflicts, with zero extra active entries, no auto-retry or provider-start counter change. If winner response disappears, resolve its existing owner identity/generation instead of another CAS.

**REQ-5F6CB0377C7BBFAEEF32-R149-02.** MUST separate retiring/draining from active admission. Preserve prior immutable evidence only for eligible pinned uses under owner policy; retirement cannot erase required persisted-type dependencies or quietly reassign existing ID/version semantics. New selection uses current view and checks current eligibility, not old listing or pin.

**TEST-5F6CB0377C7BBFAEEF32-R149-02 (NotRun; verifies REQ-5F6CB0377C7BBFAEEF32-R149-02).** Activate qualified descriptor successor after a preexisting permitted read pin to old generation. New borrowers cannot request retired binding; old pin may resolve exactly old descriptor only for allowed use until close. Add dependency evidence requiring old semantic type, attempt retirement: preserve needed metadata/export eligibility and refuse unsafe removal. Release permitted pins once and never activate old version from restoration.

### Applicability and open decisions

Static G1-V registry view may represent only qualified injected volatile binding; runtime installation, durable metadata/recovery, extension activation and persisted dependency retirement qualify independently. Registry does not own catalog commit, transaction decision, runtime storage or policy.

**Open before D4:** Review generation representation, concurrency/atomicity implementation, ownership proof and exact retirement policy including persistent dependency evidence; no existing runtime or release certification. Actual CAS, pin/accounting and stale-lookup schedules remain NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

G1-V issuer is fresh isolated registry root controlled by trusted embedding host, not singleton, dynamic extension loader or downloaded manifest. Conceptual owner construction new_explicit_local_registry(approved_local_fixture_context, RegistryGrant) -> (Registry, BootstrapAuthority) creates both fresh registry identity and non-Clone private-field owner capability. Host root holds authority and hands ordinary clients immutable views only; a separate isolated root cannot exercise another's authority. Bootstrap explicitly synthetic local only and creates no provider qualification. Owner-controlled bind_approved_static(&mut BootstrapAuthority, ApprovedStaticBinding<'h,P>, expected_generation) -> Result<ActiveBinding<'h,P>, G1vError> compares exact reviewed static build/adapter accepted record, descriptor identity, role/effect/capability set, resource admission, registry identity and expected generation; only then publishes one active binding. ApprovedStaticBinding is supplied by trusted host from its reviewed static assembly, not a self-reported capability assertion, not runtime test qualification. No dynamic registration/native loading/optional profile activation/credential lookup. Trusted same-process host is the explicit trust boundary: capability types protect ordinary safe API callers and cross-instance scope, not arbitrary hostile code already running inside privileged host. Durable or production providers need separate authority.

Bind concrete borrowed adapter reference to active binding in owner step. Ordinary selection returns inert offer from one generation; acquisition uses that exact binding, not externally supplied replacement with same label. Staged descriptor or accepted record for another build cannot replace it.

Controlling design references: [registration.contract.md](registration.contract.md) · [provider.contract.md](provider.contract.md) · [descriptor.contract.md](descriptor.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [registry.md](../../../docs/implementation/crates/registry.md).

**REQ-5F6CB0377C7BBFAEEF32-R156-01.** Registry static bootstrap MUST create fresh scope-specific authority only and MUST NOT allow staged self-reported capability labels to act as active bindings.

**TEST-5F6CB0377C7BBFAEEF32-R156-01 (NotRun; verifies REQ-5F6CB0377C7BBFAEEF32-R156-01).** NotRun: allocate roots A and B, try B authority to bind into A, then try staged descriptor with no reviewed static accepted record; both refuse. Valid A owner binding produces one active generation but no engine open.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### Pending acquire versus live binding adoption

For the explicit local static registry, acquisition of QualifiedPort creates a counted Pending lease at the exact active binding generation. Registry-owned checked pre-initialize validation verifies that exact pending lease and current binding; only then may Core provisionally call its adapter outside registry lock. After provisional initialization, Core asks registry owner to adopt that same pending lease. Under registry synchronization, compare pending lease identity, current active generation/role/descriptor and retirement; if still eligible change Pending→Adopted once. A retirement/generation change ordered first rejects adoption; no public Ready and the exact provisional provider is cleaned up outside registry gate. Adoption ordered first retains the original adapter under accounted Adopted lease until its dependent instance drains; later retirement prevents new acquisition and does not replace an existing admitted instance. No registry lock spans initialization, provider calls, publication, resource callbacks or instance cleanup. Release the precise pending/adopted lease once via registry owner. All binding approval remains trusted static local host only; runtime qualification and tenant operation authority remain separate.

Controlling design references: [provider.contract.md](provider.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [database_builder.contract.md](../../samueldb-core/src/database_builder.contract.md).

**REQ-5F6CB0377C7BBFAEEF32-R157-01.** MUST order pending lease adoption and retirement against the same active-binding registry authority.

**TEST-5F6CB0377C7BBFAEEF32-R157-01 (NotRun; verifies REQ-5F6CB0377C7BBFAEEF32-R157-01).** NotRun: stage a pending lease to adapter A; in one schedule retire before adoption and verify refusal plus A cleanup; in another adopt before retire and verify existing admitted reference stays A while new opens cannot acquire it. A same-label replacement B receives no calls for A.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

For local Pending lease creation, acquire the already approved resource reservation and bounded lease-record capacity before entering registry synchronization, without provider calls or resource callbacks under registry gate. Under gate recheck exact root/generation/role/scope/retirement, lease identity availability and checked count; insert one counted Pending record and transfer ownership of its pre-reserved resource ticket by move only. If recheck fails, leave registry counts/records unchanged and dispose still-owned reservation outside gate. Adoption changes Pending→Adopted on exact record, no second reservation and no provider callback. Terminal release removes or marks exact owed record once under same owner gate, moves returned ticket to caller for disposal outside gate; unresolved instance obligations remain counted. Counter exhaustion refuses before insert, not after partially changing registry state. No dynamic loader or generic resource accounting duplicate.

Controlling design references: [provider.contract.md](provider.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [admission.contract.md](../../samueldb-resource/src/admission.contract.md) · [database_builder.contract.md](../../samueldb-core/src/database_builder.contract.md).

**REQ-5F6CB0377C7BBFAEEF32-R158-01.** Registry Pending lease admission MUST reserve all lease bookkeeping outside gate and atomically transfer only exact pre-reserved ownership under current root check.

**TEST-5F6CB0377C7BBFAEEF32-R158-01 (NotRun; verifies REQ-5F6CB0377C7BBFAEEF32-R158-01).** NotRun: Acquire candidate resource hold for A at registry generation 1, retire A before registry Pending insertion; expect no counted record and hold returned after gate. In fresh eligible run insert and adopt exactly one lease without second charge; release twice, exact first return and duplicate no effect. Instrument no resource callback/provider invocation while gate held.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

For D1C-ID1 use separate explicitly approved static registry root/typed bootstrap owner; do not reuse G1-V capability evidence. Validate exact compiled adapter binding and current provider qualification references, role, profile and scope. Reserve lease capacity and resource ticket before registry gate; under gate exact generation/retirement/role/identity checks insert one Pending lease; no provider calls or resource callbacks under gate. Provisional initialize/recover same provider outside lock; adoption compares the exact Pending token and current binding, no second reservation. If retirement precedes adoption, refuse and retain obligation pending exact drain; adoption first keeps original adopted lease pinned until owner-verified cleanup, never substitutes provider. Registry release returns the exact owed ticket once outside gate after owner-proven disposal; physical writer/root fencing still belongs provider. Exhaustion or ambiguity blocks new issuance, not debt deletion. Live registry identity/lease is not persistent authority.

Controlling design references: [provider.contract.md](provider.contract.md) · [registration.contract.md](registration.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [lifecycle.contract.md](../../samueldb-core/src/lifecycle.contract.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-5F6CB0377C7BBFAEEF32-R161-01.** MUST maintain one exact mode3 counted lease from pre-reserved Pending through recovery, adoption, retirement and owner-proven release, no provider calls under registry gate.

**TEST-5F6CB0377C7BBFAEEF32-R161-01 (NotRun; verifies REQ-5F6CB0377C7BBFAEEF32-R161-01).** Proposed NotRun: order retirement immediately before adoption of a mode3 provisional instance with unconfirmed drain; adoption refuses and lease remains counted. Reverse order allows only original instance to drain, then exact release once; late duplicate release changes no count.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V Q0 only. No new graph edge, parser/runtime activation, replay, protocol serialization or storage format change. A valid bound adapter is pre-registered under existing authority, not inferred from available behavior.

Controlling design references: [provider.contract.md](provider.contract.md) · [lifecycle.contract.md](../../samueldb-core/src/lifecycle.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md).

**REQ-5F6CB0377C7BBFAEEF32-R167-01.** Registry MUST refuse new admission after binding retirement while preserving existing eligible pinned lifetime. A host seeking retirement to invalidate an already-open Q0 read MUST route that decision through the same Core gate before supporting that profile; registry generations alone cannot publish or revoke a result at transfer.

**TEST-5F6CB0377C7BBFAEEF32-R167-01 (NotRun; verifies REQ-5F6CB0377C7BBFAEEF32-R167-01).** NotRun: Retire a binding while a synthetic attempt retains the adopted pin; another attempt cannot adopt it, and the original finishes only if its independently ordered owner scope permits. No registry callback under Core gate.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 213 — Owner-approved terminal local-registry retirement

The owner explicitly approved terminal retirement without generation wrap, preserving exact already-adopted lease identity and exact cleanup while refusing every later acquisition and Pending adoption. For selected native G1-V, retirement of the matching active generation under the existing Registry gate advances by one when representable. At an active `u64::MAX` generation it atomically clears the active binding without advancing and returns success `Ok(u64::MAX)`. Maximum generation with no active binding is permanently retired for this original registry root; binding replacement retains the existing checked-increment rule and refuses with ResourceExhausted, never reuses MAX or wraps. Wrong-generation or duplicate retirement still refuses Unavailable with no owner state change. Numeric equality of an old active MAX view and the new inactive MAX view does not establish eligibility: the original active binding identity must match current state under the gate. A stale view may still describe its inert cached offer but cannot acquire, initialize or adopt a lease. Pending records remain counted and cleanup-accessible; adopted records retain their original adapter/lease/ledger and remain eligible for existing owner-controlled use and cleanup, with exact release and settlement once only. No additional cleanup authority, provider call, allocation or resource callback is introduced inside the gate.

**REQ-5F6CB0377C7BBFAEEF32-R213-01.** At the maximum active generation, Registry MUST fence successful retirement atomically without wrap, with all later Pending insertion and adoption refused, all already counted lease obligations preserved until exact owner-attested disposal, and no terminal-generation replacement or reissuance. Lower-generation retirement rules remain unchanged.

**TEST-5F6CB0377C7BBFAEEF32-R213-01 (Pass; verifies REQ-5F6CB0377C7BBFAEEF32-R213-01).** Actual test `registry::tests::terminal_retirement_fences_new_and_pending_but_preserves_adopted_cleanup` accelerates only the private generation allocator to MAX−1, then obtains the real binding, view, offer, two leases and pre-reserved candidate through actual owner methods. It verifies wrong-generation refusal, successful terminal fence, unchanged generation with inactive state, an old cached offer unable to insert or adopt, an inactive current view unable to negotiate or admit, no new ordinal, unchanged counted retained charge, exact original Pending cleanup and Adopted access, replacement and repeat-retirement refusals, separately proven exact release and duplicate refusal, baseline ledger held charge after drain, and permanent rebind refusal even when both records are gone.

Selected local verification: `cargo test --offline --locked -p samueldb-registry --features g1-v` (12 unit and 2 compile-fail doctests passed), `cargo clippy --offline --locked -p samueldb-registry --features g1-v --all-targets -- -D warnings` (passed), and `cargo test --offline --locked -p samueldb-registry --no-default-features` (default-off, zero selected tests, passed). Earlier lower-generation and concurrent retirement/adoption regression tests passed in the same suite. This is a narrow implementation regression, not global D5 or durable/distributed/Q0 runtime qualification. Historical source-absence and NotRun statements above refer to their design revision only. Prior document SHA-256 before this amendment: `99fcde9d184fcecf368641fbbab5c2ce63aba4d53ef52d14be66eec867a95a9d`.

## Revision 216 — Specialized approval and counted lease lifecycle

Samuel approved the Rev215 static Q0 binding direction. This amendment records the selected native owner implementation and narrow evidence; all unqualified broader runtime/hosting/cryptographic claims and older NotRun evidence remain distinct.

**REQ-5F6CB0377C7BBFAEEF32-R216-01.** The existing trusted host bootstrap MUST reject ordinary prepare_static for any specialized descriptor. prepare_q0_static checks exact reviewed descriptor, scope, nonzero fingerprint inventory, original adapter borrow, baseline facts and all four specialized conformance facts before minting the same opaque ApprovedStaticBinding. No provider callback, allocation, resource operation or ledger mutation occurs on these checks; checked current generation and root identity still govern binding and counted acquisition. Existing generation terminal retirement, Pending refusal, Adopted original ability and exact cleanup remain unchanged. The larger native descriptor is charged through existing checked computed lease/book extents; no fixed count or semantic cap introduced. Live Q0 query release authority belongs to Core, not Registry, and retirement does not revoke adopted state by inference.

**TEST-5F6CB0377C7BBFAEEF32-R216-01.** Actual Registry units q0_review_refuses_ordinary_missing_foreign_and_mismatched_assembly and q0_review_original_adoption_and_retirement_keep_exact_lease passed, including exact unchanged accounting on preparation refusal, cross-root approved input refused, stale generation refused, actual pending/adopted counts, adopted original adapter preserved, pending cannot adopt after retirement, exact cleanup refund. All twelve prior Registry units also passed, including R213 terminal MAX case.

Prior document SHA-256 before this amendment: `942df13f7a491b98156b4aff0cd0587cf58f6e1410b0cf57d00b5d81d7bba3c6`.


## Revision 219 — Disjoint specialized preparation, one counted lease path

Owner-approved narrow native AGG0 integration, not hosted or production qualification. Existing design text and historical NotRun scopes retained.

**REQ-5F6CB0377C7BBFAEEF32-R219-01.** prepare_q0_aggregate_static MUST require exact aggregate-kind fingerprint completeness and every aggregate fact before the existing shared static specialization preparation checks original reference/scope/descriptor and baseline semantic evidence. prepare_q0_static MUST remain projection-only; prepare_static refuses either specialization. No reservation, mutation, callback, allocation or cleanup under preparation; mint only the original opaque ApprovedStaticBinding, whose root/generation and counted Pending/Adopted lease path is unchanged. Wrong scope/original adapter refuses Denied; incorrect kind or incomplete semantic/fingerprint evidence refuses Unsupported. Retirement and exact original adapter retention/cleanup continue unchanged.

**TEST-5F6CB0377C7BBFAEEF32-R219-01 (Pass for the named local controls only; verifies REQ-5F6CB0377C7BBFAEEF32-R219-01).** Actual aggregate_review_refuses_cross_specialization_and_incomplete_exact_evidence and aggregate_review_uses_same_exact_counted_lease_adoption_and_retirement passed in both feature selections: all cross-kind and missing evidence refusal cases preserve exact usage and ledger; foreign bootstrap cannot bind original review; actual counted offer/adoption retains original adapter after retirement and refuses stale acquisition, exact cleanup returns held extent. Existing original projection unit tests also pass.

Prior document SHA-256 before this amendment: `0dbbaaca07035f73ef47acf926939f4ddf64597ac92c9cd5b041b743752b0a57`.


## Revision 220 — One counted lease path with distinct GROUP0 static qualification

Owner-approved narrow native GROUP0 static qualification only. Original contract body and historical readiness/NotRun scopes retained.

**REQ-5F6CB0377C7BBFAEEF32-R220-GROUP-01.** prepare_q0_grouped_static MUST check exact class, complete independent facts, original nonzero-size adapter pointer, scope and full descriptor + baseline semantics through the same common static preparation before minting the original opaque ApprovedStaticBinding. Neither ordinary static preparation, projection review, global aggregate review nor other class review accepts even equal fingerprint labels. Wrong original scope or pointer refuses Denied; wrong/incomplete class review refuses Unsupported. No extra provider callback, ledger mutation, allocation or lock before approval. Existing root/generation, original counted pending/adopted lease, exact retirement and cleanup remain unchanged.

**TEST-5F6CB0377C7BBFAEEF32-R220-GROUP-01 (Pass for named local controls only; verifies REQ-5F6CB0377C7BBFAEEF32-R220-GROUP-01).** Actual grouped_review_refuses_cross_specialization_and_incomplete_exact_evidence and grouped_review_uses_same_exact_counted_lease_adoption_and_retirement pass: refusals preserve ledger/registry usage, foreign bootstrap rejects original binding, genuine acquisition/adoption retains original adapter after retirement, stale acquisition refuses and release settles exact held extent.


## Revision 220 — One counted lease path with distinct Q0-ORDER1 static qualification

Owner-approved narrow native Q0-ORDER1 static qualification only. Original contract body and historical readiness/NotRun scopes retained.

**REQ-5F6CB0377C7BBFAEEF32-R220-ORDER-01.** prepare_q0_ordered_static MUST check exact class, complete independent facts, original nonzero-size adapter pointer, scope and full descriptor + baseline semantics through the same common static preparation before minting the original opaque ApprovedStaticBinding. Neither ordinary static preparation, projection review, global aggregate review nor other class review accepts even equal fingerprint labels. Wrong original scope or pointer refuses Denied; wrong/incomplete class review refuses Unsupported. No extra provider callback, ledger mutation, allocation or lock before approval. Existing root/generation, original counted pending/adopted lease, exact retirement and cleanup remain unchanged.

**TEST-5F6CB0377C7BBFAEEF32-R220-ORDER-01 (Pass for named local controls only; verifies REQ-5F6CB0377C7BBFAEEF32-R220-ORDER-01).** Actual ordered_review_refuses_cross_specialization_and_incomplete_exact_evidence and ordered_review_uses_same_exact_counted_lease_adoption_and_retirement pass: refusals preserve ledger/registry usage, foreign bootstrap rejects original binding, genuine acquisition/adoption retains original adapter after retirement, stale acquisition refuses and release settles exact held extent.

Prior document SHA-256 before both amendments: `6b2c37ace38cd9068bc55b74dac976ee2686a724f0ae20dba3c36624e5faec30`.


## Revision 221 — Exact SQL-J1 preparation through original counted lease path

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-5F6CB0377C7BBFAEEF32-R221-JOIN-01.** prepare_q0_join_static MUST require exact separately reviewed class, complete independent facts, original nonzero-size exact adapter pointer, scope, full descriptor equality and baseline semantics before the same opaque ApprovedStaticBinding is issued. Ordinary static, Q0 projection, global aggregate, grouped, ordered or peer review must never qualify SQL-J1. Wrong original adapter/scope refuses Denied, incorrect specialization or missing facts Unsupported. No new gate, owner callback, accounting or allocation during preparation; actual root, generation, Pending/Adopted lease, retirement and original cleanup retain existing guarantees.

**TEST-5F6CB0377C7BBFAEEF32-R221-JOIN-01 (Pass for named local owner controls only; verifies REQ-5F6CB0377C7BBFAEEF32-R221-JOIN-01).** Actual join_review_refuses_cross_specialization_and_incomplete_exact_evidence and join_review_uses_same_exact_counted_lease_adoption_and_retirement passed; all refusal cases preserve original usage/ledger, foreign bootstrap refuses approved original, actual lease adopted, retire preserves original borrowed adapter and stale acquisition refuses, exact cleanup releases retained charge.


## Revision 221 — Exact SDL-K1 preparation through original counted lease path

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-5F6CB0377C7BBFAEEF32-R221-K1-01.** prepare_k1_point_static MUST require exact separately reviewed class, complete independent facts, original nonzero-size exact adapter pointer, scope, full descriptor equality and baseline semantics before the same opaque ApprovedStaticBinding is issued. Ordinary static, Q0 projection, global aggregate, grouped, ordered or peer review must never qualify SDL-K1. Wrong original adapter/scope refuses Denied, incorrect specialization or missing facts Unsupported. No new gate, owner callback, accounting or allocation during preparation; actual root, generation, Pending/Adopted lease, retirement and original cleanup retain existing guarantees.

**TEST-5F6CB0377C7BBFAEEF32-R221-K1-01 (Pass for named local owner controls only; verifies REQ-5F6CB0377C7BBFAEEF32-R221-K1-01).** Actual point_review_refuses_cross_specialization_and_incomplete_exact_evidence and point_review_uses_same_exact_counted_lease_adoption_and_retirement passed; all refusal cases preserve original usage/ledger, foreign bootstrap refuses approved original, actual lease adopted, retire preserves original borrowed adapter and stale acquisition refuses, exact cleanup releases retained charge.

Prior document SHA-256 before this amendment: `45f34382f802ace47903bb1b7b665d6798805386b16e75b820d10a8c03473db2`.


## Revision 223 — Scoped D1C-ID1 static Registry qualification

**REQ-5F6CB0377C7BBFAEEF32-R223-01.** BootstrapAuthority::prepare_d1c_static checks exact original borrowed adapter pointer, nonzero size, scope, complete distinct D1C eligibility reference and full descriptor; captures original predecessor generation. bind_approved_static verifies exact original root and predecessor again before incrementing generation. Shared fixed preheld lease book retains exact Pending/Adopted record under original gate, retirement and adoption serialize, no allocation/provider callback/physical authority under gate. Cancellation cleanup is owner-attested only after original dependent drain; dropped token retains obligation and nonreuse remains checked.

**TEST-5F6CB0377C7BBFAEEF32-R223-01 (verifies REQ-5F6CB0377C7BBFAEEF32-R223-01).** exact_adapter_independent_facts_scope_and_predecessor; retirement_cancellation_counts_original_obligation_and_reuse_refuses. Test same-value foreign adapter and ledger, all review fields, wrong scope, unsupported profiles, stale approval/offer, pending retirement, adoption-first cleanup, duplicate release and slot nonreuse. Independent final evidence is recorded separately; real provider qualification, actual durable recovery, runtime and hosted activation remain NotRun.
