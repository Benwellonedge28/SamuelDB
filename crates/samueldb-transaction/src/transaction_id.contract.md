---
document_id: "SDB-DOC-621249C556A99A10C2F4"
title: "Rust contract: crates/samueldb-transaction/src/transaction_id.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-transaction/src/transaction_id.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/transaction_id.contract.md"
implementation_path: "crates/samueldb-transaction/src/transaction_id.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-621249C556A99A10C2F4-813FFB0E44","REQ-621249C556A99A10C2F4-6D2BA34116","REQ-621249C556A99A10C2F4-R150-01","REQ-621249C556A99A10C2F4-R150-02","REQ-621249C556A99A10C2F4-R158-01","REQ-621249C556A99A10C2F4-R159-01","REQ-621249C556A99A10C2F4-R160-01","REQ-621249C556A99A10C2F4-R224-01"]
test_ids: ["TEST-621249C556A99A10C2F4-A2E94225D0","TEST-621249C556A99A10C2F4-8B424E012D","TEST-621249C556A99A10C2F4-FCECD3959D","TEST-621249C556A99A10C2F4-R150-01","TEST-621249C556A99A10C2F4-R150-02","TEST-621249C556A99A10C2F4-R158-01","TEST-621249C556A99A10C2F4-R159-01","TEST-621249C556A99A10C2F4-R160-01","TEST-621249C556A99A10C2F4-R224-01"]
referenced_requirement_ids: ["F04","F06","F11","F13","F67","P099"]
prior_document_sha256: "5696c28cfc22f52defe119e4c29f1f4e24db24ecd77aca61b2b70b2bed209649"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f6132744d7110e90c8df97fa244d5ebed8924e8602b0841f2bfeb009c521b16e"
paired_requirement_tests: [{"requirement":"REQ-621249C556A99A10C2F4-R150-01","test":"TEST-621249C556A99A10C2F4-R150-01","status":"NotRun"},{"requirement":"REQ-621249C556A99A10C2F4-R150-02","test":"TEST-621249C556A99A10C2F4-R150-02","status":"NotRun"},{"requirement":"REQ-621249C556A99A10C2F4-R158-01","test":"TEST-621249C556A99A10C2F4-R158-01","status":"NotRun"},{"requirement":"REQ-621249C556A99A10C2F4-R159-01","test":"TEST-621249C556A99A10C2F4-R159-01","status":"NotRun"},{"requirement":"REQ-621249C556A99A10C2F4-R160-01","test":"TEST-621249C556A99A10C2F4-R160-01","status":"NotRun"},{"requirement":"REQ-621249C556A99A10C2F4-R224-01","test":"TEST-621249C556A99A10C2F4-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-transaction/src/transaction_id.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/transaction_id.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F04](../../../docs/implementation/features/F04.md), [F11](../../../docs/implementation/features/F11.md), [F13](../../../docs/implementation/features/F13.md), [F67](../../../docs/implementation/features/F67.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed raw identity plus authority scope → stable scoped identifier or lookup

This file operates inside the transaction boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate domain/length/canonical encoding and keep store incarnation separate; never derive authority from external name

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidIdentity, ScopedNotFound or Denied

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Same raw bytes from wrong namespace cannot validate as target ID
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Transaction ownership, identities and staged resource lifetimes (R081)

Treat transaction identifier, operation retry key and decision coordinate as distinct domains. A string that can decode in two domains cannot be used interchangeably. Qualification must include exact store scope/incarnation from authoritative context before lookup; a same-valued identifier after reopen or in a different tenant must not resolve a prior transaction by spelling.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-035](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-035), [M14-058](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-058).

Retain original operation identity, transaction identity and physical append coordinates as separate types. A restarted request cannot derive earlier authority from the same counter in a new writer incarnation; resolve with original admitted scope and evidence. Reject same numeric coordinate from another lineage before interpreting its payload.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: transaction owner or verified persisted retry evidence under D1C. Output: distinct typed transaction, operation and WAL position references with explicit scopes. Check counter exhaustion before allocation and include current incarnation qualification before accepting any local handle. Take two fresh G1-V instances that both allocate their first transaction; handles cannot cross even if test counters are equal, and no identity implies a cryptographic principal.

## Paired interface R090 · F06

[Integration rule F06](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f06) · [Counterpart](../../../crates/samueldb-transaction/src/state.contract.md).

F06 producer for transaction/src/state: mint a typed operation owner/incarnation identity scoped to lifecycle and separate decision/wire IDs. Check counter bounds and do not wrap into an existing key. Fixture after closing incarnation I and creating J, apparent equal counter n cannot become an identity comparison success or recover an older operation.

## Implementation acceptance R096-ROOT-12

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C12. Use isolated fixture instances A and B whose first returned handle each has ordinal 1. Clone only public label/counter into a proposed event for B while retaining A incarnation, require refusal before accessing its mutable state. Independent A event resolves exact identity normally. Apply counter exhaustion under one fixture so allocation refuses without wrapping onto an unrelated existing outcome.

## End-to-end schedule R101-T03-2

[Implementation schedule T03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t03) · [Step 1](../../../crates/samueldb-core/src/database_id.contract.md#end-to-end-schedule-r101-t03-1) · [Step 3](../../../crates/samueldb-transaction/src/job_receipts.contract.md#end-to-end-schedule-r101-t03-3). Documentary acceptance only; not executed.

T03 · Step 2 of 3. Resolve X only with exact store/scope/incarnation and canonical intent evidence. Fail an authenticated retry for store B carrying A's issued proof; no lookup or disclosure of A's result follows. Control is a retry to A whose current authority and original intent both match.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Bind exact request authority and canonical intent for R101-T03. Save the scoped original identity alongside independently counted lookup/publication observations for each store. Exact authorized retry of A reaches A's original decision; equal X in B reaches no A record. Case fails if either ordinary ID comparison or a store-less deduplication shortcut causes shared result evidence.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Before intent admission, validate the typed raw identity, canonical operation encoding and exact store/scope/incarnation from their owners. Pass only the verified scoped reference to the lookup/transaction owner; user labels or equal submitted bytes in another store confer no lookup access. Refuse malformed, foreign or stale identity without exposing original receipt state.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Validated exact scope and canonical identity may reach the original lookup owner. Equal labels across stores or a malformed/wrong incarnation proof result in typed refusal without discovering another scope's result. Release only attempt-local checks. A later attempt must prove current authority and the same intent to resolve the original; a new label is never a remedy for unknown prior effect.

## Master clause reconciliation R117 M14-035

[Pinned master clause M14-035](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L742-L742) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-035). Reviewed-partial; design only, runtime NotRun.

For WAL-facing intent keep typed logical transaction identity stable across verified retry, and separate it from physical ordering and writer epoch. Only authorized source scope can bind this identity to decisions; two stores may reuse external labels without sharing lookup or append authority. G1-V identity conveys no durable receipt.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

G1-V needs private scoped attempt identity, while persistent exact idempotent replay is a later qualified D1C or named-profile claim. Prove same external label at two store identities cannot reuse or disclose receipts. Unproved foreign-scope refusal or unstable confirmed original identity blocks only the affected advertised scope; no automatic retry as new intent.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use approved foundational authority, error handling and canonical intent carried through the existing named boundary. Do not introduce a reverse edge from transaction to protocol/client or a concrete storage identity API solely to reuse their labels. Compare store, writer and local attempt scopes independently; malformed or foreign reference must not reach authoritative lookup.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-TXN-SCOPE-HANDOVER: Create two reads at the same epoch and frontier and mint a continuation under the first only. Present it under the second in LV6 and compare its rejection with first-owner success. Record identity scope and the comparator's unchanged invocation count on wrong-owner rejection; matching visibility coordinates are insufficient.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L27: Transaction ownership, identities and staged resource lifetimes (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-621249C556A99A10C2F4-813FFB0E44 | 12 | requirement_group |
| REQ-621249C556A99A10C2F4-6D2BA34116 | 17 | requirement_group |
| TEST-621249C556A99A10C2F4-A2E94225D0 | 22 | evidence_group |
| TEST-621249C556A99A10C2F4-8B424E012D | 61 | evidence_group |
| TEST-621249C556A99A10C2F4-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Owns construction/validation of transaction-scope identifiers, distinct from operation replay key, WAL position, database identity and actor. Accepts checked current incarnation/owner authority and emits scoped identifier/lookup input.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [retry.contract.md](retry.contract.md) · [state.contract.md](state.contract.md) · [identity.contract.md](../../samueldb-core/src/identity.contract.md).

### Normative behaviour and paired verification

**REQ-621249C556A99A10C2F4-R150-01.** MUST validate typed scope/kind/incarnation and bounded canonical representation before lookup, mutation or cursor use; counters cannot wrap or be reused inside comparable scope. Equal raw labels from independent instances are not authority.

**TEST-621249C556A99A10C2F4-R150-01 (NotRun; verifies REQ-621249C556A99A10C2F4-R150-01).** Open independent volatile A and B at genesis, both first transaction labels 1; present A transaction/cursor under B with same apparent frontier/epoch. Refuse before protected lookup and keep B grants unchanged. Inject counter exhaustion at maximum representable ordinal; refuse rather than mint recurring ordinal.

**REQ-621249C556A99A10C2F4-R150-02.** MUST keep local transaction incarnation separate from durable original effect identity and receipt lookup coordinates. D1C exact original replay uses authorized scope/operation/window/digest; a later local handle or equal wire delivery ID cannot substitute. G1-V exports no durable original receipt identity.

**TEST-621249C556A99A10C2F4-R150-02 (NotRun; verifies REQ-621249C556A99A10C2F4-R150-02).** D1C after close/reopen present replay reference for original scope and matching digest under authorized lookup; only original terminal proof may resolve. Foreign tenant using same key refuses without receipt discovery; G1-V process-local ID from retired instance cannot resolve persisted status.

### Applicability and open decisions

Does not mint principal or database IDs, persistent wire IDs or receipt; core and versioned formats own their domains.

**Open before D4:** Actual representation limits, source generation mechanism and nonforgeable Rust interface still require review and negative tests.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

Selected G1-V transaction logical ID is private (database incarnation, kind Read/Write, checked nonreused local u64 ordinal from transaction owner). It is not provider WriterId, PinId, root ID, operation replay key or authority proof; transaction owner binds logical ID to exact provider owner token on admission and scope context. Counter allocation/check and binding use admitted same-incarnation owner state/gate, without a second manager lock or independently admitting writer. Reject wrap before minting an ID, and a burned failed allocation is never reused. Public wrappers expose no raw-ID constructor, Copy/Clone/deserialize or historical lookup. Equal ordinals across distinct kinds/incarnations do not authorize access; typed metadata observation is separate. No durable serialization of this ID in G1-V.

Controlling design references: [manager.contract.md](manager.contract.md) · [state.contract.md](state.contract.md) · [database_id.contract.md](../../samueldb-core/src/database_id.contract.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-621249C556A99A10C2F4-R158-01.** Transaction logical ID MUST bind exact admitted incarnation/kind/checked nonreused ordinal to corresponding provider token without treating WriterId, PinId or display labels as logical authority.

**TEST-621249C556A99A10C2F4-R158-01 (NotRun; verifies REQ-621249C556A99A10C2F4-R158-01).** NotRun: bind Read and Write local ordinal labels in fresh A, then try A write logical ID with B provider writer token and same numeric label; Denied before lookup/mutation. Exhaust logical counter before mint; no active transaction created, existing scoped owner unchanged.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Local transaction ID mistaken for durable Resolve key.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-621249C556A99A10C2F4-R159-01.** D1C MUST bind exact durable original scope/window/kind/digest independently of local handle generation and physical positions. A reused display ID or new owner generation MUST NOT substitute.

**TEST-621249C556A99A10C2F4-R159-01 (NotRun; verifies REQ-621249C556A99A10C2F4-R159-01).** NotRun: Restore with same numeric local ID under new writer generation; same original qualified scope resolves, substituted local ID fails before disclosure.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Identity partitions new allocation proof from TxID and media location. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-621249C556A99A10C2F4-R160-01.** Mode3 owner MUST distinguish local TxID, existing qualified operation replay key/digest, object ID chosen from checked nonzero big-endian H, and physical reservation locator. A fresh local counter or equal numeric label cannot allocate, resolve or substitute a target; no wrap/rewind.

**TEST-621249C556A99A10C2F4-R160-01 (NotRun; verifies REQ-621249C556A99A10C2F4-R160-01).** NotRun: After qualified ID2, restart with same displayed TxID number or another StoreID; reject use as recovery authority. At maximal H, no append or issue despite valid local TxID.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev224 — D1C-ID1 transaction replay and stage prerequisite

**REQ-621249C556A99A10C2F4-R224-01.** Distinct inert ReplayTxId with nonzero validated opaque bytes, no current writer or allocation identity; original scoped key/digest and reservation locator remain independently checked.

**TEST-621249C556A99A10C2F4-R224-01 (verifies REQ-621249C556A99A10C2F4-R224-01).** Exact replay binding duplicate TxID/target/key refused, next allocation via Catalog checked distinct H, no live handle issuance. Exact local scoped evidence recorded separately; whole-provider and production qualification remain NotRun.
