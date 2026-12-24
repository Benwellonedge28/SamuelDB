---
document_id: "SDB-DOC-E3EEFE95A2B20E35B14C"
title: "Rust contract: crates/samueldb-core/src/database.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 23
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-core/src/database.rs"
contract_level: 4
design_path: "crates/samueldb-core/src/database.contract.md"
implementation_path: "crates/samueldb-core/src/database.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E3EEFE95A2B20E35B14C-C6867AC191","REQ-E3EEFE95A2B20E35B14C-7DB322AFFE","REQ-E3EEFE95A2B20E35B14C-R149-01","REQ-E3EEFE95A2B20E35B14C-R149-02","REQ-E3EEFE95A2B20E35B14C-R156-01","REQ-E3EEFE95A2B20E35B14C-R156-02","REQ-E3EEFE95A2B20E35B14C-R157-01","REQ-E3EEFE95A2B20E35B14C-R158-01","REQ-E3EEFE95A2B20E35B14C-R159-01","REQ-E3EEFE95A2B20E35B14C-R160-01","REQ-E3EEFE95A2B20E35B14C-R164-01","REQ-E3EEFE95A2B20E35B14C-R165-01","REQ-E3EEFE95A2B20E35B14C-R166-01","REQ-E3EEFE95A2B20E35B14C-R166-02","REQ-E3EEFE95A2B20E35B14C-R167-01","REQ-E3EEFE95A2B20E35B14C-R170-01","REQ-E3EEFE95A2B20E35B14C-R187-01","REQ-E3EEFE95A2B20E35B14C-R194-01","REQ-E3EEFE95A2B20E35B14C-R210-01","REQ-E3EEFE95A2B20E35B14C-R214-01","REQ-E3EEFE95A2B20E35B14C-R216-01","REQ-E3EEFE95A2B20E35B14C-R217-01","REQ-E3EEFE95A2B20E35B14C-R219-01","REQ-E3EEFE95A2B20E35B14C-R220-GROUP-01","REQ-E3EEFE95A2B20E35B14C-R220-ORDER-01","REQ-E3EEFE95A2B20E35B14C-R221-JOIN-01","REQ-E3EEFE95A2B20E35B14C-R221-K1-01","REQ-E3EEFE95A2B20E35B14C-R223-01","REQ-E3EEFE95A2B20E35B14C-R224-01","REQ-E3EEFE95A2B20E35B14C-R242-01","REQ-E3EEFE95A2B20E35B14C-R242-02","REQ-E3EEFE95A2B20E35B14C-R243-01","REQ-E3EEFE95A2B20E35B14C-R244-01","REQ-E3EEFE95A2B20E35B14C-R245-01","REQ-E3EEFE95A2B20E35B14C-R246-01","REQ-E3EEFE95A2B20E35B14C-R247-01","REQ-E3EEFE95A2B20E35B14C-R248-01"]
test_ids: ["TEST-E3EEFE95A2B20E35B14C-1190F25CA0","TEST-E3EEFE95A2B20E35B14C-92A28466EA","TEST-E3EEFE95A2B20E35B14C-R149-01","TEST-E3EEFE95A2B20E35B14C-R149-02","TEST-E3EEFE95A2B20E35B14C-R156-01","TEST-E3EEFE95A2B20E35B14C-R156-02","TEST-E3EEFE95A2B20E35B14C-R157-01","TEST-E3EEFE95A2B20E35B14C-R158-01","TEST-E3EEFE95A2B20E35B14C-R159-01","TEST-E3EEFE95A2B20E35B14C-R160-01","TEST-E3EEFE95A2B20E35B14C-R164-01","TEST-E3EEFE95A2B20E35B14C-R165-01","TEST-E3EEFE95A2B20E35B14C-R166-01","TEST-E3EEFE95A2B20E35B14C-R166-02","TEST-E3EEFE95A2B20E35B14C-R167-01","TEST-E3EEFE95A2B20E35B14C-R170-01","TEST-E3EEFE95A2B20E35B14C-R187-01","TEST-E3EEFE95A2B20E35B14C-R194-01","TEST-E3EEFE95A2B20E35B14C-R210-01","TEST-E3EEFE95A2B20E35B14C-R214-01","TEST-E3EEFE95A2B20E35B14C-R216-01","TEST-E3EEFE95A2B20E35B14C-R217-01","TEST-E3EEFE95A2B20E35B14C-R219-01","TEST-E3EEFE95A2B20E35B14C-R220-GROUP-01","TEST-E3EEFE95A2B20E35B14C-R220-ORDER-01","TEST-E3EEFE95A2B20E35B14C-R221-JOIN-01","TEST-E3EEFE95A2B20E35B14C-R221-K1-01","TEST-E3EEFE95A2B20E35B14C-R223-01","TEST-E3EEFE95A2B20E35B14C-R224-01","TEST-E3EEFE95A2B20E35B14C-R242-01","TEST-E3EEFE95A2B20E35B14C-R242-02","TEST-E3EEFE95A2B20E35B14C-R243-01","TEST-E3EEFE95A2B20E35B14C-R244-01","TEST-E3EEFE95A2B20E35B14C-R245-01","TEST-E3EEFE95A2B20E35B14C-R246-01","TEST-E3EEFE95A2B20E35B14C-R247-01","TEST-E3EEFE95A2B20E35B14C-R248-01"]
referenced_requirement_ids: ["F01","F04","F20","P099"]
prior_document_sha256: "dd87638111aa97a7e534491fbd212598e7b3cdd2d961b36e08739ea2a8de8081"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a0dc25ee0b12bfadac4a192fb271195b4fddc8fa87e5748b107db5a75bd94be0"
paired_requirement_tests: [{"requirement":"REQ-E3EEFE95A2B20E35B14C-R149-01","test":"TEST-E3EEFE95A2B20E35B14C-R149-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R149-02","test":"TEST-E3EEFE95A2B20E35B14C-R149-02","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R156-01","test":"TEST-E3EEFE95A2B20E35B14C-R156-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R156-02","test":"TEST-E3EEFE95A2B20E35B14C-R156-02","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R157-01","test":"TEST-E3EEFE95A2B20E35B14C-R157-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R158-01","test":"TEST-E3EEFE95A2B20E35B14C-R158-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R159-01","test":"TEST-E3EEFE95A2B20E35B14C-R159-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R160-01","test":"TEST-E3EEFE95A2B20E35B14C-R160-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R164-01","test":"TEST-E3EEFE95A2B20E35B14C-R164-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R165-01","test":"TEST-E3EEFE95A2B20E35B14C-R165-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R166-01","test":"TEST-E3EEFE95A2B20E35B14C-R166-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R166-02","test":"TEST-E3EEFE95A2B20E35B14C-R166-02","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R167-01","test":"TEST-E3EEFE95A2B20E35B14C-R167-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R170-01","test":"TEST-E3EEFE95A2B20E35B14C-R170-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R187-01","test":"TEST-E3EEFE95A2B20E35B14C-R187-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R194-01","test":"TEST-E3EEFE95A2B20E35B14C-R194-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R210-01","test":"TEST-E3EEFE95A2B20E35B14C-R210-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R214-01","test":"TEST-E3EEFE95A2B20E35B14C-R214-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R216-01","test":"TEST-E3EEFE95A2B20E35B14C-R216-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R217-01","test":"TEST-E3EEFE95A2B20E35B14C-R217-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R219-01","test":"TEST-E3EEFE95A2B20E35B14C-R219-01","status":"Pass"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R220-GROUP-01","test":"TEST-E3EEFE95A2B20E35B14C-R220-GROUP-01","status":"Pass"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R220-ORDER-01","test":"TEST-E3EEFE95A2B20E35B14C-R220-ORDER-01","status":"Pass"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R221-JOIN-01","test":"TEST-E3EEFE95A2B20E35B14C-R221-JOIN-01","status":"Pass"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R221-K1-01","test":"TEST-E3EEFE95A2B20E35B14C-R221-K1-01","status":"Pass"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R223-01","test":"TEST-E3EEFE95A2B20E35B14C-R223-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R224-01","test":"TEST-E3EEFE95A2B20E35B14C-R224-01","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R242-01","test":"TEST-E3EEFE95A2B20E35B14C-R242-01","status":"Pass"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R242-02","test":"TEST-E3EEFE95A2B20E35B14C-R242-02","status":"NotRun"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R243-01","test":"TEST-E3EEFE95A2B20E35B14C-R243-01","status":"Pass"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R244-01","test":"TEST-E3EEFE95A2B20E35B14C-R244-01","status":"Pass"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R245-01","test":"TEST-E3EEFE95A2B20E35B14C-R245-01","status":"Pass"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R246-01","test":"TEST-E3EEFE95A2B20E35B14C-R246-01","status":"Pass"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R247-01","test":"TEST-E3EEFE95A2B20E35B14C-R247-01","status":"Pass"},{"requirement":"REQ-E3EEFE95A2B20E35B14C-R248-01","test":"TEST-E3EEFE95A2B20E35B14C-R248-01","status":"Pass"}]
r194_review: {"disposition":"SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged","remaining_gate":"Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun."}
---

# Rust contract: crates/samueldb-core/src/database.rs

**G1-V seam:** A G1-V open is explicit and grants only scoped in-process handles. It cannot be chosen by fallback and must refuse durable capability requests before admission. [Profile contract](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**D1C seam:** Before exposing D1C readiness, bind Store.meta mode 2 and its fixture tenant, then require verified catalog, row state and outcome coverage. Refuse unsupported negotiation even if the directory is structurally readable. [D1C specification](../../../docs/implementation/70-d1c-typed-embedded-profile.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-core/src/database.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F04](../../../docs/implementation/features/F04.md), [F20](../../../docs/implementation/features/F20.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
A validated open context, approved EnginePort and store expectation yield a scoped handle and actual readiness frontier.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify required capabilities and store identity before opening the port. Durable profiles require independently verified recovery; G1-V instead starts a fresh explicitly declared volatile instance and admits only when its initialization qualifies.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
An unsupported durable requirement or mismatched store cannot produce a usable handle or create a replacement store.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Require native-durable against the volatile provider and verify neither Ready nor a call into mutation is observed.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V interface and ownership (R060)

Design signatures: `OpenVolatile(ValidatedOpenContext, VolatileEnginePort) → DatabaseHandle + EffectiveProfile + SnapshotStamp`; `BeginRead(&DatabaseHandle, ReadMode, RequestGrant) → ReadTxn`; `BeginWrite(&DatabaseHandle, SerializableWrite, RequestGrant) → WriteTxn`. `SnapshotStamp` carries database incarnation, frontier, catalog epoch and effective scope revision, obtained in one capture. Synthetic scope and explicit volatile capability must check before acquiring provider state. Never accept durable, SQL, listener, or retry-window requirements under this profile. No writable public handle is issued until validated entry is Ready; a fresh instance uses new incarnation with empty root/frontier and catalog epoch zero.

The database owner alone closes admission. `Close(DatabaseHandle, Deadline) → Closed | DrainIncomplete` invalidates future operations through all aliases at the Open→Closing gate; cancel/drain private work and release pins exactly once. A bounded deadline may leave a non-admitting internal cleanup handle, not usable user state. Repeated cleanup cannot reopen a generation. End/abort consume their transaction; ordinary borrowed access cannot retain mutable ownership. The test uses a spy port to verify a durable-only request did not touch any mutation or admit a grant.

## Explicit D1C open and no fallback (R061)

Design signature `OpenD1c(ValidatedD1cContext, QualifiedDurablePort, ExpectedStoreId) → D1cReady | OpenRefusal`. The request pins synthetic local mode 2, required mask 7, expected StoreID and typed tenant carrying the same 16 octets, provisioned fixture principal/policy 0 and retry window 1. An explicitly requested protected, distributed, server or other unsupported input refuses before opening EnginePort or acquiring writer fence. Physical bootstrap still verifies stored mode and compatibility; recognizable CV1 cannot replace bootstrap and mode 1 or a protected root never silently opens through mode 2. No volatile/plaintext/bare-mode fallback. A profile-specific compatible recovery proves coherent catalog, committed state and eligible terminal outcome inventory before core alone releases Ready. If recovery lacks required frontier or authority, keep unpublished state and return refusal. Separate explicit volatile call still starts independent empty store.

## Scoped database handles and truthful public outcomes (R080)

Separate successful port construction from externally usable readiness. Before publication resolve identity, effective profile and recovery proof to the same opened incarnation; release local reservations on failed admission without modifying the caller’s requested profile. A mode-2 fixture with readable metadata but missing outcome coverage does not return a ready read-write handle, and is not silently reopened as volatile.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M01-012](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-012), [M01-017](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-017), [M01-018](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-018), [M04-006](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m04-006), [M06-016](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-016), [M06-017](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-017).

Resolve deployment as a request for named guarantees and providers, not a request to change logical schema identities. Local embedded G1-V opens with no listener, consensus worker or durable profile granted. A client may request another deployment against equivalent typed descriptors, but incompatible durability or isolation must refuse explicitly rather than preserve API compatibility by changing semantics.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: explicit G1-V request, injected eligible volatile port, synthetic authorized context and grant. Output: a fresh process-local handle, effective capabilities and genesis pair (frontier 0, catalog epoch 0). Validate the complete request before calling the port; an unsupported durability requirement makes zero port opens. After accepted open, capture published state through the transaction owner; opening a second reference instance yields its own genesis and the first instance's handle cannot bind to it. D1C admission is a separate entry and requires independently verified durable readiness.

## Paired interface R089 · T01

[Integration rule T01](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t01) · [Counterpart](../../../crates/samueldb-composition/src/builder.contract.md).

T01 consumer of samueldb-composition/src/builder: independently revalidate provider identity, profile, generation and grant before taking bundle ownership. Nothing from composition alone can mint Ready. Install a live handle only after exact embedded/profile initialization; reject stale bundle at admission and release untransferred approvals. Check direct G1-V injection and assembly paths have equal logical result, not equal activation dependencies.

## Paired interface R093 · R01

[Integration rule R01](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r01) · [Counterpart](../../../crates/samueldb-core/src/lib.contract.md).

R01 owner paired with core/src/lib: accept the whitelisted request types but independently qualify atomic open inputs, supplied port and operation scope in the declaring instance. Publish active ready handle only after the selected profile's actual checks; returning mount metadata or planning report is not open. Fixture regular explicit G1-V opens at genesis without touching WAL/protected storage; required durable open under same injected roles refuses without borrowing its volatile grant.

## Implementation acceptance R094-ROOT-01

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-01. Closed/unavailable/ready are observations of one incarnation, not provider health. Use isolated explicit G1-V instances A and B whose first writer both receive local ordinal 1. Stage x=7 in A; attempt B read using A handle and verify zero B pins fetched. Positive: fresh B reader at genesis sees authorized Missing, while new A reader sees exactly x=7 only after A publishes. Report incarnation-scoped dispositions and zero durable or network provider calls.

## End-to-end schedule R098-T01-3

[Implementation schedule T01](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t01) · [Step 1](../../../crates/samueldb-core/src/database_builder.contract.md#end-to-end-schedule-r098-t01-1) · [Step 2](../../../crates/samueldb-composition/src/ports/provider_set.contract.md#end-to-end-schedule-r098-t01-2). Documentary acceptance only; not executed.

T01 · Step 3 of 3, activate. Recheck actual approved profile, configuration and injection before passing ownership into ordinary readiness; old G cannot open or return a live handle. From fresh eligible G+1 run verify (frontier 0,catalog epoch 0), exactly one effective volatile open and no persistent/network provider calls. The required-provider check remains explicit even on direct injection without composition.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

Emit observed OpenVolatile effective profile and incarnation while exposing only its scoped opaque handle. Race old handle from drained I against fresh same-labelled J and require refusal before obtaining a J pin or writer. Verify independent control J remains at frontier/catalog epoch zero. Record generated handle binding, close/drain checkpoint and network/file/WAL/receipt sentinel counts; no process restart path can claim recovered state.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Consume the builder-owned validated context and the injected engine port. Check named profile, identity and existing-store expectation before acquiring admission; run provider-specific initialization or verified recovery before producing a scoped handle. G1-V gets fresh volatile state only; no missing durable evidence can be filled by constructing a new store or a volatile fallback.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

If G1-V initialization succeeds under the exact current profile/store tuple, the façade returns only its scoped in-process handle. If the request requires durability or supplies a mismatched expected store, refuse before handing out a handle or opening a substitute. If a qualified durable provider cannot establish original recovery authority, preserve that uncertainty and fence open; retry only on new verified provider/recovery evidence, never as implicit volatile mode.

## Master clause reconciliation R118 M14-049

[Pinned master clause M14-049](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L761-L761) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-049). Reviewed-partial; design only, runtime NotRun.

An admitted G1-V snapshot reader gets the coherent published root together with exact retention ownership; an explicit later request may select a new allowed cut, but an old handle cannot silently observe the newest root. Refuse scope/profile mismatch before issuing a handle. The guaranteed local pinned view confers no historical retention beyond its valid pin or durable continuation.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

For G1-V verify fresh volatile establishment, exact instance identity and one matched engine port independently of optional adapters. A returned usable handle before validation or any durable provider/listener invocation is a red stop. D1C durable open is separate, with qualified recovery readiness evidence instead of reuse of this volatile witness.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Keep core's allowed resource, registry and error seams; obtain actual store behavior only from the injected EnginePort. Adding direct core imports of transaction, storage implementations or WAL would invert ownership and must fail the dependency review. Return no scoped handle when the injected proof is missing or stale instead of synthesizing ready state in core.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-DB-HANDOVER: Run LV2 and LV3 on the same instance. Record a public read table for genesis R0, the writer before commit, the already-open second reader, and a fresh post-commit reader; compare to a manually prepared table keyed by handle, catalog epoch, and frontier. A mixed root/epoch or any durable receipt variant fails the packet.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L111: Dependency and authority boundary R126 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L87: Build prerequisites and handoff R108 | Review section |
| Data model | L5: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L51: Implementation handoff R085 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L93: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L105: Release qualification relevance R122 | Review section |
| Observability | L81: G1-V first-build evidence R102 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L45: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E3EEFE95A2B20E35B14C-C6867AC191 | 16 | requirement_group |
| REQ-E3EEFE95A2B20E35B14C-7DB322AFFE | 21 | requirement_group |
| TEST-E3EEFE95A2B20E35B14C-1190F25CA0 | 26 | evidence_group |
| TEST-E3EEFE95A2B20E35B14C-92A28466EA | 117 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Explicit OpenVolatile request + verified typed local host scope + validated OpenContext + eligible injected EnginePort yield scoped DatabaseHandle, effective capabilities and coherent genesis (frontier=0,catalog=0) only after independently established provider readiness. Durable open, recovery and receipt handling are separately gated; this facade constrains admission and lifecycle, delegates engine/transaction outcomes.

Controlling and related design paths: [core.md](../../../docs/implementation/crates/core.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [349-r051-first-implementation-handoff.md](../../../docs/implementation/349-r051-first-implementation-handoff.md) · [capability.contract.md](capability.contract.md) · [database_builder.contract.md](database_builder.contract.md) · [lifecycle.contract.md](lifecycle.contract.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [commit.contract.md](../../samueldb-transaction/src/commit.contract.md).

### Normative behaviour and paired verification

**REQ-E3EEFE95A2B20E35B14C-R149-01.** MUST reject unsupported required guarantees, wrong expected identity or stale injected evidence before port open/root construction. G1-V creates a fresh process-local incarnation with coherent empty frontier and catalog epoch, never disk/WAL/retry receipt and never silent durable fallback. Do not equate port construction with Ready.

**TEST-E3EEFE95A2B20E35B14C-R149-01 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R149-01).** Run LV1 with mandatory native durability using the reference provider, then an explicit volatile request; first refusal creates zero port-open/root allocation/usable handles, second yields exactly one admitted genesis (0,0). Try reusing first handle on separately opened identical-config instance; no object lookup or mutation occurs.

**REQ-E3EEFE95A2B20E35B14C-R149-02.** MUST route BeginRead/BeginWrite and owner results through the qualified EnginePort, preserving one captured root/epoch/frontier and typed scope. Private staging is not committed success; known volatile success after root swap remains known even if cancellation is subsequently observed, and failed publication returns only justified refusal. No core-generated receipt or commit decision.

**TEST-E3EEFE95A2B20E35B14C-R149-02 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R149-02).** Drive LV2/LV3: old reader R0 at (0,0) cannot bind items; actual schema commit publishes (1,1), data write key 9007199254740993 at (2,1) remains private until root switch; reader at (1,1) does not see it, fresh reader sees exact value. Capture independent committed-root transitions and returned states, verify no mixed cut and no durable receipt.

### Applicability and open decisions

Core composes injected EnginePort only, no direct transaction/storage/catalog/WAL dependency or concrete provider fallback. G1-V is one synthetic tenant/main, not production, network or durable mode.

**Open before D4:** Rust port/handle API remains abstract and needs implementation/qualification, actual failure-injection and resource cleanup proofs; D1C readiness remains separately pending.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

**G1-V dependency-safe embedded port (design signatures, not source).** Core owns lifecycle vocabulary, opaque database/transaction handles, instance scope checks and invocation permits; transaction owns the model-facing operation coordination, owner-authorized model/catalog/schema execution and logical commit decision. The statically dispatched generic core trait is implemented in the existing transaction owner as a reusable adapter over injected storage-api. Host/example wiring only. No new direct edge, duplicated scalar, key, schema, error or receipt type.

Conceptual Rust shape (interface responsibilities, not existing ABI):

    trait EnginePort {
        type ReadRequest; type ReadResult;   // existing model-owned typed Get/Scan carriers
        type WriteRequest; type WriteResult; // model-owned typed Create/Put/Delete/Scan carriers
        type InstanceToken; type ReadToken; type WriteToken; // adapter-owned opaque, non-cloneable
        type VolatileCommit; // transaction-owned exact CommittedVolatile only
        fn initialize(&self, permit: &OpenPermit<'_>, ctx: &ValidatedOpenContext)
          -> Result<(Self::InstanceToken, SnapshotStamp), G1vError>;
        fn begin_read(&self, permit: &OperationPermit<'_>, i: &Self::InstanceToken,
          mode: ReadMode, grant: RequestGrant) -> Result<Self::ReadToken, G1vError>;
        fn begin_write(&self, permit: &OperationPermit<'_>, i: &Self::InstanceToken,
          grant: RequestGrant) -> Result<Self::WriteToken, G1vError>; // serializable only
        fn read(&self, permit: &OperationPermit<'_>, t: &Self::ReadToken,
          req: Self::ReadRequest, grant: RequestGrant) -> Result<Self::ReadResult, G1vError>;
        fn write(&self, permit: &OperationPermit<'_>, t: &mut Self::WriteToken,
          req: Self::WriteRequest, grant: RequestGrant) -> Result<Self::WriteResult, G1vError>;
        fn commit(&self, permit: &OperationPermit<'_>, t: &mut Self::WriteToken,
          grant: RequestGrant) -> Result<Self::VolatileCommit, G1vError>;
        fn end_read(&self, permit: &CleanupPermit<'_>, t: Self::ReadToken) -> Result<(), G1vError>;
        fn abort_write(&self, permit: &CleanupPermit<'_>, t: Self::WriteToken) -> Result<(), G1vError>;
        fn close_admission(&self, permit: &CleanupPermit<'_>, i: &Self::InstanceToken)
          -> Result<DrainObservation, G1vError>;
    }
    OpenVolatile<'h,P:EnginePort>(ValidatedOpenContext,
      QualifiedPort<'h,P>) -> Result<DatabaseHandle<'h,P>, G1vError>

G1vError denotes the existing error-owner native G1-V structured type selected in Rev156; no second error type; RequestGrant is existing resource admission ownership. Host-owned adapter lives at least 'h; registry-issued binding contains exact borrowed &P, not a raw handle address or independently replaceable candidate. DatabaseHandle owns binding and private instance token. ReadTxn<'db,P> and WriteTxn<'db,P> borrow database; associated token fields private, never raw public offsets, Copy or Clone. Core constructors for OpenPermit, OperationPermit and CleanupPermit are private; each short-lived borrowed permit binds exact instance/incarnation, operation phase, scope revision and grant; adapter invocation cannot lawfully use raw configuration or scalar ID. Compile-time lifetimes enforce owner lifetime, runtime checked IDs enforce incarnation/scope and current admission. Request/results carry original canonical model-owned typed values, not untyped public byte semantic API. Transaction adapter calls existing schema/catalog contracts for DDL and model contracts for Get/Put/Delete/Scan. DDL is only staged operation in its batch; Scan on a write token sees current overlay with exact cursor invalidation.

Fallible typed errors and owned admitted grants apply throughout. Results own bounded data; no reference to mutable backing escapes. Failed nonterminal stage preserves prior admitted staged effects; cancel/deadline invalidates unpublished write and drains it; successful final switch gives transaction-owner known VolatileCommit. Core transports owner outcome unchanged, cannot manufacture a commit receipt from provider evidence. Once committed/aborted token wrapper is terminal; disposal drains only, no second mutation. Explicit read end/abort report Result only after owner cleanup; failed or unprovable release fences Unavailable and retains unresolved accounting. Drop provides no-panic fallback local cleanup using same token and internal cleanup permit, no new allocation or assertion of success from failed cleanup. Uncertain/poisoned local state fences and retains unresolved ownership pending safe drain, never revives Ready. Close admission callable while children exist fences new requests immediately; final retirement follows exact child drain. No durable identity, exported retry resolution, network or optional profiles.

Reject wrong profile/capability before initialize. Verify exact qualified binding and coherent genesis stamp (frontier/catalog epoch zero), current lifecycle and scope before public Ready. Provider initialization is not public Ready. Retire rejected provisional instance under exact owner cleanup.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [lib.contract.md](lib.contract.md) · [database_builder.contract.md](database_builder.contract.md) · [provider.contract.md](../../samueldb-registry/src/provider.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [value.contract.md](../../samueldb-types/src/value.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-E3EEFE95A2B20E35B14C-R156-01.** Core port MUST retain owner-defined associated type identities and forbid direct Core dependencies on concrete type/model/storage/transaction packages.

**TEST-E3EEFE95A2B20E35B14C-R156-01 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R156-01).** NotRun: compile reusable transaction adapter implementing EnginePort through injected StoragePort and Core-only target with graph error/resource/registry; probe direct Core import of model or concrete memory provider and reject it. Compare exact wide Integer/Decimal Get/Put values with independent oracle.

**REQ-E3EEFE95A2B20E35B14C-R156-02.** Core invocation MUST require private scope-bound permits and opaque tokens, without public bypass of open qualification or duplication of mutable token.

**TEST-E3EEFE95A2B20E35B14C-R156-02 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R156-02).** NotRun: compile negative probes constructing OperationPermit, cloning write token or passing read-only token for mutation. Runtime control uses two fresh same-label instances, presents foreign context and verifies refusal before pin/mutation; correctly scoped write commits once.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### R157 EnginePort lifetime and lifecycle completion

Keep the statically generic, reviewed EnginePort described above. Replace only the conflicting conceptual method shapes with these owner-preserving signatures (names are planned design labels):
    type VolatileAbort; // transaction-owned AbortedVolatile, no durable fields
    fn initialize(&self, permit: &OpenPermit<'_>, ctx: &ValidatedOpenContext,
        grant: RequestGrant) -> Result<(Self::InstanceToken, SnapshotStamp), G1vError>;
    fn abort_write(&self, permit: &CleanupPermit<'_>, t: Self::WriteToken)
        -> Result<Self::VolatileAbort,G1vError>;
    fn close_admission(&self, permit: &CleanupPermit<'_>, i: &Self::InstanceToken,
        deadline: CloseDeadline) -> Result<DrainObservation,G1vError>;
    fn retire_instance(&self, permit: &CleanupPermit<'_>, i: &Self::InstanceToken,
        deadline: CloseDeadline) -> Result<DrainObservation,G1vError>;
RequestGrant is the already approved owned admission, moved into initialization, not borrowed from immutable candidate context. ReadEnd remains typed successful cleanup Result<(),G1vError> only after owner release. A known aborted writer returns AbortedVolatile, distinct from a failure to prove cleanup. DrainObservation is the core lifecycle domain Closed | DrainIncomplete (not a commit receipt); only instance owner can attest Closed after all dependents and unresolved owned obligations have drained. Close is logically consuming admission, not moving a Rust value out from under live borrowers: the safe public operation is Close(&DatabaseHandle, Deadline) and atomically fences all aliases, leaves only cleanup operations available on the wrapper, even when it returns DrainIncomplete. This realizes R060 Close(DatabaseHandle, Deadline) without a Rust move while ReadTxn/WriteTxn borrow it. A later exact cleanup-only Close/retire check may complete the same closed-to-admission instance; it cannot initialize another instance or revive Ready. EnginePort's retirement call verifies owner gate/stamp and exact cleanup; token remains private in logically fenced wrapper until final disposal. If poisoned/unresolved, retain original token/accounting and fail unavailable; no successful Closed or AbortedVolatile from a mere local drop. Drop after children release runs bounded no-panic cleanup, no new allocation; cannot report public success.

A public operation permit is phase-bound at the method family (Open, BeginRead, BeginWrite, Read, Write, Commit, Cleanup). In generic Core, exact Get/Scan vs Put/Delete/Create typed shape and operation authority are checked by the trusted adapter from the associated request under this permit; no permit for a read can authorize effect submission. The adapter and provider separately verify exact instance, operation scope, resource and phase before work; the provider's physical evidence never becomes a public semantic result independently. Registry binding is validated through its live leased adoption seam; candidate provider readiness cannot itself publish Core Ready.

Controlling design references: [database_builder.contract.md](database_builder.contract.md) · [lib.contract.md](lib.contract.md) · [provider.contract.md](../../samueldb-registry/src/provider.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [transaction.contract.md](../../samueldb-storage-api/src/transaction.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-E3EEFE95A2B20E35B14C-R157-01.** MUST preserve phase-authorized owned grants and distinct terminal abort/close results while allowing immediate close fence with outstanding child borrows.

**TEST-E3EEFE95A2B20E35B14C-R157-01 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R157-01).** NotRun: open with one owned reservation; retain read child and staged writer, invoke Close with deadline ending before drain. Expect DrainIncomplete, no new BeginRead/BeginWrite, no public Ready; drain child and observe exact Closed without duplicate disposal. Independently Abort an admitted uncommitted writer and get AbortedVolatile only after proven cleanup, not unit or durable receipt.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

In the R156/R157 EnginePort, associated WriteRequest is the complete existing owner model-owned write-token request carrier, including authorized Get and Scan over the pinned base plus own current overlay, as well as admitted CreateRelation/CreateKV/Put/Delete; the earlier abbreviated WriteRequest comment omitted Get. Dispatching Get or Scan through the write-token method is not itself a stage mutation. Adapter checks read action permission and exact typed scope for Get/Scan, write/DDL action for the other requests; successful Get/Scan never raises overlay generation or changes private effects. Results keep model R157 Found/NotFound, Staged versus original Committed visibility and Complete|More continuation; no synthetic commit position or new operation. This is an interface clarification; no Core import of semantic owner types.

Controlling design references: [model.contract.md](../../samueldb-model/src/model.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-E3EEFE95A2B20E35B14C-R158-01.** A writer-context Get MUST be routed through the existing qualified adapter under read permission, return its own staged or pinned-base value, and not alter overlay generation.

**TEST-E3EEFE95A2B20E35B14C-R158-01 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R158-01).** NotRun: With valid writer and read action, stage Put key K→V, record overlay generation G, execute Get(K) through associated writer request and verify Found with Staged visibility and generation G unchanged; an independent reader sees precommit value/absence. Remove read permission while retaining write-only permission: Get/Scan denied, prior stage preserved and no provider read of protected row.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Keep existing Core abstract EnginePort shape and associated types acyclic. Explicit D1C requests are separate from G1-V and require verified mode-2 bootstrap and matching owner admission/readiness through injected authority. Core need not import WAL/native/composition or implement recovery.

Controlling design references: [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md).

**REQ-E3EEFE95A2B20E35B14C-R159-01.** MUST refuse a D1C request when selected mode or qualification differs, before exposing database Ready.

**TEST-E3EEFE95A2B20E35B14C-R159-01 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R159-01).** Proposed NotRun: request D1C with a mode-1 descriptor, then an exact mode-2 descriptor with absent owner readiness; both fail closed without exposing Ready.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Separate D1C-ID1 generic owner port
Keep the G1-V EnginePort and its associated native volatile outcomes unchanged. Add only a separate planned Core DurableEnginePort contract for an explicitly selected fresh mode3 D1C-ID1 store, not generic implicit durability. Associated types carry the existing owner-defined typed ReadRequest, ReadResult, WriteRequest and WriteResult; a transaction-owned DurableWriteDisposition; a transaction-owned scoped ResolveRequest/ResolveResult; an opaque adapter-owned instance/read/write token; an owner-proved coherent readiness stamp containing StoreID, current runtime incarnation, selected mode and actual verified frontier/catalog with allocation H/proof coverage. The Core-owned checked public facade validates explicit profile and current scope before issuing short-lived private phase permits. Proposed semantic methods: initialize under owned RequestGrant and checked OpenPermit; begin_read(mode, grant); begin_write(grant); read/write typed requests under OperationPermit; commit/abort consuming or terminalizing unique write token and returning only exact original durable owner disposition; resolve original current-authorized durable scope via ResolveRequest and owned grant (not a G1-V lookup); end_read and close/retire under original CleanupPermit as separately tracked drain. No Core direct dependency on transaction, WAL, recovery, storage-native or catalog/model. Keep associated types opaque and borrow lifetimes as in G1-V, with no unqualified public permits or raw storage handles.

Host injects the qualified same-root durable adapter plus the recovery owner port via the existing composition/transaction owner seams; recovery must verify the exact same active fenced provider instance transferred into serving, not hand back a freestanding readiness boolean or reacquire another root. Pending registry lease transitions Adopted only after verified boot mode3, coherent catalog/frontier and complete allocation proof, current scope plus owner life policy; private cleanup remains counted on any refusal. No Ready from a readable descriptor, complete frame or isolated diagnostic. On unresolved/known durably decided but unpublished outcome retain the exact owner obligation, fence new effects and never translate into volatile success; cleanup does not decide terminal truth. Resolve on a later authorized ready incarnation can address original StoreID/tenant/client/window/key/digest within matching evidence, not an old local token. Do not reopen a retired writer or expose unresolved evidence as public receipt. End/Close continue exact counted-drain responsibilities; no durable abort/commit receipt from cleanup alone. Earlier mode2 candidate stays separate; no mode bit conversion.

Controlling design references: [lib.contract.md](lib.contract.md) · [lifecycle.contract.md](lifecycle.contract.md) · [provider.contract.md](../../samueldb-registry/src/provider.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [retry.contract.md](../../samueldb-transaction/src/retry.contract.md) · [recovery_state.contract.md](../../samueldb-recovery/src/recovery_state.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md).

**REQ-E3EEFE95A2B20E35B14C-R160-01.** The durable Core interface MUST keep exact mode3 owner readiness, typed disposition and historical Resolve separate from G1-V and from raw physical proof, without adding a reverse dependency.

**TEST-E3EEFE95A2B20E35B14C-R160-01 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R160-01).** NotRun: inject a qualified mode3 adapter providing a same-root complete recovered stamp after Pending lease; open and reserve only, close under unresolved evidence, deny new effects and no durable terminal result. Separate healthy reopen resolves same original scoped identity as unknown, not a new write; pass mode2 descriptor, stale incarnation or foreign key and refuse without lookup.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Separate opt-in G1-V typed reference query only; existing G1-V API and selectors are unchanged. Host admission MUST supply one scoped immutable read lease carrying the coherent incarnation/frontier/catalog epoch and qualified capability; query consumes it without Core depending on query and cannot mint or refresh it. No executable code or production activation.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-E3EEFE95A2B20E35B14C-R164-01.** Host admission MUST supply one scoped immutable read lease carrying the coherent incarnation/frontier/catalog epoch and qualified capability; query consumes it without Core depending on query and cannot mint or refresh it.

**TEST-E3EEFE95A2B20E35B14C-R164-01 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R164-01).** Pin F1/E1; a writer publishes F2/E2 before execution. An eligible live lease uses F1/E1 only; close that lease and retry, then refuse rather than silently pin F2/E2.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 165 — Parallel owner-contract reconciliation

Separate optional Q0 bridge proposal, not a change to EnginePort Get/Scan. A sealed Core read-owner façade invokes a proposed generic extension implemented by the already-bound Transaction adapter: it lends the borrow of its existing private ReadToken plus a scoped OperationPermit internally, never returning either to the host or Query. Associated command/evidence types are supplied by Transaction; Core does not name Query or its semantic plan. A call validates current pinned instance and admitted operation under Core's existing lifecycle; a nonqualified adapter refuses before constructing an attempt. The host passes only its borrowed checked ReadTxn and registered adapter, not a new provider. Query sees only the typed operation handle from that adapter, with private fields and invariant lifetime. Do not make arbitrary adapter/test implementation evidence production-capable.
Boundary table: begin attempt consumes a query-owned admission grant under the already checked parent, returning an attempt bound to exact source, snapshot and scope; private scan child borrows the attempt; owning close or qualified exhaustion of the scan drains the child and retains attempt registry record. Finish uses a new current operation permit on the same still-live parent: expected charged result custody and one owner-issued complete scan witness; atomically transfer result ownership and invalidate the attempt under the same final gate as parent close/fence, then release residual holds. No formatter/comparator, network or allocation inside publication gate. Failure drains only attempt-owned resources; leave caller ReadTxn usable unless its existing owner state is terminal.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [Cargo.toml.contract.md](../../samueldb-query/Cargo.toml.contract.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-E3EEFE95A2B20E35B14C-R165-01.** Core MUST keep read token private and supply checked parent-specific permits to the exact bound adapter without selecting Query or accepting a caller-created readiness proof.

**TEST-E3EEFE95A2B20E35B14C-R165-01 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R165-01).** NotRun: create matching descriptor on two G1-V handles; pass B adapter or B ReadTxn to the A attempt handoff. Refuse before scan; confirm A End ownership stays with caller.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 166 — Architecture and owner boundary reconciliation

Proposed Core read-extension capability is private-field and lifetime-bound to borrowed ReadTxn, database instance, exact registered EnginePort adapter identity, scope and cancellation lineage. Transaction implements a Core-owned generic behavior interface via its already allowed dependency; do not require an externally implemented trait to satisfy an inaccessible sealing trait. Instead seal checked capability construction and adapter identity registration inside trusted Core admission. Implementing behavior or possessing another adapter reference creates no authority. Internal entry accepts transaction-associated command/witness types, dispatches only to the already registered exact adapter, and exposes neither raw ReadToken nor OperationPermit. Provide operation-scoped non-escaping internal view sufficient to check the borrowed identity; callers never receive a token substitute. Final gate is one owner-ordered decision covering current parent, policy freshness, active attempt and resource-ownership transfer. An independently sampled policy check without a fence or matching owner guard is insufficient; return no result if this cannot be proven. The final gate performs only checked compare/state transfer with no user or adapter callback, allocation, I/O or arbitrary destructor while locked; return detached residual cleanup to its owner after unlock.

First-profile lock and ownership scope: support only local G1-V admission and locally serialized lifecycle/fence, not a separately mutable remote grant. The existing owner final-transfer serialization point controls exact current parent-open status and local scope revision. Local invalidation, End/Close, and accepted final transfer are ordered at that same gate. If an adapter/host cannot make the scope revision current within that decision, refuse Q0 before attempt admission instead of checking a detached revision. Security evaluates field/order use under the frozen scoped local grant outside the gate; no Security callback at transfer. The gate compares only immutable bound metadata against live owner facts and consumes the attempt's final transfer right through an inline, pre-reserved owner-held slot. The exact original issuer/attempt, captured root, scanned relation and drive coverage, grant/authorization revision, and destination charge transfer must agree. Scan child ownership is already drained, result escrow and terminal registration are still held. External policy terms and separate writable or remote access are out of profile. Same gate adjudication does not permit public cross-owner state mutation or expose SQL/DDL/WAL. Finish refusal leaves no released bytes; detached owner cleanup after unlock is not authority to retry or reacquire a new read.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-E3EEFE95A2B20E35B14C-R166-01.** Core MUST preserve existing Get/Scan and register the Q0 extension separately; issue only lifetime-bound checked scope and deny any unbound adapter, private-token export or user work under final transfer lock.

**TEST-E3EEFE95A2B20E35B14C-R166-01 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R166-01).** NotRun: Construct alternate behavior with same public identity label but different binding, then request checked capability from a valid Read. No transfer or scan. Supply slow predicate and race End: owner lock never held during predicate, End/finish selects only one outcome.

**REQ-E3EEFE95A2B20E35B14C-R166-02.** For the Q0 local profile, Core MUST order parent End, local scope fence, and qualified transfer at one owner decision point; a host with independently changing authorization without this ordering MUST refuse before opening an attempt.

**TEST-E3EEFE95A2B20E35B14C-R166-02 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R166-02).** NotRun: finish compares matching frozen local scope; inject local invalidation at each boundary before or after compare, and require only outcomes consistent with gate order. Control with detached third-party revision offers no admission.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V Q0 only. No new graph edge, parser/runtime activation, replay, protocol serialization or storage format change. A valid bound adapter is pre-registered under existing authority, not inferred from available behavior.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [lifecycle.contract.md](lifecycle.contract.md) · [context.contract.md](context.contract.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-E3EEFE95A2B20E35B14C-R167-01.** The local Core gate MUST own one preallocated attempt slot tied to the exact admitted adapter, parent generation, immutable cut and local scope revision. Before entering the gate, the trusted bound adapter validates/drains its witnesses and submits noncopyable precharged candidate and detached cleanup by value. Under the gate, Core compares current state, deadline and the immutable ticket scope, and only moves the candidate out of its sole private escrow on success; no separate mutex, dynamic callback, allocation or destructor in the critical section. On refusal return still-owned staged value to its one cleanup owner after unlock; no second release.

**TEST-E3EEFE95A2B20E35B14C-R167-01 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R167-01).** NotRun: Use a synthetic candidate with a Drop observer and distinct owner identifiers. Race parent close first versus transfer first; no Drop/callback while gate held, exactly one cleanup or published result, no double release or fresh admission.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate candidate for the restricted local volatile two-role join on an already admitted G1-V Read. No modification to existing single-source Q0 semantics, broader SQL-J1 LIMIT/ORDER BY/D1C alternatives, physical providers, layouts, graph or build/runtime selection. One Core final release authority, no public cursor.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [state.contract.md](../../samueldb-transaction/src/state.contract.md) · [manager.contract.md](../../samueldb-transaction/src/manager.contract.md).

**REQ-E3EEFE95A2B20E35B14C-R170-01.** The separately selected local join host MUST reserve one nonreusable Core JoinAttempt slot under one originally borrowed immutable Read parent, one policy revision, the exact adapter and two distinct authorized role bindings. Only one Core final gate may consume the prepared complete-and-drained join witness and move the entire precharged result. End/Close/local invalidation wins or loses at that single point, never provider lock. Validate recorded original parent cut, not current live root; no callback, lock nesting, allocation or destructor under final gate.

**TEST-E3EEFE95A2B20E35B14C-R170-01 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R170-01).** NotRun: Self-join over same base ObjectID with distinct aliases, then publish a new root mid-join; both roles read old captured root. End before final gate yields no result (one attempt cleanup), control Finish first returns once and later End cannot retract it.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 187 — Proposed Q0-ORDER1 owner handoff and resource isolation

Use the original Q0 host-owned release gate for a separately eligible ordered attempt; capture the selected plan and order-disclosure policy in its identity, cannot reuse a different baseline attempt. Before gate, all scan children are exhausted and drained and admitted output prepared; compare the original parent identity, incarnation, live state, authorized generation, one eligible token and charge custody. The sort supplies complete projection evidence, not release authority. Move precharged result at most once; no allocation, callbacks, fallible disposal or sorting inside gate. Keep source and scratch cleanup separate from receiver disposal.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [authorization.contract.md](../../samueldb-security/src/authorization.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [executor.contract.md](../../samueldb-query/src/execution/executor.contract.md).

**REQ-E3EEFE95A2B20E35B14C-R187-01.** Core MUST transfer exactly one complete prepared ordered projection under original attempt, policy and custody checks.

**TEST-E3EEFE95A2B20E35B14C-R187-01 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R187-01).** O-14: submit prepared permutation from wrong attempt or stale policy to original Finish; refuse without receiving rows or adopting another attempt charge.


## Revision 194 — Scoped design closure

For the separately selected SDL-K1 local cell Core uses its existing registered generic Read extension and a distinct PointAttempt kind, not a new public Get API, Core→Query edge, or new provider. Permit construction occurs only after the original live borrowed Read and selected adapter have matched, not on parser success. Record opaque attempt identity, original database/parent/adapter and cut, scope revision and one private publication slot with the existing owner gate. Transaction binds the exact granted KV namespace within that cut, performs one typed private Get, then returns a sealed PointResolved witness for its original operation and PointChildDrained for the same child. Found and authorized NotFound are the only completed successful discriminants; a Relation descriptor, wrong type, missing permission, returned Null, resource error or unresolved cleanup has no success witness. A private native lookup result is not externally observable before release.

At Finish before taking the gate, ensure that result custody is fully prepared with Resource ticket, the two sealed witnesses correspond to the same attempt and the typed Found/NotFound branch; no caller can construct these tokens. Under the existing local single owner gate compare identity, cut, scope fence, parent still live, not cancelled, exact unconsumed reserved transfer right, authenticated witness identities and held result charge; atomically consume the right and move custody into the reserved output slot. Do not run comparator, provider callback, allocation, parser, user callback, drop or destructor in the gate. Cancel/End first prevents transfer; transfer first retains receiver custody and cannot be undone by later cancellation. No second Get, no fallback to Scan, no new Read and no native baseline mutation. Cleanup drains outside the gate or remains a registered obligation. The host retains End ownership.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [state.contract.md](../../samueldb-transaction/src/state.contract.md) · [manager.contract.md](../../samueldb-transaction/src/manager.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-E3EEFE95A2B20E35B14C-R194-01.** Core MUST release a complete, charged point result at most once solely through the original owner fence after exact point-resolution and child-drain evidence, not scan exhaustion or a publicly released native Get.

**TEST-E3EEFE95A2B20E35B14C-R194-01 (NotRun; verifies REQ-E3EEFE95A2B20E35B14C-R194-01).** K1-C1: resolve authorized key K at cut C; lose child-drain evidence, then request Finish. No result transfers. With actual matching drain and valid parent, Finish moves exactly one result; repeated Finish refuses. Separately race Cancel or End before versus after transfer; before yields no result, after leaves receiver custody. No second read or provider callbacks in the gate.

**Design handoff disposition:** SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged.

**Remaining gate:** Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.

## R210 — Native owner fence on failed Begin

**REQ-E3EEFE95A2B20E35B14C-R210-01.** The exact provisional child drain observation and the originating instance's
availability are distinct. A failed BeginRead or BeginWrite whose owner error
has FencedUnavailable effect disposition MUST fence Core admission as
Unavailable before attempting the original child cleanup, even when the actual
provider proves that the failed child installed no pin or writer. Preserve the
original scoped error (including ClockUnavailable or ClockRegressed) only once
that exact child is proved drained and Core's hold has settled. When cleanup
cannot be proved, retain unresolved custody and return the owner fenced
Unavailable classification instead. Ordinary Busy, Unsupported or other
non-fencing refusal with proved cleanup leaves the existing Ready instance
unchanged. The fence neither invalidates old-generation cleanup authority nor
permits a new Begin, a Ready descriptor, a replacement incarnation or a
Registry lease release before exact close/drain.

**TEST-E3EEFE95A2B20E35B14C-R210-01.** With a real local G1-V memory host, make the monotonic clock
unavailable before BeginRead or regress it before BeginWrite; both return
their respective owner error, settle the failed child's held baseline, expose
Unavailable (not Ready), and reject further admission after the clock returns.
Explicit Close drains the original instance and settles its existing Registry
obligation. Independent controls require ordinary Busy and Unsupported refusals
to leave Ready and settle only their own provisional hold. This is scoped to
G1-V availability, not durable outcome recovery. Refer to the matching revision verified-file register for executed local fixture evidence; no hosted, durable or production qualification is asserted.

## Revision 214 — Move-only writer cancellation dispatch

**REQ-E3EEFE95A2B20E35B14C-R214-01.** The active public WriteTxn MUST issue at most one private WriterCancel borrowing its original DatabaseHandle independently of its mutable wrapper. The right is consumed by cancel(), never cloned, reconstructed, rebound or used for other requests. Revalidate exact original counted child and live adopted binding; invoke the registered EnginePort cancel_writer with the originating instance and CancelPermit outside every Core/Registry gate. Core MUST NOT manufacture AppliedBeforePublication or PublicationAlreadyWon, infer abort or commit, release charges or mark a known publication undone. Preserve the actual owner observation even when close follows. A pre-issued right may ask the actual provider while the original child is still counted after publication; new issuance after terminal commit, duplicate issuance and stale or replaced child refuse. The default method for an adapter without the actual hook is Unsupported, not a successful cancel.

**TEST-E3EEFE95A2B20E35B14C-R214-01.** Use the real G1-V host to issue independent cancellation before actual publication and after publication before original drain; verify exact owner order, retained known receipt, no duplicate issue, no additional effect and stale ticket refusal after replacement writer. Core-only fallback fixture covers Unsupported/duplicate/stale but never qualifies actual provider ordering. Refer to the matching verified-file register for actual executed subsets; broader production and durable claims remain NotRun.


## Revision 216 — Qualified one-shot Q0 entry and exact result settlement

**REQ-E3EEFE95A2B20E35B14C-R216-01.** The opt-in Q0EnginePort extension MUST run solely on the actual originally adopted static adapter and original borrowed ReadTxn token, after exact checked child admission and reviewed TypedQuery capability. It must bind actual provider pin stamp, shared clock, checked deadline and observed floor before access. Core reserves one original attempt and creates a fresh resource lineage, and dispatches only to the registered adapter, not caller-supplied callback. Only authentic owner-staged complete drained candidate is accepted; on refusal the same registered adapter explicitly disposes the exact buffer outside Core gate, and failed settlement retains/fences unresolved custody with no public success. ReadTxn.End consumes the original and cannot race its own borrowed one-shot. Scope-close may race through the actual Core gate. Public independent attempt cancellation capability remains unissued; do not treat private gate fixtures as actual in-flight cancellation.

**TEST-E3EEFE95A2B20E35B14C-R216-01 (NotRun for full acceptance; scoped executed evidence below).** Core compile-negative ReadTxn borrowed End and WriterCancel passed. Actual host live_authorization::actual_q0_close_wins_after_prepared_scan_drain_before_final_transfer, actual_q0_clock_unavailable_after_prepared_scan_drain_before_final_transfer and actual_q0_released_value_retains_charge_after_close_and_original_read_end passed using the qualified selected host assembly and actual bounded observer. Broader production, durable and public independent cancellation acceptance NotRun.

The selected local candidate is default-off; prior G1-V and all existing contract text remain intact. No durable, parser, network, production clock or hosted CI acceptance is asserted.


## Revision 217 — Move-only pre-registered Q0 execution and cancellation rights

**REQ-E3EEFE95A2B20E35B14C-R217-01.** The approved optional caller surface MUST prepare an exact counted Q0 attempt against the existing borrowed ReadTxn, its exact live specialized adapter and original pin, context, resource grant and deadline before dispatch. One linear move-only execution ticket accepts one typed request at execute (no request or source access accepted during prepare) and cannot use another parent. A distinct move-only cancellation handle borrows that original database gate and identifies the one original child/attempt; there is no retarget argument. Before dispatch recalculate current exact clock/cancel/deadline, refusing and settling known clean on cancellation. Dropping a never-dispatched ticket explicitly settles its owned attempt grant then registration (failure fences, retains unresolved obligation); dropping an unused cancel handle does nothing. Existing query_q0 one-shot signature remains and delegates internally to this exact path. The cancellation handle neither consumes the original ReadTxn nor creates drain, retry, result or external effects. This supersedes Rev216 standalone cancellation hold only for explicitly selected local Q0.

**TEST-E3EEFE95A2B20E35B14C-R217-01 (NotRun for full acceptance; scoped executed evidence below).** Core compile-negative Q0Execution and Q0Cancel clone cases and borrowed End passed; independent seven negative public authority compile controls passed separately. Actual host predispatch cancel, abandoned ticket and unused cancellation distinction, stale same-read successor, stale after End, foreign same-label owner, actual transfer/cancel ordering passed. Actual native mid-scan cancellation after a genuine private page was released and cancellation plus unavailable original clock precedence also passed. No durability or production-host claim.

This amendment changes only the approved native local candidate. No public durable receipt, source format, production qualification, dependency or remote operation is introduced.


## Revision 219 — One original generic query lifecycle with disjoint reviewed binding class

Owner-approved narrow native AGG0 integration, not hosted or production qualification. Existing design text and historical NotRun scopes retained.

**REQ-E3EEFE95A2B20E35B14C-R219-01.** During existing prepare_q0, after original read permit and explicit TypedQuery checks, Core MUST require the concrete Q0Binding inert private class to match the exact reviewed descriptor in the existing validated original context. Ordinary owner constructor selects projection; from_aggregate_owner selects aggregate and preserves original stamp, clock and deadlines, exact synthetic observer semantics. Mismatch refuses Unsupported at Scope before original attempt registration or output bearing stage. This does not mint any rights from marker/metadata; same original static adapter, counted read, permit/clock/registration, generic ticket, independent move-only cancellation, scan/drain and sole final transfer remain mandatory. Preserve Q0EnginePort trait shape, existing query_q0 and prepare_q0 signatures, generic custody and one final gate. No new gate, result slot, callback, allocation/destructor under lock or query algorithm.

**TEST-E3EEFE95A2B20E35B14C-R219-01 (Pass for the named local controls only; verifies REQ-E3EEFE95A2B20E35B14C-R219-01).** Actual Core exact_q0_reviewed_class_matches_concrete_owner_binding_before_registration passed under q0-read-extension: both specialization directions with equal fingerprints/test fixture original adapter and wrong class refuse with zero or sufficient retained grant, no dispatch or lost held extent, exact matching class may prepare once and dropping unstarted ticket restores held extent and same read. This is a synthetic Core admission fixture, not proof of actual aggregate scan or result. Full host acceptance remains separately checked.

Prior document SHA-256 before this amendment: `7eff3a362410b87d3dbf94fb9df4f542a6a2a86463f9d5563bfb74120b94f25c`.


## Revision 220 — One original query gate recognizes disjoint GROUP0 concrete binding class

Owner-approved narrow native GROUP0 static qualification only. Original contract body and historical readiness/NotRun scopes retained.

**REQ-E3EEFE95A2B20E35B14C-R220-GROUP-01.** The existing Q0Binding private class must distinguish Projection, Aggregate, Grouped and Ordered. from_grouped_owner selects the distinct inert class while preserving exact original stamp, clock/deadline and optional synthetic observer. Existing prepare_q0 MUST match concrete binding class to actual trusted reviewed descriptor before registering any attempt or physical borrow; mismatches refuse Unsupported even if budget insufficient. No authority from marker alone. Same Q0EnginePort trait shape, generic move-only Q0Execution/Q0Cancel, exact attempt registration/cleanup, scan/drain and final transfer remain; no second gate/attempt, callback under lock, result slot, algorithm or dependency. Original constructors remain unchanged for prior classes.

**TEST-E3EEFE95A2B20E35B14C-R220-GROUP-01 (Pass for named local controls only; verifies REQ-E3EEFE95A2B20E35B14C-R220-GROUP-01).** Actual exact_q0_reviewed_class_matches_concrete_owner_binding_before_registration passed all four actual reviewed classes with each of three wrong concrete owner bindings (12 class mismatch cases at both zero and sufficient retained grant), no dispatch or lost held extent. All four matching classes may register once; dropping unstarted ticket restores original grant, same read ends and database closes. Synthetic Core admission fixture only, not actual GROUP0 source/semantic execution.


## Revision 220 — One original query gate recognizes disjoint Q0-ORDER1 concrete binding class

Owner-approved narrow native Q0-ORDER1 static qualification only. Original contract body and historical readiness/NotRun scopes retained.

**REQ-E3EEFE95A2B20E35B14C-R220-ORDER-01.** The existing Q0Binding private class must distinguish Projection, Aggregate, Grouped and Ordered. from_ordered_owner selects the distinct inert class while preserving exact original stamp, clock/deadline and optional synthetic observer. Existing prepare_q0 MUST match concrete binding class to actual trusted reviewed descriptor before registering any attempt or physical borrow; mismatches refuse Unsupported even if budget insufficient. No authority from marker alone. Same Q0EnginePort trait shape, generic move-only Q0Execution/Q0Cancel, exact attempt registration/cleanup, scan/drain and final transfer remain; no second gate/attempt, callback under lock, result slot, algorithm or dependency. Original constructors remain unchanged for prior classes.

**TEST-E3EEFE95A2B20E35B14C-R220-ORDER-01 (Pass for named local controls only; verifies REQ-E3EEFE95A2B20E35B14C-R220-ORDER-01).** Actual exact_q0_reviewed_class_matches_concrete_owner_binding_before_registration passed all four actual reviewed classes with each of three wrong concrete owner bindings (12 class mismatch cases at both zero and sufficient retained grant), no dispatch or lost held extent. All four matching classes may register once; dropping unstarted ticket restores original grant, same read ends and database closes. Synthetic Core admission fixture only, not actual Q0-ORDER1 source/semantic execution.

Prior document SHA-256 before both amendments: `eaa5af6b94d355e010ed7d00734972b8581b0f65b134aa73047e647d80a2dff2`.


## Revision 221 — Original same-parent join binding and one result gate

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-E3EEFE95A2B20E35B14C-R221-JOIN-01.** The exact static join adapter MUST supply from_join_owner matching original Q0JoinReference reviewed descriptor before registration. The original registration/identity records the join class; role proof must be bound to that original parent and exact attempt. Original Q0EnginePort and generic prepare_q0/query_q0/move-only cancel, EOF/drain/proof and sole Core final transfer remain unchanged. The Transaction owner must prove left exhaustion, actual ordered right-pass complete per admitted left row and positive child drain, not a second independently issued read, before ordinary scan completion. Core binds the class and transfer evidence, not join predicates, cardinality or synthetic null extension.

**TEST-E3EEFE95A2B20E35B14C-R221-JOIN-01 (Pass for named local owner controls only; verifies REQ-E3EEFE95A2B20E35B14C-R221-JOIN-01).** Actual exact_q0_reviewed_class_matches_concrete_owner_binding_before_registration passed all five reviewed classes under Q0, all six under K1, each wrong class with both zero and sufficient retained grant refuses before registration/no dispatch, matching prepared/drop exact cleanup. Actual join role and scan completion remain separate Transaction/host evidence.


## Revision 221 — Same original point registration and release gate, distinct witness kind

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-E3EEFE95A2B20E35B14C-R221-K1-01.** The exact static K1 point adapter MUST supply from_point_owner under explicit k1-read-extension, matching the original reviewed K1PointReference before registration. No new public Get, EnginePort method, independent read or final gate. The same generic prepare_q0/query_q0/move-only cancel and shared existing gate own this one point attempt; the original record/class and opaque PointResolved+PointChildDrained bind exact native point branch, key/type/cut evidence (Transaction owner), selected charged custody, floor and original operation. Scan completion is invalid. Only confirmed positive child drain enables point success seal, or separately resolves failed cleanup without a success branch. Cancellation/closure/deadline/current clock and charge checks unchanged; final transfer at most once under same gate, no allocator, data callback or destructor in it.

**TEST-E3EEFE95A2B20E35B14C-R221-K1-01 (Pass for named local owner controls only; verifies REQ-E3EEFE95A2B20E35B14C-R221-K1-01).** Actual exact_q0_reviewed_class_matches_concrete_owner_binding_before_registration passes six classes × five wrong concrete binding classes each zero/sufficient retained grant, exact matched prepare/drop. Synthetic Core lifecycle tests point_witnesses_are_disjoint_and_original_gate_orders_transfer, point_witnesses_cannot_rebind_to_successor_attempt_in_same_parent, unresolved_point_child_remains_counted_and_fences_parent pass: exact point custody, no scan-derived success, no stale proof retarget, cancelled/clock unavailable first refusal, moved result survives later cancel, unresolved physical cleanup counted/fenced. Actual typed native Get/point provider proofs remain host/Transaction-owned; no physical index claim.

Prior document SHA-256 before this amendment: `2b017add0c20c635d431b308d37ceaa1a5e7fafe5b0f136248d0971234f1856a`.


## Rev223 — selected D1C-ID1 Core owner seam

**REQ-E3EEFE95A2B20E35B14C-R223-01.** Separate generic durable port uses same exact registry Pending/Adopted lease, explicit mode3 descriptor, current scope, and owner-owned RecoveryProof independently verified against the original serving InstanceToken before Ready. Typed read/write/reservation/historical resolve callbacks take exact bound attempt and owned grant. Observations bind original attempt identity by private witness, sequence and phase; Completed and genuine pre-submission Refused are positive child-drain attestations by trusted owner, never constructed by Core. Fenced/unsafe retry diagnostics are unresolved, not terminal truth. Unresolved/decided-but-unpublished fence admission and preserve counted original debt; close can discharge only after exact owner retirement observation. Borrowed registry/child check is not actual physical fencing or Security authorization. No physical provider/terminal proof fabricated.

**TEST-E3EEFE95A2B20E35B14C-R223-01 (verifies REQ-E3EEFE95A2B20E35B14C-R223-01).** Integrated synthetic owner fixture: wrong mode/unqualified open refused and pending settlement, successful adopted same instance, unresolved Reserve blocks fresh effects, close incomplete retains lease, later qualified drain discharges once, healthy reopen new incarnation resolves original scoped key unknown, foreign StoreID refuses before lookup, FencedUnavailable refusal retains unresolved debt. Actual durable provider recovery/fence/publication acceptance remain held. Exact local execution evidence separate; full provider, release and production qualification remain NotRun.


## Revision 224 — Scoped D1C consuming session owner candidate

**REQ-E3EEFE95A2B20E35B14C-R224-01.** D1C generic consuming DurableSessionPort extends existing one-call owner API without new dependencies or provider authority. ReadToken/WriteToken are opaque and never returned publicly; Begin creates exact counted parent child, Read/Stage dispatch short-lived permits with new checked dispatch sequence, owner admits one writer and permits pinned concurrent readers. Stage returns distinct nonterminal Staged/Refused/Unresolved, Commit terminalizes original token only after preflight and returns owner-proved original disposition after exact current gate and checked retirement. Abort consumes original token under exact child cleanup permit; typed terminal disposition and actual same-child drain are separate. No terminal receipt from cleanup or stage, and any known unpublished decision remains fenced or ambiguous unresolved evidence stays retained. Dropping an unended child retains debt. Close fences admission through the existing Gate, observes active child count and releases original Registry lease only after exact owner retirement. Shared borrowed sessions can explicitly drain while close is pending; no callback under the gate. Historical Resolve remains existing digest-qualified route; key-only live Resolve and provider-backed actual D1C implementation remain held.

**TEST-E3EEFE95A2B20E35B14C-R224-01 (verifies REQ-E3EEFE95A2B20E35B14C-R224-01).** Actual synthetic Registry/Core adapter begin/read/end, single writer refusal, overlapping pinned read and stage/commit, exact child/dispatch mismatch, foreign ledger/store/stale scope, duplicate terminal call, unknown stage followed by abort cleanup with no release, live-close and failed drain, unpublished commit, healthy reopen exact original Resolve unknown; prior one-call and G1V retained. Actual provider/host and wider D1C integrated qualification remain NotRun.

## Rev242 actual Core/Registry identity fixture boundary

**REQ-E3EEFE95A2B20E35B14C-R242-01.** Only the existing `d1c-historical-release-fixture` unit-test configuration exercises a historical gate diagnostic with the real Core DurableDatabase and actual counted Registry QualifiedPort from its private lease field. It validates original host root, generation, incarnation, scope, provider qualification coordinate, ledger and effective adopted lease while the existing synthetic D1C owner is alive. The diagnostic gate's inert bytes are immediately disposed, not returned to a caller. Two same-labeled adopted databases in independent owners, stale view generation, equal ordinals, wrong ledger, closed original, and same-root successor incarnation are rejected. No new production database method, role, feature, direct edge, historical capability or Ready semantics. Existing D1C fixture conformance records and synthetic adapter are not historical source proof.
**TEST-E3EEFE95A2B20E35B14C-R242-01 (Pass, local fixture only).** historical_fixture_bound_to_actual_core_host_and_lease verifies original admitted lease, independently adopted same-label foreign host, stale Registry generation, foreign Resource ledger, closed original and successor instance; both original registry ledgers settle and adopted counters return to zero. Selected/nonselected regression and strict Clippy; existing synthetic D1C adapter does not represent actual durable media or authenticated historical state.

**REQ-E3EEFE95A2B20E35B14C-R242-02 (proposed, owner review required).** A future real historical static host must hold its own reviewed, separately qualified owner role and actual original counted lease; neither existing LocalDurableEnginePort nor G1-V Q0 role admits historical capability. Core retains the borrowed actual host identity plus scope, exact adapter identity, current Registry generation and original authority slot; it mints a request-specific opaque HistoryCommitAttempt only on its own admission gate. Registry is not Security/source semantic authority: adding a specialized review record with raw conformance flags would be insufficient. The reviewed static assembly must name the concrete Security and complete retained-source proof producers and bind their original identities and exact resource custodies. Core must not expose an unconstrained generic public constructor, an implementable trait accepted merely by type name, or a public reviewed-record constructor allowing a caller to assert checked source/drain. The cross-owner trust seam requires an explicit reviewed installation mechanism (independent static assembly qualification under original Registry bootstrap authority, or an approved dependency/proof-type change if the existing graph cannot enforce it). No new edges or role admitted in this revision.
**TEST-E3EEFE95A2B20E35B14C-R242-02 (NotRun).** Actual specialized host binding, typed independent policy and retained-source proofs, foreign/stale adapter rejection, attempted public witness construction and full shared owner gate race remain unqualified.

## Rev243 linked diagnostic gate
**REQ-E3EEFE95A2B20E35B14C-R243-01.** Existing explicitly selected `d1c-historical-release-fixture` permits diagnostic-only `DurableDatabase::historical_fixture_registration` on this actual DB's original live adopted lease, exact current identity/scope, same Resource ledger and admitted ceiling. Inspect immutable borrowed request labels and charge input extent; register one counted child under the original lifecycle gate, not a second DB or ordinary read. No generic provider callback, new Registry role, production historical authorization, source qualification or returned row. Rev242 proposed real owner-install interface remains NotRun.
**TEST-E3EEFE95A2B20E35B14C-R243-01 (Pass, selected diagnostic only).** Existing actual Core/Registry host fixture expanded to cover linked registration, one-shot slots/attempt, foreign registration/grant, actual threaded policy/source/cancel first, transfer-first, actual close-before-transfer retaining original counted lease until explicit settlement; both registry adopted counts and known charges zero. Synthetic D1C adapter is not actual historical source proof.

## Rev244 original local source-work debt and settlement
**REQ-E3EEFE95A2B20E35B14C-R244-01.** The original counted diagnostic Core child may not infer local source work completed from a refusal, cancellation, policy revoke, source invalidation, or ordinary DB provider retirement. Identity-bound source work token issued from original source slot before actual owner point lookup supplies only a local fixture lifecycle obligation. Actual owner checked known cleanup before exposure or exact owner completion consumes that original token. Unknown or lost work preserves the original counted child and Resource custody; ordinary provider retirement remains insufficient. No new Registry role, production historical read, physical source pin or durable provider proof.
**TEST-E3EEFE95A2B20E35B14C-R244-01 (Pass, selected local Core host fixture).** Expanded real adopted Core/Registry fixture tests original source-work completion, duplicate and foreign start, pending-work candidate refusal, known owner cleanup after revoke without resuming authorization, source completed then shared final gate races, prior no-source synthetic control and close-first. Actual retained content/owner proof checked by separate Backup fixture; ordinary historical proof remains NotRun.

## Rev245 independently enrolled provider diagnostic accounting
**REQ-E3EEFE95A2B20E35B14C-R245-01.** Existing actual Core/Registry counted diagnostic host may enroll separate original provider Resource work and exact staged policy/source custody. Independently checked concrete Native/Platform read-handle drain in composed selected fixture may supply marker only via actual owner checked release and host matches actual independent Native origin; Core synthetic probe verifies Resource accounting only. Core accepts no physical-drain bool or Native source dependency. Distinct production semantic retention pin through final Core transfer is not established by dropping read handles or unlocking; unlock-to-transfer TOCTOU and physical source authority remain held.
**TEST-E3EEFE95A2B20E35B14C-R245-01 (Pass, local Core fixture).** Existing actual Core host expanded: duplicate enroll, exact local source completion, prepared stage with pending provider charge, same-slot recheck, matching Resource marker, refusal foreign slot/grant and diagnostic-only transfer. Concrete Native proof is separately tested by provider/host, not this synthetic adapter.

## Rev246 original retained-source diagnostic obligation
**REQ-E3EEFE95A2B20E35B14C-R246-01.** Existing selected actual Core/Registry host may register distinct original retention accounting at the original counted child after independent provider work enrollment. The actual Native owner retains original physical read fence after member drain and through diagnostic gate; the host rechecks concrete retention and separately verifies Native identity. Core finish_retained requires exact same original move-only retention token and a borrowed exact still-owned charge, matching original lineage and provider Resource settlement. Close-first leaves original counted child until terminal postrelease and accounting; ordinary provider drain cannot discharge lost retention. No new production source authority, persistent-version semantic pin, or ordinary historical data result. Actual concrete retained-version production provider still held.
**TEST-E3EEFE95A2B20E35B14C-R246-01 (Pass, local Core fixture).** Expanded existing actual adopted Core/Registry host tests retention accounting through threaded revoke/cancel/source-first, result-first and actual close-incomplete before and after diagnostic terminal, exact charge checked terminal permit then settlement; both registry leases and Resource known charge zero. Synthetic Core adapter is not concrete physical fence proof; actual Native retained read fixture separately qualifies local physical owner path only.

## Rev247 exact paired diagnostic comparison gate
**REQ-E3EEFE95A2B20E35B14C-R247-01.** Existing explicitly selected diagnostic fixture can admit one ordered pair of exact immutable point roles using the actual original adopted database lease and its existing counted child gate. Both independently admitted original attempt grants carry distinct non-reusable original lineages, not duplicated slots. Before registration require same store, source/base/extent labels, exact immutable object, canonical key bytes and ordered projection; strictly ordered distinct left/right commit. Charge complete compared input extent and work before checking metadata; independent owner checks actual canonical semantics, descriptor equality and current policy per role. Failure to register second known pre-dispatch role settles the first original charge and child; no partial pair. Successful pair marks both exact child IDs and admits only one final diagnostic comparison gate, not sequential point releases or a data result. Current actual source authority, dual physical retention/typed proof and production historical comparison remain held.
**TEST-E3EEFE95A2B20E35B14C-R247-01 (Pass, selected actual Core/Registry synthetic host).** Existing adopted host test expands ordered exact same archive/extent point preflight, wrong order/key/extent refusal, independently retained role charges, right policy revoke, left source invalidation, right cancel, transfer-first and actual close-first. Both retention permits separately settle, close remains incomplete while either counted child remains, original known Resource and Registry counts zero. Actual typed comparison is Query's separate scratch proof, physical retained Native source authority not claimed here.

## Rev248 exact known paired diagnostic refusal
**REQ-E3EEFE95A2B20E35B14C-R248-01.** A paired diagnostic fixture under the existing original Core/Registry host may explicitly refuse a comparison before one or both prepared candidates exist, but only with exact original role registrations and independently known local/provider disposition. Original prepared candidate must be consumed if present; absence of candidate is accepted only for actual Registered/Attempted phase. A still-enrolled retained charge must remain exact and held until its checked terminal release. No new positive result; ordinary provider retirement cannot clear unknown obligations. Independently verified actual Native retained read ownership belongs to separate composed host evidence; no production historical source/compare proof.
**TEST-E3EEFE95A2B20E35B14C-R248-01 (Pass, selected actual adopted Core/Registry synthetic host).** Existing real original host test covers first role prepared and second current policy revoked before prepare, rejected second candidate disposed, both source/provider local obligations known and both exact retained charges, atomic Refused and independent terminal releases; both roles never started known refusal also settles original charges. Earlier real gate/retention close and race controls retained. Actual Native dual physical owner qualification remains separate.

## Rev249 selected comparison entitlement gate provenance
The selected default-off comparison fixture can enroll exactly one original derived-disclosure slot before either paired attempt. The slot binds the exact original gate and ordered distinct child identities; neither the slot nor its terminal marker is a Security entitlement, physical pin proof, ordinary result, or authorization to release arbitrary data. Security separately owns independent explicit comparison disclosure rights and original owner rechecks. Query owns privately charged typed comparison custody and must use the exact Security-owned slot and original static selected host, never substitute an ordinary diagnostic disposition. Both current original source roles and separately enrolled slot revocation compete under one original Core mutex. A legacy pair finish cannot bypass enrolled slot; revoked source/slot, cancellation or close first refuses the known pair, disposes candidate accounting outside the gate, and preserves both original retention work obligations until checked terminal release. Foreign/missing/premature/unknown custody remains fail-closed. The marker is move-only, private construction, references the exact slot; it contains no comparison bit or bytes. No Core→Security dependency, public historical result API or production authority added. Production static owner registration and independent semantic source retention remain NotRun.

## Rev250 same-root D1C open local exclusion and selected point terminal
**REQ-E3EEFE95A2B20E35B14C-R250-01.** Selected mode3 open must claim its exact logical StoreID under original counted Registry pending lease before any adapter initialization; no copied identity or raw path authority. Same StoreID already pending/adopted/retired with unresolved ownership in same root refuses and cleans only the known not-initialized new lease. Previous instance identity and lease ordinal never reused. Distinct roots are not proof of independent or excluded physical writers; actual qualified provider must still prove serving fence and recovery. No same-store archive promotion, new-store branch or import admitted.
**TEST-E3EEFE95A2B20E35B14C-R250-01 (Pass, local selected owner).** Actual original database open, duplicate during Ready and incomplete close both refuse before adapter initialize (owner invocation counter unchanged); known original close allows fresh nonreused incarnation and stale handle remains refused. No external source writer transfer proof. Single retained fixture tests additionally verify exact slot terminal marker, source invalidation, revoke and cancellation, transfer-first and checked original retention settlement.

## Rev252 explicit selected checkpoint-only B1 registration
Existing adopted D1C fixture can register explicit HistoryFixtureB1Point through the distinct B1 method, retaining exact same original owner and Resource ceiling. Raw H1 entry remains strict and paired H1 comparison cannot accept checkpoint-only B1; no production detached source claim. See lifecycle.contract.md for exact source kind gate and acceptance. Existing durable writer and restore mode remain unadmitted.

## Rev253 selected local original-source retirement
**REQ-E3EEFE95A2B20E35B14C-R253-01.** Under relocation-authority-fixture only, close_for_relocation_fixture compares the original rooted DurableIdentity, exact StoreID, provider qualification and complete typed adjacent FrozenSource→NoWriter plan. It takes the existing close gate, permanently fences this Registry claim, notifies original provider, refuses while any child custody remains (including unresolved effects), checks original provider retirement and then settles the exact original Registry grant. Ordinary close after marker creation follows the same strict selected retirement; it cannot undo the exclusion. A different operation, wrong store/identity/phase or closed source request refuses; duplicate ordinary reopen cannot invoke adapter. This selected close is not physical sealed-cut verification, independent permanent source exclusion, persisted NoWriter, target authority or promotion.
**TEST-E3EEFE95A2B20E35B14C-R253-01 (Pass, local selected fixture).** selected_old_source_retirement_keeps_counted_local_exclusion: wrong StoreID refuses without closing; actual adopted original lease fences live effects; unequal operation refuses after selection; incomplete provider retirement prevents close; known owner drain permits close but duplicate ordinary open refuses before initialization; unknown original reservation remains counted and ordinary close cannot bypass it. Existing unmarked close and same-root reopening regressions pass. External rollback-resistant authority, physical recapture and target assignment remain NotRun.

## Rev254 selected private staging owner retirement
**REQ-E3EEFE95A2B20E35B14C-R254-01.** The explicitly selected write_private_staging_fixture operation uses the existing actual D1C owner dispatch and static instance, original Resource grant, exact scoped borrowed OriginalOperation and original counted child. Before dispatch, after all existing validation and exact active child creation, it arms the sole exact child under Core gate. Only an original owner-reported matching DecidedUnpublished (same actual borrowed attempt identity, phase, child and dispatch) creates non-Clone, non-forgeable, original-database-borrowed PrivateStagingInspection carrying the complete original operation borrow and actual unresolved child. No data/result/receipt is returned. Unknown/unmatched/other disposition creates no witness, and selected armed custody fences reuse; unexpected Completed is not reinterpreted as a disposition or allowed to release a selected claim. Known exact refusal before arming does not change ordinary admission. A witness may request actual original provider close_admission and retire, after exclusive selected cleanup ownership and original child validation. Only exact matching positive owner drain changes local observation to OwnerDrainedClaimHeld; repeated original success is a local prior observation, never proof of independent source freshness. Ordinary close refuses while selected quarantine is present. Registry claim and unresolved original child remain counted even after known physical owner retirement; no child/lease settlement, no new writer, no import receipt, no current externally qualified physical proof, no resolution by assumption. Dropping witness cannot release custody; dropping DB with unresolved child fences original Resource ledger.
**TEST-E3EEFE95A2B20E35B14C-R254-01 (Pass, local selected fixture).** selected_private_staging_owner_drain_retains_original_child_and_claim: wrong original store leaves Ready; exact actual owner DecidedUnpublished can retain original operation witness; incomplete retire refuses; exact owner drain confirms local provider retirement while original claim/debt remain; ordinary close/readmission/new dispatch refuse before owner initialization, dropped witness retains custody. Unknown, stale owner dispatch and unexpected Completed return no selected witness. Private witness construction compile-negative. Physical Native inspection, independent held-target replay, next writer admission, external authority and production qualification are separately owned; no production qualification asserted.

## Rev255 exact selected private staging owner consume/drain bridge
**REQ-E3EEFE95A2B20E35B14C-R255-01.** The existing default-off private-staging-retirement-fixture selected inspection now requires distinct PrivateStagingRetirementPort, not ordinary DurableEnginePort retire. Core creates private exact borrowed PrivateStagingCleanupPermit after original selected child and current exclusive cleanup gate match. Permit binds exact original rooted identity, full original borrowed operation/scope, actual original child sequence, and exact fresh cleanup Resource attempt lineage (split from same original ledger, within original ceiling). It exposes current selected cleanup predicate, exact lineage and original cleanup identity only; never write/resolve permission. The exact static owner reports PrivateStagingDrainObservation bound to that exact permit; positive requires actual independent checked native owner disposal and original physical prefix proof, not an inert label or generic ordinary callback. A false observation means known pre-effect incomplete only. Original checked cleanup grant settlement and match of borrowed permit/current gate are required before positive local drain. Any callback error, mismatched observation or backing settlement failure latches original private retirement unresolved and blocks repeat cleanup; known pre-effect incomplete alone may retry. Positive repeat is prior exact local observation, not current external authority. Original child remains Unresolved and the Registry claim remains adopted, no ordinary close, receipt/result, replay authority or new writer.
**TEST-E3EEFE95A2B20E35B14C-R255-01 (Pass, local Core fixture).** selected_private_staging_owner_drain_retains_original_child_and_claim: complete original operation and selected current cleanup permit, fresh exact cleanup grant lineage, foreign ledger nonmutation, exact pre-effect incomplete→positive, prior observation without callback replay, uncertain selected callback blocks all retries even after apparent owner repair; caller cannot construct permit or substitute ordinary trait, original unresolved child and adopted Registry claim never settle. Actual Native checked physical drain and independent physical reopen are separately linked owner evidence; no production authority/ordinary writer.

## Rev256 exact selected one-use post-drain diagnostic continuation review
**REQ-E3EEFE95A2B20E35B14C-R256-01.** The existing default-off selected private staging inspection may request exactly one diagnostic continuation review only after actual original provider drain. The original static PrivateContinuationReviewPort receives an opaque exact borrowed PrivateContinuationReviewPermit, original instance token and concrete typed evidence; Core cannot certify caller labels, copied bytes or generic plan alone. Permit binds actual original rooted identity, complete original operation and exact sole unresolved child, plus independently admitted fresh Resource attempt lineage within the original ledger/ceiling. The static reviewed owner must independently verify retained current actual physical source/target evidence, exact original drain and typed replay/plan under actual read-only lock; no writer activation or mutation. Positive observation references that exact borrowed permit, current gate matches, and the original cleanup grant settles; only inert ReviewedClaimHeld returns, representing previous verified review under held owner custody, never present independent authority, operation receipt, provider materialization, resolved child, target writer, or claim release. Failure after entry permanently holds the original review; no retry or ordinary effect. Wrong ledger or pre-drain refusal makes no callback or irreversible review selection. Any future writer/target admission requires separately qualified independent current owner authority and full original unknown outcome resolution.
**TEST-E3EEFE95A2B20E35B14C-R256-01 (Pass, local Core fixture).** selected_private_staging_owner_drain_retains_original_child_and_claim: review before actual provider drain and after uncertain retirement refuse without owner callback; independent foreign ledger refuses; exact original selected positive review at most once, failed review permanently held without callback replay; original unresolved child and adopted Registry claim remain held on all paths, no ordinary close/reopen/row dispatch. Private permit construction compile-negative. Actual retained shared physical target/typed replay integration separately recorded; external writer/production qualification NotRun.

## Rev257 exact original private-stage terminal observation
**REQ-E3EEFE95A2B20E35B14C-R257-01.** The existing selected private staging witness may observe one exact ResolvePrivateStage diagnostic only after actual ProviderDrained and successful separate ReviewedClaimHeld. It passes an opaque PrivateStageResolutionPermit to the original statically bound PrivateStageResolutionPort, with actual original rooted DurableIdentity, full original scoped operation, exact sole unresolved child and independently split same-ledger Resource lineage/ceiling. The selected owner must independently read actual complete current physical target retained under read-only custody and verify typed original terminal against the original operation roster and exact genesis/target identity. from_owner_commit compares the full independently observed OriginalOperation with the exact original permit (including key bytes and digest), and carries nonzero actual transaction/object/commit position/physical WAL writer and object plus nonzero actual terminal ordinal. Raw coordinates alone are inert; only a matching exact permit, current selected gate, independent typed replay and checked cleanup grant settlement produce nonforgeable opaque PrivateStageResolution with diagnostic private commit coordinates. Explicit Absent, Incomplete, Conflicting and Unknown are distinct negative diagnostics; absence requires complete independently verified coverage and no inferred absence from incomplete evidence. Wrong operation/coordinate/permit, callback error, grant failure and any negative status permanently hold the selected original observation; no repeat callback. Neither a private committed physical decision nor negative diagnostic is ordinary Completed, receipt, public outcome, fresh private writer, original child settlement or Registry release. A separately approved exact private-stage settlement and handoff contract must independently qualify current policy/target scope, original exact outcome, no pending effects, original provider and Resource custody, claim-preserving atomic Registry/Core transition and independent nonoverlapping successor owner before any subsequent mutation.
**TEST-E3EEFE95A2B20E35B14C-R257-01 (Pass, local Core fixture).** selected_private_staging_owner_drain_retains_original_child_and_claim: positive actual selected owner diagnostic exact original physical coordinates; explicit absent/incomplete/conflicting/unknown retain unresolved; wrong independently observed original key and zero commit position or terminal ordinal refuse; pre-review and after uncertain review/retirement refuse without callback, foreign ledger nonmutation; every selected observation at most once; original child/claim held, ordinary writer/close/reopen denied; opaque result and permit construction compile-negative. Actual Native/Transaction linked current original terminal verification separately recorded. Production settlement/transfer not qualified.

## Rev257 approved private-only settlement/handoff responsibility (design only)
**REQ-E3EEFE95A2B20E35B14C-R257-SETTLE-01.** The approved Doc79 R257 SETTLE-01 through SETTLE-06 refine the selected new-store private original-child boundary; runtime NotRun. PrivateCommitObserved is an inert input only. A distinct selected settlement operation must bind exact original rooted DurableIdentity, adopted private lease ordinal/binding, original sole unresolved child, full typed OriginalOperation including scope revision, exact current original physical terminal/replay and target private import identity, independently authorized current target scope and immutable roster, complete original effect/dependency disposal and separately reviewed successor. Original gate permanently ordinary-fenced; no generic resolve/close or ordinary Completed. A dedicated local child-settlement observation may record known private terminal and exact original once-only Resource disposal without publication. Original child is not removed on diagnostic replay or before positive owner/accounting evidence. Preserve old gate and exact original outcome/disposal provenance after settlement. Unknown effect or incomplete disposal stays quarantined; no inferred abort. New private successor session is separate identity, owner and exact credential, only after Registry atomic claim transfer and independently qualified exclusive physical reacquisition/current revalidation. No positive selected successor dispatch or visibility from this design; ordinary API and production qualification unchanged.
**TEST-E3EEFE95A2B20E35B14C-R257-SETTLE-01 (NotRun; proposed runtime acceptance).** Applicable Doc79 TEST-2D0056164B90146D16DB-R257-SETTLE-01 through -05 controls; verify exact positive owner evidence, foreign/stale/conflicting/incomplete and unknown refusal, uninterrupted ordinary exclusion and no public receipt, with every claimed cleanup and local handoff checked independently. Existing Rev257 runtime remains unchanged; no production or successor writer qualification inferred.

## Revision 258 — selected private settlement

The selected private settlement path independently invokes static owner preflight before S1, then exact owner dependency disposal, then separately current authorization recheck before S4. It precharges immutable full record copies and exact disposal escrows; verifies actual child and lease checked receipts, permanently excludes original ordinary gate and returns only inert successor ordinal. Pending successor physical writer admission S5 remains unavailable. Same-original rooted lookup requires full exact record, no effect replay.

Traceability: Doc79 SETTLE-01–06; selected local execution evidence separately recorded, production and S5 NotRun.

## Revision 259 — selected nonserving successor custody

The explicit S4-for-successor path preserves the actual move-only rooted S4 handoff; ordinary selected S4 remains diagnostic and lost-reply readback cannot reconstruct admission. Selected qualification requires exact old root, same original Core settled record, independently reviewed distinct fresh active owner, exact complete plan and next target operation, fresh same-ledger counted private child. A static successor must consume actual exclusive physical custody and independently verify current policy and typed replay/intent, return its exact move-only custody, then recheck before local nonserving qualification. Failed selected attempt retains fresh counted private child and quarantined Registry claim; dropping qualified custody fences unresolved resources and cannot infer success. No real writer/StageNext, ordinary discovery, public receipt or production promotion.

Traceability: Doc79 SETTLE-02/04/05/06 and SETTLE-04 future admission acceptance. Scoped fixture custody evidence separately recorded; actual private write/StageNext, production and publication NotRun.

## Rev259 approved actual private successor dispatch — design only

**REQ-E3EEFE95A2B20E35B14C-R259-CONT-01.** The future selected Core private continuation MUST bind the genuine newly minted opaque Registry qualified-private claim to the exact rooted original S4 settlement/basis, fresh nonreused successor lease and runtime incarnation/provider qualification, exact fresh independently precharged child/Resource lineage and complete independently retained current plan/first new target OriginalOperation including separate scope revision. R259 nonserving custody and diagnostic S4 query cannot construct a serving claim. Keep old Core gate and ordinary open/write/resolve/close permanently fenced. The exact one-use private dispatch permit marks selected DispatchPending before any possible physical byte, with static owner independently retaining actual Native/Platform exclusive custody and current separate Security dispatch proof. All physical/semantic/arbitration owner work and fallible accounting outside Core/Registry gates; no callbacks, allocation, destruction or nested gates. Never substitute same numeric generation or generic owner assertion for the actual rooted claim.

**REQ-E3EEFE95A2B20E35B14C-R259-CONT-02.** Require exact independently checked actual private effect and typed terminal on the same selected original next operation, keeping result nonpublic and ordinary Completed unavailable. Unknown effect/replay/accounting or lost reply retains exact fresh child/claim and original next operation/dispatch identity; no ordinary Ready, repeated callback, new operation, inferred abort or release. Later stage or publication has independent authorization and exact current evidence. Core does not issue physical or semantic proof.

**TEST-E3EEFE95A2B20E35B14C-R259-CONT-01 (NotRun).** Actual fresh opaque selected claim/child and exact private DispatchPending, foreign/stale old token/plan/policy and double selection refused, actual private-only known terminal and uncertain original effect preserve correct counted child/claim without ordinary admission. Traceability: [Doc79](../../../docs/implementation/79-d1c-restore-and-promotion.md) REQ-2D0056164B90146D16DB-R259-CONT-02/04/06/07; TEST-2D0056164B90146D16DB-R259-CONT-02/04/05.

## Revision 260 — selected exact private dispatch

S5 selected dispatch cell retains actual opaque qualified Registry claim and exact charged next operation preimage, never reconstructs from S4 ordinal. Before actual dispatch, compare complete rooted original Core/Registry record and successor, exact first operation, same original scope, fresh independent Resource attempt lineage; static successor may prepare actual provider-only writable custody without append, then irrevocably selects DispatchPending before any byte and independently current dispatch rights/actual effect. Accept only actual independently verified same original next operation and typed row terminal with checked F+1, original pair and exact ordinal+effect count+2; no arbitrary allocation ObjectID. Known NoSubmission distinct, any uncertain preparation/possible append/accounting recheck/selected failure retains exact fresh child, claim, owner custody and no retry. Positive private known commit only after actual owner proof and checked attempt/comparison disposal, no ordinary Completed/public receipt, Model serving installation or following-stage admission.

Traceability: Doc79 CONT-02/05/06/07. Selected fixture evidence separately recorded; production, serving Model adoption, subsequent stages and PublishImport NotRun.

## Revision 261 — exact post-row recovery and owner retirement

Exact known committed row terminal, same rooted original and fresh owner, full original S4/next operation basis and independent fresh poststage lineage select one-use Recovery on genuine actual qualified row custody. Static owner supplies actual complete independently verified Catalog and Model state reconstructed from actual confirmed physical image under retained exclusive owner, rechecks current separate authorization and retains actual recovered product even after uncertain recheck. No reappend or ordinary permit. Distinct Retirement requires same actual recovered logical and physical custody; checked disposal consumes both original owners before exact fresh row child and row lease escrow settlement. Caller cannot substitute old create escrow or synthetic Model, any unknown retains original current claim/child/debt, nonserving StoreID remains held after checked retirement without unplanned next owner. No public receipt or next stage.

Traceability: Doc79 CONT-06/07; actual selected local owner recovery/disposition evidence separately recorded, new next-operation owner and production/publication NotRun.

### Rev262 exact post-retirement whole-plan disposition (selected local fixture)

**REQ-R262-PRIVATE-PLAN-DISPOSITION-01.** Default-off `private-staging-plan-disposition-fixture` extends the exact preceding private row recovery selector only through existing Core → Registry dependency. The actual original `RowRetiredClaimHeld` record, unchanged rooted binding/StoreID, completed original child and lease disposal receipts, exact prior operation and retained full approved basis/record MUST be checked before a distinct nonreused charged review attempt is selected. Current owner MUST independently re-observe complete real physical bytes, complete exact typed replay and immutable full reviewed plan, and revalidate current independent disposition policy. Complete and remaining are separate nonserving terminal review dispositions; counts do not themselves prove coverage. Remaining MUST preserve the exact independently derived first unsubmitted scoped operation's full canonical identity in a charged original lineage buffer, never a hash-only substitute or newly generated request. No ordinary vacancy, serving lease, receipt, publication, new writer, second append or external authority is created. Unknown selected review or final recheck failure remains sticky and holds original claim and unresolved debt; stale binding, foreign attempt, prior operation reuse, duplicate selection and differing exact record MUST refuse. Actual subsequent-stage custody/publication requires distinct approved and qualified owner transition; no automatic activation. Verification requires actual independent linked fixture and strict selected/ordinary tests; source evidence only, no production claim.

**INV-R262-PRIVATE-PLAN-DISPOSITION-02.** This cell has exactly one genuine admitted and retired row; a committed roster count other than one MUST refuse even before a positive disposition. Future multiple-committed-stage support requires individually checked prior owner transition evidence.

### Rev263 actual next private owner admission (selected local fixture)

**REQ-R263-PRIVATE-NEXT-OWNER-01.** Separate default-off `private-staging-next-owner-fixture` extends exact prior plan disposition only via existing Core → Registry dependency. Fresh static reviewed adapter binding MUST have strictly greater generation and distinct runtime owner/lease sequence, while same original StoreID and scope stay continuously held. Original S4/create and first-row disposition, immutable reviewed full plan and exact previously selected first unsubmitted operation record remain unchanged. Exact old PlanRemainingHeld one committed stage and nonempty suffix, exact original typed terminal and full record, genuine current separately reviewed active binding, distinct grant root, separately charged lease and child MUST be checked before one gate changes the existing counted nonserving slot to fresh pending-private owner. Prior lease identities are never reused; ordinary store claim remains unavailable. Actual static owner MUST independently retain and recheck exact physical current read custody, current independent authorization and original full semantic roster, exact new next-only intent; no append or writer capability. Typed actual custody is moved only after exact current permit and observed next identity validation; produced custody and exact new child/lease remain held when any later result is unknown. Stale, foreign, complete, duplicate, changed record or operation, revoked current proof cannot yield new positive qualification. No public receipt, ordinary open, second stage execution, or production authority. Separate future dispatch and subsequent-stage owner recovery/retirement require independently qualified owner interfaces. Tests cover actual linked remaining and hostile controls; source evidence only, not production validation.

### Rev264 exact distinct next private dispatch (selected local fixture)

**REQ-R264-PRIVATE-NEXT-DISPATCH-01.** Separate default-off `private-staging-next-dispatch-fixture` extends exact qualified next-owner selector on existing Core → Registry dependency. Exact fresh selected owner/child/lease, previous retired row and original create identities, immutable retained full S4/plan and exact independently reviewed first unsubmitted operation record MUST match before any selected preparation. Distinct fresh one-use Resource dispatch lineage MUST enter DispatchPrepared before owner preparation; checked current provider-only custody and independent current authorization MUST precede DispatchPending and actual side effect. Actual typed owner MUST verify exact same physical WAL writer/object and original complete current prefix, append only approved next canonical extent, checked independent same-FD barrier and actual distinct readback/typed replay, separate current final authorization. Next transaction must differ from both original create and previous committed row transaction; position previous+1, terminal ordinal previous+positive effect count+2, checked arithmetic and unchanged pair. Known private committed vs independently proven NoSubmission are distinct; neither grants ordinary serving, new dispatch, public receipt or recovered Model ownership. Any selected unknown or current policy/record/physical failure remains sticky and preserves exact fresh counted lease, child and actual owner custody. No retry/new operation or inferred abort; only exact original effect resolution may proceed under a separately approved future lifecycle. Verification uses real linked fixture and strict selected/ordinary tests, no production qualification.
