---
document_id: "SDB-DOC-17CDE9451D30A8003868"
title: "Rust contract: crates/samueldb-registry/src/provider.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-registry/src/provider.rs"
contract_level: 4
design_path: "crates/samueldb-registry/src/provider.contract.md"
implementation_path: "crates/samueldb-registry/src/provider.rs"
parent_contract: "docs/implementation/crates/registry.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-17CDE9451D30A8003868-813FFB0E44","REQ-17CDE9451D30A8003868-6D2BA34116","REQ-17CDE9451D30A8003868-R149-01","REQ-17CDE9451D30A8003868-R149-02","REQ-17CDE9451D30A8003868-R156-01","REQ-17CDE9451D30A8003868-R157-01","REQ-17CDE9451D30A8003868-R161-01","REQ-17CDE9451D30A8003868-R167-01","REQ-17CDE9451D30A8003868-R223-01"]
test_ids: ["TEST-17CDE9451D30A8003868-A2E94225D0","TEST-17CDE9451D30A8003868-E3641F06A0","TEST-17CDE9451D30A8003868-3C46EDE415","TEST-17CDE9451D30A8003868-R149-01","TEST-17CDE9451D30A8003868-R149-02","TEST-17CDE9451D30A8003868-R156-01","TEST-17CDE9451D30A8003868-R157-01","TEST-17CDE9451D30A8003868-R161-01","TEST-17CDE9451D30A8003868-R167-01","TEST-17CDE9451D30A8003868-R223-01"]
referenced_requirement_ids: ["F01","F53"]
prior_document_sha256: "bc772fd952a7d6bcfbf8aa42372ef6ef0cd8facc584c1c3a38174c91010fffec"
source_revision: "Rev145"
coverage_status: "R167 Q0 scoped D4 handoff and adjacent design boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2dc220d45764ebfd8fa94f38eae43357884c9d12d2cdc8c5abb1fac699cffe2f"
paired_requirement_tests: [{"requirement":"REQ-17CDE9451D30A8003868-R149-01","test":"TEST-17CDE9451D30A8003868-R149-01","status":"NotRun"},{"requirement":"REQ-17CDE9451D30A8003868-R149-02","test":"TEST-17CDE9451D30A8003868-R149-02","status":"NotRun"},{"requirement":"REQ-17CDE9451D30A8003868-R156-01","test":"TEST-17CDE9451D30A8003868-R156-01","status":"NotRun"},{"requirement":"REQ-17CDE9451D30A8003868-R157-01","test":"TEST-17CDE9451D30A8003868-R157-01","status":"NotRun"},{"requirement":"REQ-17CDE9451D30A8003868-R161-01","test":"TEST-17CDE9451D30A8003868-R161-01","status":"NotRun"},{"requirement":"REQ-17CDE9451D30A8003868-R167-01","test":"TEST-17CDE9451D30A8003868-R167-01","status":"NotRun"},{"requirement":"REQ-17CDE9451D30A8003868-R223-01","test":"TEST-17CDE9451D30A8003868-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-registry/src/provider.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-registry/src/provider.rs` · **Owner:** [registry authority](../../../docs/implementation/crates/registry.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F53](../../../docs/implementation/features/F53.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved descriptor, capability and owner contract → scoped qualified port

This file operates inside the registry boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

## Migration and provider handoff (R080)

Bind dispatch to revision, scope and authorized effect. Retirement blocks new pins while hard revoke invalidates live use where governed. An already opened read port cannot issue a write or automatically substitute successor code.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**AcquireQualifiedPort(activated binding, requested mode, live owner context, resource bound) → scoped owned port or refusal.** Match admitted descriptor and generation before reserving the port and refuse unqualified optional operations. A provider qualified for read only cannot open a writer, including protected P1R1; dropping a port releases reservations but does not withdraw committed authority.

## Paired interface R089 · O06

[Integration rule O06](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o06) · [Counterpart](../../../crates/samueldb-extension-api/src/capability.contract.md).

**O06 producer → Extension Capability (crates/samueldb-extension-api/src/capability.rs).** Select activated qualified provider binding under current registry generation, exact mode and owner context; return scoped port lease, not host effect grant. Read-only port succeeds within read qualification but cannot yield a protected writer. On refusal retire transient selection lease without side effects.

## Implementation acceptance R095-OPS-21

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B21.** One immutable provider entry qualifies for the read mode only. Authorized exact same-generation read gets a scoped port; requesting a writer (including protected P1R1) or rotating generation between lookup and port admission yields zero port acquisitions. Release input evidence immediately on refusal; no automatic alternate provider.

## End-to-end schedule R099-O05-3

[Implementation schedule O05](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o05) · [Step 1](../../../crates/samueldb-registry/src/descriptor.contract.md#end-to-end-schedule-r099-o05-1) · [Step 2](../../../crates/samueldb-registry/src/registration.contract.md#end-to-end-schedule-r099-o05-2). Documentary acceptance only; not executed.

**O05 · Borrow only activated mode.** Existing independently approved active binding yields scoped read port; staged-only candidate or read-only port requested as writer cannot dispatch any runtime work. Registry generation change requires fresh matching proof. Closing read port releases reservation and establishes no provider rollback or writable protected profile.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Active-port sign-off.** Link owner activation evidence to exact requested mode/profile, then independently observe port borrowing and release counters. Staged-only or readonly-qualified candidate may not satisfy write request, including protected P1R1; no port is created. A caller demonstrating read success cannot use it as evidence for broader authority.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Require activated registry binding with exact ProviderDescriptor, matching current generation and requester-approved mode before lending scoped qualified port under resource policy. Registry selection does not itself confer mutation rights. Staged/discovered provider or read-only profile cannot be used as writer, including protected P1R1; absent evidence fails without autoactivation or alternate provider.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

**Failure decisions:** Staged-only descriptor or absent required mode refuses without callable port acquisition; correct qualification first. If generation changes after selection but before loan, release temporary proof and reselect under current view rather than borrow alternate provider implicitly. Closing an already issued scoped port retires resources without changing authoritative placement or durable decision.

## Master clause reconciliation R120 M29-003

[Pinned master clause M29-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1241-L1241) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m29-003). Reviewed-partial; design only, runtime NotRun.

An optional index provider qualifies for its named comparator, coverage, operation and authorization contracts, not index semantics merely from registration kind. Missing exact partition/cut coverage cannot produce candidates claimed complete. An admitted read port grants no builder/catalog activation authority; clearly separate fallback to a separately admitted exact reference only where owning planner explicitly approves it.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** The direct G1-V slice can depend on an explicitly admitted volatile memory provider, not dynamic extension/provider activation. Optional port requires descriptor qualification, exact active generation and effect scope, independently tested stale/staged and read-only-vs-writer controls. Missing evidence keeps that provider unadvertised without choosing a weaker backend or protected writer.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Registry depends only on error/resource crate seams and admits inert provider descriptors/qualified ports through owner-mediated registered evidence. Do not import extension, core or concrete storage/backend to manufacture a ready implementation. Unactivated, mode-incompatible or unsupported binding yields no port, no writer and no alternate automatic registration.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Real G1-V owner receives explicitly qualified volatile memory provider through existing admitted abstraction. Present a staged or unavailable descriptor with the same display name; independent provider-open counters show no active port and no fallback. Review artifact links chosen immutable binding and refusal witness to exact profile; no optional dynamic provider load/WAL file may appear.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-EXT-009 · Provider-backed type binding](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-009)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L27: Migration and provider handoff (R080) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L77: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R112 | Review section |
| Serialization | L99: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R122 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-17CDE9451D30A8003868-813FFB0E44 | 12 | requirement_group |
| REQ-17CDE9451D30A8003868-6D2BA34116 | 17 | requirement_group |
| TEST-17CDE9451D30A8003868-A2E94225D0 | 22 | evidence_group |
| TEST-17CDE9451D30A8003868-E3641F06A0 | 55 | evidence_group |
| TEST-17CDE9451D30A8003868-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Owner-mediated qualified port request consumes current active immutable registry binding, exact selected capability/version/profile, requester scope and resource/admission evidence. Returns only scoped port loan or refusal, never invents ready provider from metadata. Actual provider behavior and transaction authority stay with owners.

Controlling and related design paths: [registry.md](../../../docs/implementation/crates/registry.md) · [negotiation.contract.md](negotiation.contract.md) · [registration.contract.md](registration.contract.md) · [registry.contract.md](registry.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

### Normative behaviour and paired verification

**REQ-17CDE9451D30A8003868-R149-01.** MUST verify current active binding, artifact digest, exact generation and requested mode/qualification before borrowing an owner-supplied port; staged/discovered descriptors or read-only capability cannot become writer. Revalidate at actual borrow boundary; earlier negotiation offer is inert evidence.

**TEST-17CDE9451D30A8003868-R149-01 (NotRun; verifies REQ-17CDE9451D30A8003868-R149-01).** Inject preapproved volatile memory provider P and a staged descriptor with same display name but digest Q; select P under matching G1-V generation and observe only its scoped volatile port. Replace active binding before a second borrow, pass stale P offer or staged Q offer: both refuse, with zero calls to Q and no fallback filesystem/WAL/provider activation.

**REQ-17CDE9451D30A8003868-R149-02.** MUST account for port loan and release exactly once under existing resource policy, retain old bindings only for eligible pinned uses and revalidate required scope/current grant at the use boundary. Closing/cancelling a borrowed port neither changes authoritative active registration nor proves operation success/abort.

**TEST-17CDE9451D30A8003868-R149-02 (NotRun; verifies REQ-17CDE9451D30A8003868-R149-02).** Under one admitted scoped port loan inject owner result and close response failure; retire the loan without changing activation generation or pretending commit outcome. Attempt late duplicate close and a new scope-mismatched loan: no unrelated capacity refund or new port. Record actual port open/close and owner decision counters separately.

### Applicability and open decisions

Runtime borrowing is conditional on owner-approved port contracts; G1-V has injected volatile memory only, not durable storage, W1, listeners or dynamic code. P1R1 read-only or other optional modes cannot graduate from G1-V evidence.

**Open before D4:** Actual port type/lease policy and owner-supplied implementation evidence must be qualified, including Safe Rust closure and stale-binding use behavior. No permission to construct concrete provider implementations or issue writer/receipt evidence.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

Generic registry-owned active binding, not Core-specific types: ActiveBinding<'h,P> privately holds exact &'h P selected during trusted static binding, registry identity, active generation, immutable descriptor/artifact/effect-set identity, role and local scope. AcquireQualifiedPort<'h,P>(&ActiveBinding<'h,P>, &QualifiedRegistryView, RequestedRole, ScopedGrant) -> Result<QualifiedPort<'h,P>, G1vError> validates current owner generation and role/scope, issues private-field non-Clone QualifiedPort containing same reference and accounted lease. Registry constructs token; no public conversion from descriptor, lookup, raw address, detached replacement candidate or arbitrary generic type assertion. Core borrows enclosed reference through read-only accessor and validates against admitted context/current view before adoption. Release closes only original scoped lease once; retirement preserves independently pinned prior borrowers until drain. P may be host-owned object borrowed for 'h; no boxed provider, dynamic loading, raw pointer, FFI, forced static allocation or concrete provider dependency. Registry owns accepted binding, not semantic values, tenant admission, transaction commit or public Ready. Reviewed static record is independently approved host input, not proof of runtime qualification or sole implementor self-attestation.

Controlling design references: [registry.contract.md](registry.contract.md) · [negotiation.contract.md](negotiation.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [registry.md](../../../docs/implementation/crates/registry.md).

**REQ-17CDE9451D30A8003868-R156-01.** QualifiedPort MUST be minted solely by owning registry from exact active binding and MUST carry same borrowed adapter and scoped lease, not replacement candidate.

**TEST-17CDE9451D30A8003868-R156-01 (NotRun; verifies REQ-17CDE9451D30A8003868-R156-01).** NotRun: select admitted A; candidate B with equal role/display name cannot be substituted because acquisition has no replacement parameter, and its foreign binding token is rejected. Retire A while admitted borrow drains; prior lease cannot initialize new handle.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

The QualifiedPort<'h,P> lifetime covers both the exact host-owned &'h P adapter and the registry owner reference used to manage its counted binding lease (choose a common borrow lifetime no longer than either owner). It carries private pending lease ID, registry identity, binding generation/descriptor/role/scope plus exact adapter reference; no raw generation alone proves current eligibility. Owner operations validate_pending_for_initialize(&QualifiedPort, expected context identity) and adopt_pending(&mut QualifiedPort, expected context identity) run live registry checks and exact lease transition as specified in registry; Root Ready requires the lease state Adopted. Release_pending_or_adopted consumes/disposes only that lease after exact provisional/active instance drain. A released, foreign or already adopted token cannot be reused to initialize a second instance. Detached views are inert offers; no new global singleton, credential or dynamic loader. Private fields and counted ownership govern safe API callers; trusted host is still explicit trust boundary.

Controlling design references: [registry.contract.md](registry.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [database_builder.contract.md](../../samueldb-core/src/database_builder.contract.md).

**REQ-17CDE9451D30A8003868-R157-01.** MUST bind the qualified lease to live registry owner and adapter lifetimes, exact pending/adopted state and one instance adoption.

**TEST-17CDE9451D30A8003868-R157-01 (NotRun; verifies REQ-17CDE9451D30A8003868-R157-01).** NotRun: acquire Pending from root R for A; attempt adoption under independently created R2 view with equal labels and generation, then repeat adoption after successful R adoption. Both invalid attempts refuse; exactly one adopted instance and no extra lease return. Compile negative: a handle borrowing R/A cannot outlive either.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

For mode3 reuse the generic statically borrowed provider binding and counted lease lifecycle as a distinct profile instance, not G1-V qualification. The exact common lifetime covers host owner reference and registry lease owner; private non-clone live token binds static adapter identity, selected build/profile, root/scope, current registry generation/role. It includes owner validation only, not writer lease issuance or physical capability proof; those belong admitted provider. Pre-initialize check and Pending→Adopted move operate on exact record; one adapter/reference cannot be substituted by detached descriptor or second provider after recovery. No serialized live token; dispose exact pending/adopted lease only when matching instance obligation proves drain.

Controlling design references: [registry.contract.md](registry.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [provider_set.contract.md](../../samueldb-composition/src/ports/provider_set.contract.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-17CDE9451D30A8003868-R161-01.** MUST bind the mode3 QualifiedPort to the exact live static adapter and registry owner lifetime with one counted lease, no detached reconstruction.

**TEST-17CDE9451D30A8003868-R161-01 (NotRun; verifies REQ-17CDE9451D30A8003868-R161-01).** Proposed NotRun: compare pending token bound to provider A with metadata-equivalent B; reject provisional initialization with B and preserve A counted until exact owned cleanup.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V Q0 only. No new graph edge, parser/runtime activation, replay, protocol serialization or storage format change. A valid bound adapter is pre-registered under existing authority, not inferred from available behavior.

Controlling design references: [registry.contract.md](registry.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-17CDE9451D30A8003868-R167-01.** The Q0 borrowed binding MUST identify exact already-adopted adapter and issuing registry lease, not a public identity string, trait implementation, or candidate descriptor. Lookup/adoption completes before Core attempt admission; keep eligible pin for cleanup, with no registry lock under Core final transfer.

**TEST-17CDE9451D30A8003868-R167-01 (NotRun; verifies REQ-17CDE9451D30A8003868-R167-01).** NotRun: Install two synthetic adapter instances with equal labels and differing exact registrations; only adopted one may be used. Retire it after admission; no substitution, nested registry gate, or claim that retirement authorizes a result.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 223 — Scoped D1C-ID1 static Registry qualification

**REQ-17CDE9451D30A8003868-R223-01.** Existing borrowed ActiveBinding and non-clone QualifiedPort lifecycle is reused without introducing provider callbacks. Pending validation and single adoption depend on exact original root, mode3 descriptor, scope and counted record; retirement blocks pending live use and adoption but cleanup retains exact original adapter reference. Only trusted Core owner after actual drain may release exact reservation once; no live token serialization or physical writer authority.

**TEST-17CDE9451D30A8003868-R223-01 (verifies REQ-17CDE9451D30A8003868-R223-01).** retirement_cancellation_counts_original_obligation_and_reuse_refuses: foreign registry/ledger, scope, retirement-before-adoption, duplicate adoption, exact cleanup/release, old offer and slot reuse refuse. Independent final evidence is recorded separately; real provider qualification, actual durable recovery, runtime and hosted activation remain NotRun.

## Rev250 exact local pending StoreID claim
**REQ-17CDE9451D30A8003868-R250-01.** QualifiedPort forwards selected mode3 local claim on original pending record only; exact root/current view and Resource ledger checked, one-shot nonzero logical StoreID, Registry serializes against counted records including prior retired generations. Claim neither creates a writer nor changes the meaning of existing static lease or cleanup. Core MUST claim before actual adapter initialize. Public inert Registry metadata cannot prove external durable authority; trusted owner remains independently responsible for actual checked drain.
**TEST-17CDE9451D30A8003868-R250-01 (Pass, local selected fixture).** Original pending lease claim, duplicate/foreign/stale refusal and higher nonreused successor after exact original disposal, with actual simultaneous local claims. External authority and writable restore NotRun.

The selected D1C adopt_pending path requires the original preexisting Registry StoreID claim. Direct adoption without that claim refuses, leaves the original pending record counted, and cannot grant writer authority; G1-V adoption unchanged.

## Rev253 selected local original-source retirement
**REQ-17CDE9451D30A8003868-R253-01.** The selected default-off relocation-fixture adds original adopted QualifiedPort local-source fencing and exact selected marker observation. It uses only the existing typed inert FrozenSource→NoWriter transition and the original counted lease; no serialized identity, generic external authority or physical-cut witness is created. Trusted Core must invoke after taking admission-close ownership and never release unknown custody. Cleanup remains available to the actual original owner, while ordinary live validation is refused.
**TEST-17CDE9451D30A8003868-R253-01 (Pass, local selected fixture).** selected_old_source_retirement_keeps_counted_local_exclusion: wrong StoreID refuses without closing; actual adopted original lease fences live effects; unequal operation refuses after selection; incomplete provider retirement prevents close; known owner drain permits close but duplicate ordinary open refuses before initialization; unknown original reservation remains counted and ordinary close cannot bypass it. Existing unmarked close and same-root reopening regressions pass. External rollback-resistant authority, physical recapture and target assignment remain NotRun.

## Rev257 approved private-only settlement/handoff responsibility (design only)
**REQ-17CDE9451D30A8003868-R257-SETTLE-01.** Doc79 SETTLE-03 separate selected claim-handoff provider roles design only: original adopted QualifiedPort is private-quarantined and may only participate in exact original selected cleanup/settlement, never ordinary live validation or release. Successor reservation is separately precharged, fresh nonreused lease/binding and reviewed exact private target owner; it is pending non-serving, not a QualifiedPort projection for ordinary open. Atomic Registry transition invalidates old token while continuously retaining private StoreID claim, with original old grant exact once-only checked disposal independently verified before transfer. A selected private successor token is created only after independent actual current physical owner and target policy checks for that precise pending record; it cannot be converted to ordinary D1C writer or source authority. No caller-minted token, raw label, copied bytes, ordinary release, unsafe bypass or inferred cleanup. Lost response resolution only exact original settlement ID and full predecessor/successor; never fabricate second claim.
**TEST-17CDE9451D30A8003868-R257-SETTLE-01 (NotRun; proposed runtime acceptance).** Applicable Doc79 TEST-2D0056164B90146D16DB-R257-SETTLE-01 through -05 controls; verify exact positive owner evidence, foreign/stale/conflicting/incomplete and unknown refusal, uninterrupted ordinary exclusion and no public receipt, with every claimed cleanup and local handoff checked independently. Existing Rev257 runtime remains unchanged; no production or successor writer qualification inferred.

## Revision 258 — selected private settlement

Original exact adopted private selected child mark prevents ordinary release/live use. Only separately reviewed fresh active same-root binding can reserve successor. Exact original child and old lease escrow expectations bind narrow selected trusted-Core transitions. Original stale token can only resolve exact transfer record, never serve successor.

Traceability: Doc79 SETTLE-01–06; selected local execution evidence separately recorded, production and S5 NotRun.

## Revision 259 — selected nonserving successor custody

Preflight selected qualification authenticates original stale rooted token, actual move-only completed handoff and distinct independently reviewed current successor adapter before work charge. Exact separate fresh Resource attempt root and descendant child are mandatory; no release or serving adoption.

Traceability: Doc79 SETTLE-02/04/05/06 and SETTLE-04 future admission acceptance. Scoped fixture custody evidence separately recorded; actual private write/StageNext, production and publication NotRun.
