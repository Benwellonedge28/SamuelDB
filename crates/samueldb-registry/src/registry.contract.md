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

## Rev250 local counted StoreID exclusion
**REQ-5F6CB0377C7BBFAEEF32-R250-01.** Existing selected mode3 Core open claims its exact nonzero StoreID as part of the original pending Registry lease, before provider initialization. Claim admission checks original root/view/generation/role/ledger/record, precharges whole book scan outside gate, then atomically denies any same-StoreID claim already in the original root regardless of binding generation or LocalScope, including pending, adopted and retired unresolved records. No separate allocation or caller-supplied success boolean. Counted original lease owns the claim through known dependent drain; retired binding or dropped token alone does not release. Distinct StoreIDs remain independently admissible; lease ordinal stays checked monotonic, never reused. Registry book byte requirements reflect actual record size; existing policy supplies finite resource capacity rather than semantic cap. This is local additional exclusion, not a physical writer lease, external monotonic fencing record or cross-root/process proof. Ordinary static provider still must independently qualify actual serving identity and fence. The mode3 archive is inspection-only; same-store writable relocation remains held by docs/implementation/79-d1c-restore-and-promotion.md pending distinct approved external authority/transfer protocol and final recapture, and branch/import into new StoreID requires separate semantics.
**TEST-5F6CB0377C7BBFAEEF32-R250-01 (Pass, local selected fixture).** Exact original pending/adopted/retired and stale/wrong grants refuse, distinct store independently qualifies, known checked drain allows fresh higher incarnation, duplicate local attempts race with exactly one claim, actual Core open duplicate refused before initialize. Global/external writer exclusion and restore activation NotRun.

Selected D1C Registry adoption itself MUST also refuse a Pending record with no original StoreID claim; merely holding an exact static port or passing the provisional validation is insufficient. This prevents bypass even by a caller using the low-level adoption seam directly. The claim remains necessary but not sufficient for physical writer authority. A refused unclaimed adoption preserves its pending record for known cleanup or properly charged claim and adoption. G1-V adoption unchanged.

## Rev251 same-store relocation authority transition reference (test-only)

**REQ-5F6CB0377C7BBFAEEF32-R251-01.** The original RelocateSameStore operation is distinct from InspectArchive and ImportNewStore. Registry and Core retain their existing local counted StoreID/instance controls; the independent durable authority provider, not Registry's in-memory lease table, must own the authoritative persistent state and exclude old physical I/O. A complete expected predecessor is compared, not merely a generation, identity label, path, digest or success bit. Typed transfer facts below are candidates pending separately qualified issuer and original owner evidence; none creates writer authority.

The private selected test reference in registry.rs models only the nonempty sealed source-cut structural path. Its fixed-size test labels are not a canonical wire format or a root/WriterID issuer. It accepts an inert expected full record and typed phase candidate, validates shape and proposes a higher generation with checked arithmetic, compares full current record or exact proposed next record, and has no persistence, I/O, external effects, public API or connection to real Core admission. Every modeled record mutation uses a higher generation; provider wire format, journal durability and concrete fencing implementation remain unqualified. No arbitrary semantic limit on logical history is implied by the fixture. Genesis/absent coverage needs its distinct typed cut branch; it is not inferred from zeros. No new dependency or ordinary activation.

### Proposed external durable authority owner contract

The provider's durable key is the exact logical StoreID. The canonical record MUST carry complete phase-specific coordinates:

- Original nonreused authority generation and exact prior authority state, separately from any Core process-local incarnation. Typed provider-owned root identity anchored to actual exclusive durable handles, never a path/hash by itself; admitted WriterID; provider qualification and original authorized source/target scope.
- Original transfer operation identity, explicit immutable relocation mode, canonical request identity/digest, source and distinct fresh destination root+writer, authorized target identity and complete expected predecessor. Full original operation journal must retain already completed/unknown phases across process restart and detect duplicate identity with different payload, mode, root or cut.
- Complete final source cut: original selected manifest generation/digest, F/E and policy epoch, exact logical and terminal outcome state, allocation H and full ledger evidence, original sealed physical coverage writer/object/ordinal and sealed-tail digest. Digest coordinates are comparison fields, never substitutes for exact independently checked owner evidence. Source recapture must independently check abort-only and reservation/coverage changes even when F is unchanged.
- Target preparation: same source StoreID and exact captured logical state/outcomes/allocation/coverage, verified successor manifest generation checked +1 and exact parent digest, fresh original target writer/file identity (actual nonreuse independently verified), exact header-only active WAL anchored to the original sealed predecessor, checked persistent source and target custody. Root alias, changed bytes, uncertain file/parent barrier or incomplete coverage refuse.

A candidate static provider API (signatures are conceptual and not an approved graph edge) must use opaque provider-owned associated handle/evidence types. It must offer checked durable lookup of current full record and original-operation history; prepare/freeze under exact original currently assigned writer, drain in-flight writes and resolve terminal outcomes, recapture final cut; compare-and-advance original full expected record under single owner exclusion gate, return only independently qualified durable observation or explicit unknown; verify source no-writer exclusion (no stale I/O can complete afterward) and target materialization; bind original successful target assignment observation to one actual new target token and ordinary startup admission, recheck current assignment under every retained writable I/O obligation. Exact current Security/Governance authorization binds operation, scope, original full predecessor, roots, same StoreID, final cut and owner policy generation at each mutation; historical archived policy may not qualify action. A caller-owned trait implementation, copied record, path lock or boolean cannot stand in for a reviewed static provider and actual positive evidence. Resource grants and terminal obligations stay original and counted in owner gates; cancellation/retirement never indicates drain. Context and capability types, authority persistence implementation and graph review remain open; no production interface is exported by this reference.

| Predecessor | Required independent owner facts | Allowed successor |
|---|---|---|
| SourceAssigned | Exact original source identity, current authorization and provider-confirmed freeze of new admission; checked complete drain, terminal outcome resolution and refreshed exact intended final recapture | FrozenSource |
| FrozenSource | Exact original transfer/final cut and independently confirmed no old physical I/O can continue; exclusion CAS at higher generation | NoWriter |
| NoWriter | Actual independent target preparation and complete readback against original frozen cut, exact fresh root/writer/file/header/manifest, all barriers and current authorization | TargetPrepared |
| TargetPrepared | Current same full record, original verified target proof and current policy, exact durable assignment to target at higher generation | TargetAssigned |
| TargetAssigned | No implicit rollback to excluded source, no replay, no fresh writer from same transfer | terminal of original transfer |

An immediately repeated structural comparison can observe an exact proposed successor of the original expected predecessor and identical step; this only indicates matching readback shape, not actual provider commit or durable exclusion. If the current state has advanced, mismatches or is unavailable, re-resolve original transfer through the durable operation journal; never silently retry the old phase or start another writer. A new explicit operation needs separately admitted identity and current full record. Epoch exhaustion refuses before mutation; unknown authority or outcome keeps all potentially surviving obligations fenced, not inferred refunded. The source runtime handle is never repurposed for the target; local counted claim releases only upon checked old owner drain and target requires a new local nonreused incarnation. No production transfer or same-store restore activation in this revision.

**TEST-5F6CB0377C7BBFAEEF32-R251-01 (Pass; structural reference only).** exact_transfer_shape_and_immediate_lost_reply_comparison and wrong_basis_cut_or_phase_never_proposes exercise complete exact structural phase order, same StoreID and distinct root/writer, full expected predecessor mismatch, immediate same-step readback vs conflict after later advancement, stale generation, foreign operation/root/store/provider, missing ordered phases, changed same-frontier allocation/outcome/policy/tail/coverage, target successor parent/identity/header mismatch, wrong assignment or terminal rollback, checked generation overflow. Existing selected Registry and G1-V regressions remain. Actual external persistence/CAS, stale physical I/O fencing, restart/original journal, Security/Governance and production writer admission NotRun; all tests of Doc79 R250 production acceptance remain NotRun.

## Rev252 selected inert relocation encoding and structural planning
**REQ-5F6CB0377C7BBFAEEF32-R252-01.** The separately default-off relocation-fixture selector exports only inert typed records, phase candidates, private-constructed structural RelocationTransition, and readback-only RecordedIntent. The Rev251 tests remain executable; actual library selection is now available to the existing Core/StorageAPI/Native fixture chain using the narrow existing-edge reexports. No new dependency, external authority provider, ordinary writer permission, persisted production format, encryption or ordinary activation. Exact input/work and output allocation accounting uses the original RequestGrant, checked lengths, no heap outside the charged output, strict complete canonical decode. Authority generation is independent of local runtime incarnation/fence/qualification. Endpoint labels are inert and may not be used as physical root or writer proof.

Selected local wire record SDBRLR01: magic8, phase tag u8 (1 SourceAssigned, 2 FrozenSource, 3 NoWriter, 4 TargetPrepared, 5 TargetAssigned), StoreID16, authority generation u64 LE. Then tag-specific SourceAssigned endpoint (root32, writer16, provider32), or exact plan (StoreID16, original operation16/request digest32, source+target endpoints, source cut), with layout for Prepared/Assigned. Cut: manifest generation u64 LE, manifest digest32, F/E/policy u64 LE each, logical state and outcome digests32 each, allocation H u128 BE, coverage writer16, object and ordinal u64 LE, sealed-tail digest32. Layout: exact source cut, successor generation LE, parent/successor digests32 each, target active writer16, object LE, predecessor digest32, ordinal LE. Exact record lengths 113/465/809; fixed representation sizes, not semantic object/history caps. No padding, omitted fields, fallback tags or trailing bytes. Source/target plan and layout validation follows Rev251 structural invariants, with checked +1 generation and exact unchanged logical/physical cut. SourceAssigned/TargetAssigned alone expose inert candidate endpoint; intermediate phases never expose a writer candidate.

Intent SDBRLI01: magic8, expected/next lengths u32 LE, exact canonical predecessor then successor bytes. Structural preparation consumes typed candidate inputs (not independently authenticated owner facts), retains whole expected/next, checks phase/order/generation/store/original transfer and cut. Compare checks complete current vs expected or exact proposed successor; a readback-only RecordedIntent decoder checks strict canonical legal adjacency, cannot mint the original transition or actual CAS authority. Same-step exact comparison is not persisted success; advanced/conflicting/unknown operation requires external journal original-operation resolution. A copied byte record cannot attest physical source freeze, exclusion, destination identity or current policy. Independent Platform journal and Native selected owner must verify actual original physical handles/lock/effects, and actual external production authority remains NotRun. No source receipt replay or promotion.

**TEST-5F6CB0377C7BBFAEEF32-R252-01 (Pass, selected structural fixture).** Actual library encoding of all five phases, exact initial independent bytes, independent H order, exact sizes, every truncated successor and intent prefix, unknown phase, trailing bytes, oversized lengths, mismatched operation digest, original typed successor/readback compare and checked output cleanup. Prior two structural tests and ordinary Registry tests retained. External physical authority and persistent production format NotRun.

## Rev253 selected local original-source retirement
**REQ-5F6CB0377C7BBFAEEF32-R253-01.** The selected default-off local old-source Registry exclusion retains the complete inert FrozenSource predecessor (same adjacent NoWriter plan), matching the original adopted lease StoreID and provider qualification. The original local lease id, root and binding remain authoritative; copied physical labels are not physical root proof. Exact first marker wins; unequal repeated marker refuses. Live adapter validation refuses immediately, cleanup alone remains possible. Known owner retirement moves the original grant out for settlement, leaving the already precharged bounded book slot as an irreversible same-root excluded StoreID tombstone. No allocation, destructor of retained grant, or provider callback under the Registry gate; unresolved grants remain retained. Other stores and ordinary unmarked claims retain existing behavior. Capacity is host-configured; exhaustion fails closed without dropping tombstones. No global lock, external authority, physical writer exclusion, durable journal record, or target admission.
**TEST-5F6CB0377C7BBFAEEF32-R253-01 (Pass, local selected fixture).** selected_old_source_retirement_keeps_counted_local_exclusion: wrong StoreID refuses without closing; actual adopted original lease fences live effects; unequal operation refuses after selection; incomplete provider retirement prevents close; known owner drain permits close but duplicate ordinary open refuses before initialization; unknown original reservation remains counted and ordinary close cannot bypass it. Existing unmarked close and same-root reopening regressions pass. External rollback-resistant authority, physical recapture and target assignment remain NotRun.

## Rev257 approved private-only settlement/handoff responsibility (design only)
**REQ-5F6CB0377C7BBFAEEF32-R257-SETTLE-01.** Doc79 SETTLE-03 local private handoff design only: exact original adopted private StoreID claim enters PrivateHandoffPending keyed by one owner-minted nonreused settlement identity, full original operation/outcome/claim/child/plan/authority basis and precharged fresh reviewed successor reservation. All ordinary same StoreID opens, old live validation and ordinary release/adoption refuse in every selected intermediate state. Preserve exact immutable old record and count its private quarantine claim even after original old lease grant is moved once into checked owner disposal escrow outside lock. Before actual positive old grant disposal and original exact Core private-child settlement, remain pending; unknown effects/accounting hold. Once exact OldPrivateLeaseSettled, one Registry gate conditionally compares complete predecessor and proposed successor and atomically transfers *logical private claim ownership* to separately reserved fresh nonreused PendingPrivateSuccessor plus old immutable retired provenance. No ordinary-free interval, two serving owners, nested Core lock, callback/heap growth/destructor under gate, or writer authority. Pending reservation is accounted separately, not a live claim or writer, and successor must independently qualify physical exclusive custody/current target policy before selected private adoption. The exact old token cannot release/operate/claim successor. Immediate lost local reply resolves only identical original record in same live Registry root; later/foreign/unknown record refuses. No production durable Registry journal or rollback exclusion inferred.
**TEST-5F6CB0377C7BBFAEEF32-R257-SETTLE-01 (NotRun; proposed runtime acceptance).** Applicable Doc79 TEST-2D0056164B90146D16DB-R257-SETTLE-01 through -05 controls; verify exact positive owner evidence, foreign/stale/conflicting/incomplete and unknown refusal, uninterrupted ordinary exclusion and no public receipt, with every claimed cleanup and local handoff checked independently. Existing Rev257 runtime remains unchanged; no production or successor writer qualification inferred.

## Revision 258 — selected private settlement

S1 records exact original lease, selected child, settlement id and full charged basis plus separately reviewed successor binding and precharged successor reservation. S3 accepts matching child escrow receipt before moving old lease, then requires matching old lease receipt. S4 replaces one existing claim in one Registry gate, retains original immutable provenance and fresh ordinal, moves reserved successor grant to nonserving PendingPrivateSuccessor, no vacancy. Ordinary release/live/claim and relocation refuse original private mark; lost reply resolves only same exact old rooted token/full record. No runtime S5 or production authority.

Traceability: Doc79 SETTLE-01–06; selected local execution evidence separately recorded, production and S5 NotRun.

## Revision 259 — selected nonserving successor custody

Selected exact completed S4 pending-private claim is nonreused and never vacant. One-use QualificationPending retains fresh exact private child identity, same root/old/successor/full record and active distinct reviewed static binding; qualification requires same exact held child and separately verified concrete owner custody. QualifiedPrivateCustody remains PendingPrivateSuccessor accounting, without ordinary live/release/adopt or writer. Unknown selection retains claim and child, repeated qualification refused; original S4 lookup remains diagnostic against exact predecessor/successor record only. No activation of actual append owner or public state.

Traceability: Doc79 SETTLE-02/04/05/06 and SETTLE-04 future admission acceptance. Scoped fixture custody evidence separately recorded; actual private write/StageNext, production and publication NotRun.

## Revision 260 — selected exact private dispatch

Actual S5 selected qualification retains exact charged next operation preimage and opaque rooted private claim. Exact prepared state, old and successor record/lease/current binding, actual original child identity and new independent Resource dispatch lineage checked before one-use DispatchPending. No ordinary-free interval or live/new claim. Commit marker from independently verified trusted Core typed owner, NoSubmission or Unresolved distinct; no second selected dispatch, retry, ordinary adoption or release. S4 same-original diagnostic remains nonserving at every later phase; actual semantic/physical authority outside Registry. Known attempt disposal checked at Core before positive marker; uncertain owner/debt remains retained.

Traceability: Doc79 CONT-02/05/06/07. Selected fixture evidence separately recorded; production, serving Model adoption, subsequent stages and PublishImport NotRun.

## Revision 261 — exact post-row recovery and owner retirement

Same exact actual private row claim records once-only recovery, recovered and retirement phases under original fresh owner; actual same rooted claim/current binding/full retained operation and S4 record and fresh independent Resource lineage mandatory. Row retirement stores exact fresh row child and lease escrow expectations; only matching actual child receipt moves row lease outside gate, matching exact lease receipt records RowRetiredClaimHeld. Record remains in same original charged slot with StoreID continuously unavailable to ordinary claim; no vacancy or unplanned new owner. Failed/uncertain recovery or retirement remains quarantined. Old create receipts cannot substitute. No serving or production authority.

Traceability: Doc79 CONT-06/07; actual selected local owner recovery/disposition evidence separately recorded, new next-operation owner and production/publication NotRun.

### Rev262 exact post-retirement whole-plan disposition (selected local fixture)

**REQ-R262-PRIVATE-PLAN-DISPOSITION-01.** Default-off `private-staging-plan-disposition-fixture` extends the exact preceding private row recovery selector only through existing Core → Registry dependency. The actual original `RowRetiredClaimHeld` record, unchanged rooted binding/StoreID, completed original child and lease disposal receipts, exact prior operation and retained full approved basis/record MUST be checked before a distinct nonreused charged review attempt is selected. Current owner MUST independently re-observe complete real physical bytes, complete exact typed replay and immutable full reviewed plan, and revalidate current independent disposition policy. Complete and remaining are separate nonserving terminal review dispositions; counts do not themselves prove coverage. Remaining MUST preserve the exact independently derived first unsubmitted scoped operation's full canonical identity in a charged original lineage buffer, never a hash-only substitute or newly generated request. No ordinary vacancy, serving lease, receipt, publication, new writer, second append or external authority is created. Unknown selected review or final recheck failure remains sticky and holds original claim and unresolved debt; stale binding, foreign attempt, prior operation reuse, duplicate selection and differing exact record MUST refuse. Actual subsequent-stage custody/publication requires distinct approved and qualified owner transition; no automatic activation. Verification requires actual independent linked fixture and strict selected/ordinary tests; source evidence only, no production claim.

**INV-R262-PRIVATE-PLAN-DISPOSITION-02.** This cell has exactly one genuine admitted and retired row; a committed roster count other than one MUST refuse even before a positive disposition. Future multiple-committed-stage support requires individually checked prior owner transition evidence.

### Rev263 actual next private owner admission (selected local fixture)

**REQ-R263-PRIVATE-NEXT-OWNER-01.** Separate default-off `private-staging-next-owner-fixture` extends exact prior plan disposition only via existing Core → Registry dependency. Fresh static reviewed adapter binding MUST have strictly greater generation and distinct runtime owner/lease sequence, while same original StoreID and scope stay continuously held. Original S4/create and first-row disposition, immutable reviewed full plan and exact previously selected first unsubmitted operation record remain unchanged. Exact old PlanRemainingHeld one committed stage and nonempty suffix, exact original typed terminal and full record, genuine current separately reviewed active binding, distinct grant root, separately charged lease and child MUST be checked before one gate changes the existing counted nonserving slot to fresh pending-private owner. Prior lease identities are never reused; ordinary store claim remains unavailable. Actual static owner MUST independently retain and recheck exact physical current read custody, current independent authorization and original full semantic roster, exact new next-only intent; no append or writer capability. Typed actual custody is moved only after exact current permit and observed next identity validation; produced custody and exact new child/lease remain held when any later result is unknown. Stale, foreign, complete, duplicate, changed record or operation, revoked current proof cannot yield new positive qualification. No public receipt, ordinary open, second stage execution, or production authority. Separate future dispatch and subsequent-stage owner recovery/retirement require independently qualified owner interfaces. Tests cover actual linked remaining and hostile controls; source evidence only, not production validation.

### Rev264 exact distinct next private dispatch (selected local fixture)

**REQ-R264-PRIVATE-NEXT-DISPATCH-01.** Separate default-off `private-staging-next-dispatch-fixture` extends exact qualified next-owner selector on existing Core → Registry dependency. Exact fresh selected owner/child/lease, previous retired row and original create identities, immutable retained full S4/plan and exact independently reviewed first unsubmitted operation record MUST match before any selected preparation. Distinct fresh one-use Resource dispatch lineage MUST enter DispatchPrepared before owner preparation; checked current provider-only custody and independent current authorization MUST precede DispatchPending and actual side effect. Actual typed owner MUST verify exact same physical WAL writer/object and original complete current prefix, append only approved next canonical extent, checked independent same-FD barrier and actual distinct readback/typed replay, separate current final authorization. Next transaction must differ from both original create and previous committed row transaction; position previous+1, terminal ordinal previous+positive effect count+2, checked arithmetic and unchanged pair. Known private committed vs independently proven NoSubmission are distinct; neither grants ordinary serving, new dispatch, public receipt or recovered Model ownership. Any selected unknown or current policy/record/physical failure remains sticky and preserves exact fresh counted lease, child and actual owner custody. No retry/new operation or inferred abort; only exact original effect resolution may proceed under a separately approved future lifecycle. Verification uses real linked fixture and strict selected/ordinary tests, no production qualification.
