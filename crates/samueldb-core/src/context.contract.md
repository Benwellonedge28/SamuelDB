---
document_id: "SDB-DOC-24EF303C4D3966223527"
title: "Rust contract: crates/samueldb-core/src/context.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 12
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-core/src/context.rs"
contract_level: 4
design_path: "crates/samueldb-core/src/context.contract.md"
implementation_path: "crates/samueldb-core/src/context.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-24EF303C4D3966223527-813FFB0E44","REQ-24EF303C4D3966223527-6D2BA34116","REQ-24EF303C4D3966223527-R149-01","REQ-24EF303C4D3966223527-R149-02","REQ-24EF303C4D3966223527-R158-01","REQ-24EF303C4D3966223527-R161-01","REQ-24EF303C4D3966223527-R167-01","REQ-24EF303C4D3966223527-R214-01","REQ-24EF303C4D3966223527-R215-01","REQ-24EF303C4D3966223527-R216-01","REQ-24EF303C4D3966223527-R217-01","REQ-24EF303C4D3966223527-R221-JOIN-01","REQ-24EF303C4D3966223527-R221-K1-01","REQ-24EF303C4D3966223527-R223-01","REQ-24EF303C4D3966223527-R224-01"]
test_ids: ["TEST-24EF303C4D3966223527-A2E94225D0","TEST-24EF303C4D3966223527-C5E10E3BB0","TEST-24EF303C4D3966223527-D1764D4AC7","TEST-24EF303C4D3966223527-R149-01","TEST-24EF303C4D3966223527-R149-02","TEST-24EF303C4D3966223527-R158-01","TEST-24EF303C4D3966223527-R161-01","TEST-24EF303C4D3966223527-R167-01","TEST-24EF303C4D3966223527-R214-01","TEST-24EF303C4D3966223527-R215-01","TEST-24EF303C4D3966223527-R216-01","TEST-24EF303C4D3966223527-R217-01","TEST-24EF303C4D3966223527-R221-JOIN-01","TEST-24EF303C4D3966223527-R221-K1-01","TEST-24EF303C4D3966223527-R223-01","TEST-24EF303C4D3966223527-R224-01"]
referenced_requirement_ids: ["F01","F04","F20","P099"]
prior_document_sha256: "c0d42dafcee22ae79a6896d30cead5298748e183fb4307af915c542a454b6497"
source_revision: "Rev145"
coverage_status: "R167 Q0 scoped D4 handoff and adjacent design boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ae8806a975faab936565367fae07a9b3f771875701727ee89ccdeccba65f3473"
paired_requirement_tests: [{"requirement":"REQ-24EF303C4D3966223527-R149-01","test":"TEST-24EF303C4D3966223527-R149-01","status":"NotRun"},{"requirement":"REQ-24EF303C4D3966223527-R149-02","test":"TEST-24EF303C4D3966223527-R149-02","status":"NotRun"},{"requirement":"REQ-24EF303C4D3966223527-R158-01","test":"TEST-24EF303C4D3966223527-R158-01","status":"NotRun"},{"requirement":"REQ-24EF303C4D3966223527-R161-01","test":"TEST-24EF303C4D3966223527-R161-01","status":"NotRun"},{"requirement":"REQ-24EF303C4D3966223527-R167-01","test":"TEST-24EF303C4D3966223527-R167-01","status":"NotRun"},{"requirement":"REQ-24EF303C4D3966223527-R214-01","test":"TEST-24EF303C4D3966223527-R214-01","status":"NotRun"},{"requirement":"REQ-24EF303C4D3966223527-R215-01","test":"TEST-24EF303C4D3966223527-R215-01","status":"NotRun"},{"requirement":"REQ-24EF303C4D3966223527-R216-01","test":"TEST-24EF303C4D3966223527-R216-01","status":"NotRun"},{"requirement":"REQ-24EF303C4D3966223527-R217-01","test":"TEST-24EF303C4D3966223527-R217-01","status":"NotRun"},{"requirement":"REQ-24EF303C4D3966223527-R221-JOIN-01","test":"TEST-24EF303C4D3966223527-R221-JOIN-01","status":"Pass"},{"requirement":"REQ-24EF303C4D3966223527-R221-K1-01","test":"TEST-24EF303C4D3966223527-R221-K1-01","status":"Pass"},{"requirement":"REQ-24EF303C4D3966223527-R223-01","test":"TEST-24EF303C4D3966223527-R223-01","status":"NotRun"},{"requirement":"REQ-24EF303C4D3966223527-R224-01","test":"TEST-24EF303C4D3966223527-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-core/src/context.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-core/src/context.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F04](../../../docs/implementation/features/F04.md), [F20](../../../docs/implementation/features/F20.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized session, selected isolation, resource grant and named deadline yield a pinned operation or transaction context.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind tenant, database and commit domain before attaching qualified snapshot/catalog/policy epochs; preserve effective restrictions at operation boundaries.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Stale required metadata or scope mismatch returns a typed pre-effect refusal without accessing another tenant's facts.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Use equal local snapshot positions at two stores and reject the foreign context rather than treating the positions as comparable.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped database handles and truthful public outcomes (R080)

Keep the semantic snapshot identity immutable throughout the operation, even if a current authorization gate tightens before a later batch. Authorization change can stop access but cannot refresh historical catalog, data or transaction coordinates. Release every acquired pin on a partial context-construction failure. Verify permission loss between batches does not leak the next batch or move a cursor to head.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M05-042](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-042), [M05-049](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-049), [M05-050](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-050), [M05-052](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-052), [M06-013](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-013), [M57-006](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-006), [M57-027](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-027).

Hand all providers one scope-binding basis pinned to the same authoritative principal, cut and grant. Providers return provisional evidence, not self-issued access decisions or uncharged mutable permits. Verify separately executing graph and relational access under the same request cannot create a second authorization basis or spend its parent reservation twice.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: live DatabaseId/incarnation-scoped handle, operation kind, profile, grant and deadline. Output: an immutable admitted basis referencing an owner-issued pin, or typed pre-effect refusal. Compare lifecycle generation and scope before consulting descriptor/row existence; then acquire the qualified pin under the snapshot boundary. If acquisition fails after obtaining an owned grant, return the grant before refusal. Test foreign handle with malformed payload: scope refusal wins without a payload diagnostic or provider read.

## Paired interface R090 · F04

[Integration rule F04](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f04) · [Counterpart](../../../crates/samueldb-core/src/identity.contract.md).

F04 consumer of core/src/identity: recheck reference scope, authorized operation and current mapping/policy if required before allocating active grant and snapshot dependencies. A valid mapped subject without this operation permission owns no new pin. Test issuer B presents a scope-valid subject form mapped under A; response omits which row or object would otherwise resolve.

## Paired interface R093 · R02

[Integration rule R02](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r02) · [Counterpart](../../../crates/samueldb-core/src/prelude.contract.md).

R02 owner paired with core/src/prelude: require a core-issued admitted operation token carrying verified current scope, controlled snapshot and owned or borrowed budget roles. Same opaque type via a public convenience import does not erase context authority or lifetime. At expiry close only owned grants; references through another alias cannot keep disposed permission active. Verify wrong-instance read cannot see an otherwise publicly named row.

## Implementation acceptance R094-ROOT-02

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-02. Set an authorized caller's effective grant to 64 bytes and request an extent of 65 from a typed valid operation; observe necessary authority checks and budget refusal before protected payload examination. Negative scope twin uses the same charged extent from a foreign tenant and returns the nondisclosing handle/scope failure instead. Both runs retain previous reservation balance and produce zero data inspection callbacks. Check emitted public class rather than private provider internals.

## End-to-end schedule R099-T02-2

[Implementation schedule T02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t02) · [Step 1](../../../crates/samueldb-core/src/identity.contract.md#end-to-end-schedule-r099-t02-1) · [Step 3](../../../crates/samueldb-core/src/database_descriptor.contract.md#end-to-end-schedule-r099-t02-3). Documentary acceptance only; not executed.

T02 · Step 2 of 3. Bind A reference to explicitly authorized diagnostic operation and acquire scoped coherent evidence basis before requesting private projection. Pause after request context bind, then revoke required visibility. Old proof must not activate a later context or advance a snapshot coordinate; release only request-owned budget on refused continuation.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R099-T02 pause after authorization bind, advance the policy epoch and resume. Keep separately observed context-construction, disclosure and reservation-release evidence. Difference test with unrevoked A must show exactly one eligible result while revoked A emits no hidden facts; an absence caused before reaching the revocation hook is Incomplete.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Before constructing a core context, require stable database, snapshot/scope and policy epoch evidence from the owning providers. Pass the resulting scoped context to the operation adapter, not independent disclosure authority; recheck current policy at authoritative release. If the epoch advances after authorization, stop publication and settle only this context's reservations without inferred results.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A context matching database, snapshot, scope and current policy epoch may proceed to independent disclosure. If policy rotates after binding or source identity mismatches, no result or hidden fact reaches the caller even if work has completed. Settle only attempt-owned reservations and discard buffered output; restart only with fresh authoritative binding and permitted snapshot, never reusing a revoked grant.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Freeze immutable database/profile and request-compatible scope before creating an engine-facing context; independently recheck live authorization where disclosure is actually released. A sufficient historical view is not current permission. No context containing old store-generation proof may open or borrow a later instance solely because its name matches.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V requires coherent admitted instance context for typed reads and writes, with deterministic mismatched-instance refusal. Context construction does not activate network or protected authorization profiles. A case cannot pass if a bound scope gets silently changed across publication; retain the old cut or refuse rather than opening a default context.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Build context only from foundational scope/lifecycle evidence and the approved resource/registry/error seams. Do not make core a consumer of security or model implementations to infer protected authority; carry qualified context through the existing owner interfaces. Missing current evidence keeps scope closed, and no context constructor broadens the consumer's target authority.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-CONTEXT-HANDOVER: Hold database identity and requested operation constant while supplying an otherwise identical grant minted for a different local principal scope. Compare admission hooks and public results: only the authentic context can create a usable write handle, and the rejected path does not reserve writer ownership. Save both the scope comparison and the hook count.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L53: literal candidate | Review context |
| Determinism | L95: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L91: Release qualification relevance R122 | Review section |
| Observability | L67: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-24EF303C4D3966223527-813FFB0E44 | 12 | requirement_group |
| REQ-24EF303C4D3966223527-6D2BA34116 | 17 | requirement_group |
| TEST-24EF303C4D3966223527-A2E94225D0 | 22 | evidence_group |
| TEST-24EF303C4D3966223527-C5E10E3BB0 | 67 | evidence_group |
| TEST-24EF303C4D3966223527-D1764D4AC7 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consumes admitted live DatabaseHandle, tenant/principal grant, requested operation/isolation, current lifecycle generation, budget/deadline and owner-issued immutable snapshot pin (incarnation, frontier and catalog epoch). Returns checked scoped context or typed pre-effect refusal without exposing foreign payload or granting rights.

Controlling and related design paths: [core.md](../../../docs/implementation/crates/core.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [349-r051-first-implementation-handoff.md](../../../docs/implementation/349-r051-first-implementation-handoff.md) · [database_id.contract.md](database_id.contract.md) · [lifecycle.contract.md](lifecycle.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [visibility.contract.md](../../samueldb-mvcc/src/visibility.contract.md).

### Normative behaviour and paired verification

**REQ-24EF303C4D3966223527-R149-01.** MUST compare database/incarnation, tenant/principal operation scope, lifecycle generation and required grant before any protected object lookup or inspection. Bind logical read basis from a single owner-published coherent cut and keep it pinned; do not refresh its catalog or frontier when a current authorization gate changes.

**TEST-24EF303C4D3966223527-R149-01 (NotRun; verifies REQ-24EF303C4D3966223527-R149-01).** Open independent instances with equal local position and catalog epoch; present context from A with malformed payload on B, then present authorized context on A. Foreign scope refusal precedes payload parse/provider lookup, zero writer/pin admissions for B, while legitimate A reads the original pinned cut.

**REQ-24EF303C4D3966223527-R149-02.** MUST release all acquired owner pins and previous reservations on partial context-construction failure. A later authorization loss ends/refuses protected work and cannot substitute another snapshot, leak next-batch values or broaden operation restrictions.

**TEST-24EF303C4D3966223527-R149-02 (NotRun; verifies REQ-24EF303C4D3966223527-R149-02).** Instrument acquisition with an initial successful reserve followed by pin acquisition failure; no usable context and grant counter returns to prior value. Separately acquire valid context at cut (1,1), publish data cut (2,1), tighten its current authorization before continuation: next access refuses without shifting to cut (2,1), old pin is released by its actual owner when ended.

### Applicability and open decisions

No direct policy decision, storage/MVCC implementation, scheduler or tenant credential lookup. G1-V grants are synthetic and local; network/production security scope is separately gated.

**Open before D4:** Precise opaque context type, proof representation and cancellation hooks need owner interface review, Safe Rust dependency closure and actual admission/pin accounting tests.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

Within named G1-V Core context, maintain private live binding of owner registry-root/instance identity, current local scope revision, phase, pinned transaction basis (when relevant), and admitted resource evidence. The accepted pre-open host scope/context is an inert input until the checked owner open; it is not a Security PrincipalContext constructor or proof. Core-owned OperationPermit contains that checked phase-bound reference and exposes only scoped read-only accessors needed for its trusted statically bound adapter, never a raw grant constructor or public mutable authority. The transaction adapter uses its existing Security direct dependency to validate the exact local policy/action against current synthetic principal/scope and typed object/namespace context, and returns only authorized semantic result; Core imports no Security type or evaluator. For a cleanup permit, verify exact originally owned child/instance obligation and its admitted generation rather than requiring equality to newly fenced generation or current read/write authorization. No new lookup/payload admission follows cleanup authority. Failed pin construction disposes only acquired pins/reservations; no current-snapshot substitution.

Controlling design references: [database.contract.md](database.contract.md) · [principal.contract.md](../../samueldb-security/src/principal.contract.md) · [authorization.contract.md](../../samueldb-security/src/authorization.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-24EF303C4D3966223527-R158-01.** G1-V Core context MUST carry private checked scope/phase to the adapter without creating a direct Core-to-Security dependency or laundering inert metadata into a permit.

**TEST-24EF303C4D3966223527-R158-01 (NotRun; verifies REQ-24EF303C4D3966223527-R158-01).** NotRun: Construct exact valid local pre-open scope then inspect its metadata, attempt ordinary context construction from that projection and fail. During successful open invoke adapter with owner-issued permit and prove authorization checks inside the existing adapter path; present same metadata from foreign instance and observe zero provider/payload calls, no new grant. Inspect compile graph for absence of Core→Security edge.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

For explicit mode3, extend the existing typed Core permit pattern through the injected DurableEnginePort: current checked StoreID/incarnation, selected profile, registry binding and generation, current scoped admission, phase and operation identity, and bounded owned grant. Transaction owner obtains exact synthetic principal/permission and fenced provider evidence through its existing admitted ports; Core does not import Security or WAL. Historical Resolve is a new current-authorized operation on original durable scope/key, not use of an old permit/token. Freeze the scope at admission, revalidate current eligibility immediately before owner dispatch; after accepted reservation, loss of scope prevents new effects, not durable burn or uncertainty retention. Cleanup uses the exact originally owed owner token, is not a current mutation permit, and cannot release another scope. Live capabilities and permits are not serializable.

Controlling design references: [database.contract.md](database.contract.md) · [lifecycle.contract.md](lifecycle.contract.md) · [authorization.contract.md](../../samueldb-security/src/authorization.contract.md) · [provider.contract.md](../../samueldb-registry/src/provider.contract.md).

**REQ-24EF303C4D3966223527-R161-01.** MUST bind every durable operation permit to current instance/phase and keep historical Resolve authorization and original cleanup distinct.

**TEST-24EF303C4D3966223527-R161-01 (NotRun; verifies REQ-24EF303C4D3966223527-R161-01).** Proposed NotRun: resume in a new incarnation with an old write permit and a separately current-authorized original-key Resolve; refuse old permit, admit only the scoped lookup through owner, and retain any original unresolved cleanup.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V Q0 only. No new graph edge, parser/runtime activation, replay, protocol serialization or storage format change. A valid bound adapter is pre-registered under existing authority, not inferred from available behavior.

Controlling design references: [database.contract.md](database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-24EF303C4D3966223527-R167-01.** Context MUST freeze root/frontier/catalog and the admitted scope for the attempt, but compare the current owner-serialized lifecycle/scope fence at final transfer. Any authorization that can change outside this gate without a common serialization point MUST be refused before taking an attempt borrow.

**TEST-24EF303C4D3966223527-R167-01 (NotRun; verifies REQ-24EF303C4D3966223527-R167-01).** NotRun: Keep the root pinned and flip an independently changing grant between snapshot preparation and admission; refuse unsupported coherence before any attempt. With a locally ordered invalidation, denial does not refresh the cut.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.

## Revision 214 — Cancellation-only invocation permit

**REQ-24EF303C4D3966223527-R214-01.** CancelPermit MUST have private construction from the exact original Core-issued WriterCancel and retain original InstanceIdentity, LocalContext, private ChildId sequence/generation and gate. Its current validation checks exact original Active child and live generation; no grant creation, read/write, commit or cleanup projection, raw token reconstruction, serialization or independent provider qualification. The provider still checks its original writer and actual publication gate.

**TEST-24EF303C4D3966223527-R214-01.** Try a second ticket, former child after exact drain/reuse, or caller manufactured permit; refuse before reaching owner. Independently admitted original child remains eligible for the provider to decide publication order until its counted lifecycle ends. Refer to the matching verified-file register for actual executed subsets; broader production and durable claims remain NotRun.


## Revision 215 — Original parent Q0 registration

**REQ-24EF303C4D3966223527-R215-01.** A private read-phase registration MUST match the original live Core gate/parent, exact InstanceIdentity, LocalContext and immutable SnapshotStamp. The child book retains one charged attempt slot with checked non-reused serial. An unstarted cancellation is cleanup only; an abandoned registration fences rather than silently refunding a live obligation. Existing writer cancellation permits retain their original semantics.

**TEST-24EF303C4D3966223527-R215-01 (NotRun for full acceptance; scoped evidence below).** Local Core tests context::q0_tests::{exact_gate_parent_cut_and_single_attempt_registration,close_first_refuses_attempt_and_old_generation_cleanup_remains_eligible,abandoned_registration_fences_and_retains_real_charge} passed. Actual ReadTxn extension dispatch and authenticated scan proof remain NotRun.

This candidate retains all previous contract text and leaves broader maturity, runtime and provider approval unchanged. No public Q0 path, format, durable profile, dependency or remote change is asserted.


## Revision 216 — Exact one-shot Q0 invocation identity

**REQ-24EF303C4D3966223527-R216-01.** The Q0 owner permit MUST borrow the exact originating OperationPermit and match its address, live gate, child, registered attempt, instance and local scope; other equal metadata or ordinary permits cannot substitute. An opaque attempt identity is an inert comparison witness only. The original attempt lineage must match the independently held resource grant. Static owner stage transitions cannot create a new parent or exported pin. The permit is privately constructed and no public ReadTxn caller can obtain it.

**TEST-24EF303C4D3966223527-R216-01 (NotRun for full acceptance; scoped executed evidence below).** Core exact_originating_operation_and_resource_lineage_not_equal_metadata passed against a second equal-metadata permit on the same live Core child and same-ledger sibling grant. Existing foreign gate/root/stamp/registration and old-generation cleanup tests passed. Host selected Q0 tests verify the actual static invocation separately.

The selected local candidate is default-off; prior G1-V and all existing contract text remain intact. No durable, parser, network, production clock or hosted CI acceptance is asserted.


## Revision 217 — Independent exact attempt cancellation checkpoints

**REQ-24EF303C4D3966223527-R217-01.** The already-authenticated Q0 operation/attempt owner MUST revalidate the exact original borrowed invocation, live generation, local context and registered attempt before cooperative work. The exact bound Resource synthetic cell is sampled under the Core gate; unavailable/regressed clock precedes cancellation, then lifetime/deadline. Cancellation is a flag on that attempt only, not on the borrowed ReadTxn, unrelated provider pin or replacement. The scan-start transition checks current authority before setting Scanning; subsequent actual member/row checkpoints enforce cancellation while allowing known original drain after cancellation/fence. The optional claimed synthetic scan observer operates only outside gates, exposing no row or source value.

**TEST-24EF303C4D3966223527-R217-01 (NotRun for full acceptance; scoped executed evidence below).** Core exact originating permit and sibling lineage tests passed with actual clock checks; actual host tests actual_q0_cancel_before_execution_releases_exact_private_registration, actual_q0_foreign_same_label_cancel_does_not_retarget_bound_owner and actual_q0_stale_cancel_cannot_retarget_successor_same_read passed. Actual host actual_q0_cancel_during_native_member_scan_drains_and_preserves_parent passed after the first genuine private page custody was released with original source borrow still counted; original read subsequently returned [42,43]. No claim of preempting an individual native member copy.

This amendment changes only the approved native local candidate. No public durable receipt, source format, production qualification, dependency or remote operation is introduced.


## Revision 221 — Exact original joined-operation class in private registration

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-24EF303C4D3966223527-R221-JOIN-01.** register_unstarted_q0_class MUST record the exact class from the already checked static adapter alongside original current read phase, database/parent identity, pinned cut and scope; permit operation matching and original class identity remain distinct from Security authorization. Join role-specific Security proof can check is_q0_join_reference without caller-supplied class or new owner authority.

**TEST-24EF303C4D3966223527-R221-JOIN-01 (Pass for named local owner controls only; verifies REQ-24EF303C4D3966223527-R221-JOIN-01).** Actual exact_q0_reviewed_class_matches_concrete_owner_binding_before_registration passed original matching and all wrong concrete classes at zero and sufficient retained budget; opaque original gate/child identity registration tests still pass.


## Revision 221 — Point-only operation identity and no scan proof substitution

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-24EF303C4D3966223527-R221-K1-01.** Existing private read registration MUST record Point class only from actual already checked K1 adapter, and exact Q0AttemptPermit::is_k1_point_reference reads that original private class (false without feature). No new public Get, writer, datum capability, raw key, permission or provider scan. Original immutable cut/scope, identity/operation matching and trusted clock checks apply before point mark, independent typed authority checks remain in Transaction/Security.

**TEST-24EF303C4D3966223527-R221-K1-01 (Pass for named local owner controls only; verifies REQ-24EF303C4D3966223527-R221-K1-01).** Actual point_witnesses_cannot_rebind_to_successor_attempt_in_same_parent passed stale point resolution/drain class/attempt rejection even same read/root/label/cut, and original scan registration refuses point start; existing context identity/lineage controls pass.

Prior document SHA-256 before this amendment: `c3a3866693f0c26b5eb3fc4ab1e0fc9d3fe782d09a1999d4d037b19cad711def`.


## Rev223 — selected D1C-ID1 Core owner seam

**REQ-24EF303C4D3966223527-R223-01.** Core-owned nonconstructible DurableAttempt carries exact original live DurableIdentity, current tenant/client/scope revision, original durable StoreID/window/kind/key/digest, phase, nonreused child and exact charged attempt lineage. Historical Resolve uses original tenant/client and StoreID while current authorization is separately checked; changed historical scope revision is allowed only under current owner policy. Cleanup permit cannot mint operation authority. Current Core check evaluates admission child and exact registry lease; qualified provider owner independently rechecks actual physical fence and permission.

**TEST-24EF303C4D3966223527-R223-01 (verifies REQ-24EF303C4D3966223527-R223-01).** Foreign StoreID refused before historical lookup, exact lineage check in owner fixture, unresolved fence prevents new operation, compile-fail private child field. Exact local execution evidence separate; full provider, release and production qualification remain NotRun.


## Revision 224 — Scoped D1C consuming session owner candidate

**REQ-24EF303C4D3966223527-R224-01.** D1C-only additional BeginRead/BeginWrite/Stage/Commit phases remain distinct from existing one-call Read/Write/Reserve/Resolve. Private original operation, counted child and fresh nonwrapping dispatch sequence identify each owner permit; scope/lineage checks stay typed. A plain phase value cannot mint a permit.

**TEST-24EF303C4D3966223527-R224-01 (verifies REQ-24EF303C4D3966223527-R224-01).** Compiler-negative permit construction; actual synthetic session owner rejects mismatched child and dispatch; original store/scope and foreign grant refusals before dispatch. Actual provider/host and wider D1C integrated qualification remain NotRun.
