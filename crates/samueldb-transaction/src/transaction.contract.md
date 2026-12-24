---
document_id: "SDB-DOC-A7849A04DE14814CBD84"
title: "Rust contract: crates/samueldb-transaction/src/transaction.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 34
package_revision: 232
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-transaction/src/transaction.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/transaction.contract.md"
implementation_path: "crates/samueldb-transaction/src/transaction.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A7849A04DE14814CBD84-813FFB0E44","REQ-A7849A04DE14814CBD84-6D2BA34116","REQ-A7849A04DE14814CBD84-R150-01","REQ-A7849A04DE14814CBD84-R150-02","REQ-A7849A04DE14814CBD84-R155-01","REQ-A7849A04DE14814CBD84-R156-01","REQ-A7849A04DE14814CBD84-R157-01","REQ-A7849A04DE14814CBD84-R159-01","REQ-A7849A04DE14814CBD84-R160-01","REQ-A7849A04DE14814CBD84-R160-02","REQ-A7849A04DE14814CBD84-R161-01","REQ-A7849A04DE14814CBD84-R164-01","REQ-A7849A04DE14814CBD84-R166-01","REQ-A7849A04DE14814CBD84-R167-01","REQ-A7849A04DE14814CBD84-R168-01","REQ-A7849A04DE14814CBD84-R169-01","REQ-A7849A04DE14814CBD84-R170-01","REQ-A7849A04DE14814CBD84-R171-01","REQ-A7849A04DE14814CBD84-R171-02","REQ-A7849A04DE14814CBD84-R187-01","REQ-A7849A04DE14814CBD84-R194-01","REQ-A7849A04DE14814CBD84-R214-01","REQ-A7849A04DE14814CBD84-R215-01","REQ-A7849A04DE14814CBD84-R216-01","REQ-A7849A04DE14814CBD84-R217-01","REQ-A7849A04DE14814CBD84-R218-01","REQ-A7849A04DE14814CBD84-R219-01","REQ-A7849A04DE14814CBD84-R220-01","REQ-A7849A04DE14814CBD84-R220-02","REQ-A7849A04DE14814CBD84-R221-01","REQ-A7849A04DE14814CBD84-R221-K1-01","REQ-A7849A04DE14814CBD84-R224-01","REQ-A7849A04DE14814CBD84-R225-01","REQ-A7849A04DE14814CBD84-R226-01","REQ-A7849A04DE14814CBD84-R227-01","REQ-A7849A04DE14814CBD84-R228-01","REQ-A7849A04DE14814CBD84-R229-01","REQ-A7849A04DE14814CBD84-R230-01","REQ-A7849A04DE14814CBD84-R231-01","REQ-A7849A04DE14814CBD84-R232-01"]
test_ids: ["TEST-A7849A04DE14814CBD84-A2E94225D0","TEST-A7849A04DE14814CBD84-AEE86CD38A","TEST-A7849A04DE14814CBD84-D02B76DF0E","TEST-A7849A04DE14814CBD84-R150-01","TEST-A7849A04DE14814CBD84-R150-02","TEST-A7849A04DE14814CBD84-R155-01","TEST-A7849A04DE14814CBD84-R156-01","TEST-A7849A04DE14814CBD84-R157-01","TEST-A7849A04DE14814CBD84-R159-01","TEST-A7849A04DE14814CBD84-R160-01","TEST-A7849A04DE14814CBD84-R160-02","TEST-A7849A04DE14814CBD84-R161-01","TEST-A7849A04DE14814CBD84-R164-01","TEST-A7849A04DE14814CBD84-R166-01","TEST-A7849A04DE14814CBD84-R167-01","TEST-A7849A04DE14814CBD84-R168-01","TEST-A7849A04DE14814CBD84-R169-01","TEST-A7849A04DE14814CBD84-R170-01","TEST-A7849A04DE14814CBD84-R171-01","TEST-A7849A04DE14814CBD84-R171-02","TEST-A7849A04DE14814CBD84-R187-01","TEST-A7849A04DE14814CBD84-R194-01","TEST-A7849A04DE14814CBD84-R214-01","TEST-A7849A04DE14814CBD84-R215-01","TEST-A7849A04DE14814CBD84-R216-01","TEST-A7849A04DE14814CBD84-R217-01","TEST-A7849A04DE14814CBD84-R218-01","TEST-A7849A04DE14814CBD84-R219-01","TEST-A7849A04DE14814CBD84-R220-01","TEST-A7849A04DE14814CBD84-R220-02","TEST-A7849A04DE14814CBD84-R221-01","TEST-A7849A04DE14814CBD84-R221-K1-01","TEST-A7849A04DE14814CBD84-R224-01","TEST-A7849A04DE14814CBD84-R225-01","TEST-A7849A04DE14814CBD84-R226-01","TEST-A7849A04DE14814CBD84-R227-01","TEST-A7849A04DE14814CBD84-R228-01","TEST-A7849A04DE14814CBD84-R229-01","TEST-A7849A04DE14814CBD84-R230-01","TEST-A7849A04DE14814CBD84-R231-01","TEST-A7849A04DE14814CBD84-R232-01"]
referenced_requirement_ids: ["F04","F11","F13","F67","P099"]
prior_document_sha256: "ba23434d893c216af01d576ac1a711f07b04d4282089259f9f1b34a9da6c78b8"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0f0a442695309a89c216ac532107358e4d05dcda2e80f546d4311975bc7579fe"
paired_requirement_tests: [{"requirement":"REQ-A7849A04DE14814CBD84-R150-01","test":"TEST-A7849A04DE14814CBD84-R150-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R150-02","test":"TEST-A7849A04DE14814CBD84-R150-02","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R155-01","test":"TEST-A7849A04DE14814CBD84-R155-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R156-01","test":"TEST-A7849A04DE14814CBD84-R156-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R157-01","test":"TEST-A7849A04DE14814CBD84-R157-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R159-01","test":"TEST-A7849A04DE14814CBD84-R159-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R160-01","test":"TEST-A7849A04DE14814CBD84-R160-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R160-02","test":"TEST-A7849A04DE14814CBD84-R160-02","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R161-01","test":"TEST-A7849A04DE14814CBD84-R161-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R164-01","test":"TEST-A7849A04DE14814CBD84-R164-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R166-01","test":"TEST-A7849A04DE14814CBD84-R166-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R167-01","test":"TEST-A7849A04DE14814CBD84-R167-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R168-01","test":"TEST-A7849A04DE14814CBD84-R168-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R169-01","test":"TEST-A7849A04DE14814CBD84-R169-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R170-01","test":"TEST-A7849A04DE14814CBD84-R170-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R171-01","test":"TEST-A7849A04DE14814CBD84-R171-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R171-02","test":"TEST-A7849A04DE14814CBD84-R171-02","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R187-01","test":"TEST-A7849A04DE14814CBD84-R187-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R194-01","test":"TEST-A7849A04DE14814CBD84-R194-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R214-01","test":"TEST-A7849A04DE14814CBD84-R214-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R215-01","test":"TEST-A7849A04DE14814CBD84-R215-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R216-01","test":"TEST-A7849A04DE14814CBD84-R216-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R217-01","test":"TEST-A7849A04DE14814CBD84-R217-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R218-01","test":"TEST-A7849A04DE14814CBD84-R218-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R219-01","test":"TEST-A7849A04DE14814CBD84-R219-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R220-01","test":"TEST-A7849A04DE14814CBD84-R220-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R220-02","test":"TEST-A7849A04DE14814CBD84-R220-02","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R221-01","test":"TEST-A7849A04DE14814CBD84-R221-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R221-K1-01","test":"TEST-A7849A04DE14814CBD84-R221-K1-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R224-01","test":"TEST-A7849A04DE14814CBD84-R224-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R226-01","test":"TEST-A7849A04DE14814CBD84-R226-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R227-01","test":"TEST-A7849A04DE14814CBD84-R227-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R228-01","test":"TEST-A7849A04DE14814CBD84-R228-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R229-01","test":"TEST-A7849A04DE14814CBD84-R229-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R230-01","test":"TEST-A7849A04DE14814CBD84-R230-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R231-01","test":"TEST-A7849A04DE14814CBD84-R231-01","status":"NotRun"},{"requirement":"REQ-A7849A04DE14814CBD84-R232-01","test":"TEST-A7849A04DE14814CBD84-R232-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged","remaining_gate":"Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun."}
r214_owner_approved_scope: "G1-V original writer cancellation delivery bridge; provider gate owns ordering"
r214_prior_document_sha256: "63ceab70d6a019ad1984d2134f6896d2b962fa594d07cf0101d476ce2908d447"
r215_prior_document_sha256: "b5d579469dafe376efa8f83b08daa0fec68e2eeebd8e2426c8250de8b98f78d3"
r216_prior_document_sha256: "d6f14b539293e344432751172037dfb1ea5fd0c147f4eda19a1b89b8a027cda7"
r217_prior_document_sha256: "38e8a7b05707b9c069e10496cba53455b373c6a0c415d46db3bbf32799ee0e23"
r218_prior_document_sha256: "eff669995ad58dd8d628eccd9373d93c3c54ee8f823241724c79201ab6681220"
r219_prior_document_sha256: "6f8b0ffc0824001cd9d7568eb72d81809a5ba10e4c2729c6273bbcc8c145474f"
r220_prior_document_sha256: "a80cae949cbeb298cdc5bc44254bf4aab8a26963a5f25b12da9128e4212c7bae"
r221_prior_document_sha256: "5d6951981fafcf6b5839e46e292af85c6358f74895cd1371f8dd4d75c3d45ad0"
r221_review: {"disposition":"owner-test-pass; integration separately assessed","remaining_gate":"Exact selected host integration and release/hosted qualification tracked separately; prior paired statuses preserved."}
r221_integrated_review: {"join_source":"3d0c5bb31519a1f0f031d7c52e7a9a6b463e4eff59b880f4dba77f0ec18fc720","k1_source":"85cb5e34c0d876e07f68d4fde1fd6fd521016efeb897a316cb512a95abb1801a","scope":"Original base contract preserved; both separately scoped implementation candidate clauses, paired tests, and build features retained. Actual host and release evidence recorded separately."}
---

# Rust contract: crates/samueldb-transaction/src/transaction.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/transaction.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F04](../../../docs/implementation/features/F04.md), [F11](../../../docs/implementation/features/F11.md), [F13](../../../docs/implementation/features/F13.md), [F67](../../../docs/implementation/features/F67.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized transaction context and immutable snapshot plus staged actions → verified state transition or intent

This file operates inside the transaction boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Retain permissions, read predicates and validated effects; only transaction owner publishes decision

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Conflict, Denied, Stale, Cancelled or UnknownOutcome according to phase

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Staged and durable differ after interruption; idempotent retry resolves recorded decision
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V typed mutations (R060)

Use conceptual calls `CreateRelation/CreateKV(&mut WriteTxn, ExpectedCatalogEpoch, NormalizedDescriptor) → Staged`; `Put(&mut WriteTxn, ObjectRef, TypedKey, FullValue) → Staged`; `Delete(&mut WriteTxn, ObjectRef, TypedKey) → Staged | NotFound`; `Abort(WriteTxn) → AbortedVolatile`. The unique mutable writer owns staging. Bind object descriptor, key and full row to the same captured incarnation/catalog epoch. Type-check, reserve and validate privately before changing overlay and invalidate old overlay cursors only on admitted changes. Existing G1-V reduction governs net no-effect insert→delete and byte-identical Put. Catalog create is its own transaction; no DDL mixed with row edits. Model/schema errors leave older staged changes intact, whereas cancellation/expiry of the transaction discards all unpublished changes. Do not expose durable receipt, retry identity, CAS, savepoint, SQL or SDL through this profile.

## LOCAL-OCC1 original base witnesses (R062)

On first actual touch of scoped object/key capture exact live version or typed absence from S under its declared comparator. Keep witness even if final private operation replaces that effect several times; no silent rebase or refresh from live state. Bind exact canonical key and effect to original request identity and compare complete intervening journal, including committed insert/delete or same-byte rewrites. Any overlapping change under required evidence invalidates the original point witness even if visible current value equals the old one. Fixture K absent at S, other transactions insert K then erase K; a stalled original Put K cannot validate just because K is absent again. Existing one-writer profiles remain untouched.

## Generation-bound cancellation and effect resolution (R075)

Once durable decision authority owns the request, cancellation is cooperative input. Only that authority can attest definite abort or commit under existing barriers. Cancellation arriving after terminal decision is not rollback; unknown outcome still requires same scoped Resolve.

## Transaction ownership, identities and staged resource lifetimes (R081)

Reserve stage resources and validate normalized input and authorization before attaching a statement effect. A resource failure while constructing a multi-row candidate may discard private work but must not expose an unverified prefix or erase effects of earlier successful statements unless the declared profile explicitly aborts the root. Uncertain publication still resolves through the decision owner.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-003](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-003), [M14-005](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-005), [M14-056](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-056), [M14-063](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-063).

Use one scoped staged effect graph for a qualified transaction touching several records or models. Validate required constraints, authorization, reads and writes before the single outcome transition; no model adapter can independently commit. In a fixture, stage a document edit and a graph edge whose required endpoint fails; neither is visible at a new snapshot. Accounting-specific posting invariants remain outside this coordinator, and volatile profiles do not imply the durability component of ACID.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: typed relation/KV mutation, exact schema epoch and pinned base/overlay. Output: replacement private overlay entry and incremented overlay generation on accepted mutation. Retain the first original row witness; subsequent staging replaces only the proposed final effect. Insert then delete of a previously absent key removes its entry; resulting empty commit refuses without new frontier. Invalid late stage changes neither earlier staged values nor overlay generation, whereas accepted mutation invalidates old writer cursors.

## Paired interface R089 · T04

[Integration rule T04](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t04) · [Counterpart](../../../crates/samueldb-mvcc/src/conflict.contract.md).

T04 producer for samueldb-mvcc/src/conflict: under explicit LOCAL-OCC1 seal original base, metadata generation, immutable intended effects and every registered result-relevant witness before queueing. A closed cursor's previously observed range remains part of sealed evidence; closing it only returns view resources. In a [20,30) scan LIMIT 1 fixture with later key 24 insert, the read receipt must protect that interval even though initial only emitted key is 27.

## Implementation acceptance R094-ROOT-08

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-08. On eligible typed row/KV write overlay, initially absent k receives Put(9), then a disallowed malformed stage for another key, then Delete(k). Second stage must not change prior value or overlay generation; final successful delete cancels the original absent key, leaving empty effective write. Commit refuses with unchanged frontier and no receipt. Positive control Put alone publishes 9, invalidating prior writer cursor only on successful mutation.

## End-to-end schedule R098-T03-1

[Implementation schedule T03](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t03) · [Step 2](../../../crates/samueldb-transaction/src/durability.contract.md#end-to-end-schedule-r098-t03-2) · [Step 3](../../../crates/samueldb-transaction/src/retry.contract.md#end-to-end-schedule-r098-t03-3). Documentary acceptance only; not executed.

T03 · Step 1 of 3, prepare logical D1C request K under exact original scope. Freeze typed final effects and canonical digest/prior version at position c2, with no public mutation identity re-derived from later state. Approve only existing synthetic epoch-1 route. Interrupt after handing immutable intent to decision path while awaiting result; caller disconnect or later organization of visible rows cannot mutate sealed intent.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R098-T03 record the original synthetic D1C scope, canonical intent digest and same-request identity at the first private stage. Preserve an independent observation of published-row count and decision state through reply loss. A changed intent under the original label cannot begin a second effect or learn the original receipt; successful private staging itself is never public commit proof.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Start only from admitted instance context, exact writer ownership and a bounded parent grant. Bind canonical intent and attempt identity before creating private edits, then hand the transaction owner a staged request for scoped validation. G1-V keeps volatile scope; mode 2 accepts only qualified synthetic D1C, and either path must refuse unsupported effects before opening any durable work.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

For the original staged operation, early malformed or unauthorized intent refuses before any effect and releases private admission. Once the admitted owner may have reached a durable decision, keep the original scoped intent and its protections until exact lookup verifies the result. Do not reuse the plain label with changed bytes or retry as a fresh transaction; G1-V never claims durable resolution.

## Master clause reconciliation R118 M14-005

[Pinned master clause M14-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L703-L703) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-005). Reviewed-partial; design only, runtime NotRun.

Accumulate participating model effects under one exact transaction scope and original intent before effect admission. Validate every participating capability and declared field effect against the selected profile before staging is eligible for atomic publication. A transaction cannot use one model adapter's success as commit evidence for another; reject the whole attempt if any required atomic capability is absent.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

For G1-V block acceptance unless an exact scoped, single-writer private attempt checks admitted typed stages before publication and refuses unsupported work without durable or network activity. Synthetic D1C must be separately gated; keep all uncertain durable outcomes local and preserve original identity when qualified to attempt the synthetic mode.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Construct the qualified private attempt using allowed core/resource/schema and storage-API interfaces; catalog/model evidence can inform typed scope, not commit. Avoid direct host/provider, client or language ownership, and keep unsupported models outside this attempt's capability set. Without a current scoped lease and typed intent refuse before staging effects.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet ROOT-TYPED-MUTATION-ATOMICITY, NotRun: in explicit G1-V admitted typed root, stage two valid exact scoped writes, then inject cancellation before root-owner publication; independent same-cut row oracle expects neither visible and no durable outcome. Positive matching root publishes volatile result only. Reviewer captures ownership handoff and original operation trace; optional LOCAL-OCC1 original witness behavior and synthetic D1C/barrier semantics require separate profile-specific evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L103: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L79: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L49: Implementation handoff R085 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L83: literal candidate | Review context |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L85: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L97: Release qualification relevance R123 | Review section |
| Observability | L73: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L39: Transaction ownership, identities and staged resource lifetimes (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A7849A04DE14814CBD84-813FFB0E44 | 12 | requirement_group |
| REQ-A7849A04DE14814CBD84-6D2BA34116 | 17 | requirement_group |
| TEST-A7849A04DE14814CBD84-A2E94225D0 | 22 | evidence_group |
| TEST-A7849A04DE14814CBD84-AEE86CD38A | 73 | evidence_group |
| TEST-A7849A04DE14814CBD84-D02B76DF0E | 109 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Owns admitted transaction-local collection over one captured immutable root and exact typed schema scope. Input checked action and original witness; output private overlay transition or refusal. Publication only via coordinator and qualified engine boundary.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [403-r062-native-concurrent-writer-profile.md](../../../docs/implementation/403-r062-native-concurrent-writer-profile.md) · [state.contract.md](state.contract.md) · [isolation.contract.md](isolation.contract.md) · [commit.contract.md](commit.contract.md).

### Normative behaviour and paired verification

**REQ-A7849A04DE14814CBD84-R150-01.** MUST retain first original live row/version or absence witness and replace only final proposed effect for a key. On accepted stage increment private overlay generation; rejected ordinary stage leaves actual earlier private work and cursors unchanged; explicit transaction cancellation instead terminates unpublished effects. Create is an exclusive staged operation, no create/data mixing.

**TEST-A7849A04DE14814CBD84-R150-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R150-01).** Stage Put of new key k=7 then invalid wrong-type Put for another key. Confirm k stays staged, overlay generation unchanged by failure, same-old cursor remains valid; then valid Put k=8 at same key invalidates prior cursor and retains original absence witness. Delete originally absent base key after Put collapses net effect; empty commit refuses, old root and frontier unchanged.

**REQ-A7849A04DE14814CBD84-R150-02.** MUST keep context, captured catalog scope, resource proof and original operation identity frozen before authorized handoff. Under optional LOCAL-OCC1 seal full result-relevant dependency footprint and original witnesses before queueing, including closed cursors; never replace a first witness with last overlay value or inspect unrelated private writer work.

**TEST-A7849A04DE14814CBD84-R150-02 (NotRun; verifies REQ-A7849A04DE14814CBD84-R150-02).** Separately qualify LOCAL-OCC1: writer A reads [20,30) LIMIT 1 yielding 27, closes cursor, stages disjoint write; B commits insertion 24, then A tries validate. Expect no A terminal effect and SerializationRetry or qualified explicit refusal; original predicate evidence retained irrespective of cursor closure. G1-V separately rejects concurrent writer.

### Applicability and open decisions

G1-V/D1C one writer; LOCAL-OCC1 explicitly separate. Transaction-local staging does not own catalog validity, typed semantics, storage layout or durable receipt identity.

**Open before D4:** Concrete port shape, ownership and resource instrumentation pending actual source; independent staged-overlay and concurrent-profile tests NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

G1-V generation exhaustion follows the ordinary failed-stage path if the transaction is still authorized and uncanceled. Before replacing private overlay contents or issuing a new overlay-dependent continuation, derive the next generation with checked non-reuse arithmetic. Reject an otherwise valid mutation if its increment is not representable; no wrap, saturation-as-success, or reuse. Preserve earlier staged effects and current-generation cursor eligibility exactly as for any other ordinary stage refusal. Explicit transaction cancel/expiry remains terminal, not this path. The committed frontier and catalog epoch are separate owner coordinates. Counter representation and error mapping are design choices subject to checked identity/resource and error contracts.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [visibility.contract.md](../../samueldb-mvcc/src/visibility.contract.md) · [version.contract.md](../../samueldb-mvcc/src/version.contract.md).

**REQ-A7849A04DE14814CBD84-R155-01.** Before admitting a successful G1-V overlay mutation, the transaction owner MUST qualify an unused next overlay generation; if exhausted, reject before overlay mutation and keep existing private effects, current cursor scope and accounting unchanged, unless independently canceled/expired.

**TEST-A7849A04DE14814CBD84-R155-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R155-01).** NotRun — fixture stages key 5 at the last representable overlay generation, opens its writer cursor, then attempts valid Put of key 6. Check typed pre-effect refusal, unchanged staged key 5, generation and charges, current cursor still bound to original overlay, and no key 6. Commit original nonempty stage if otherwise eligible; fresh writer may admit. In separate one-before-last control, successful Put advances generation and old cursor refuses.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

**Reusable first-profile adapter.** Existing transaction owner supplies VolatileAdapter<S: VolatileStorePort>, host-owned and borrowed by Core EnginePort binding. No concrete storage-memory dependency is introduced. The adapter's Core associated ReadRequest = model-owned G1vReadRequest<TxnCursor>, ReadResult = model-owned G1vReadResult<TxnCursor>, WriteRequest = model-owned G1vWriteRequest<TxnCursor>, WriteResult = model-owned G1vWriteResult<TxnCursor>; TxnCursor is a transaction-owned opaque, nonforgeable continuation bound to exact live token, range, delivered position and overlay generation; it invokes authorized schema/catalog validation for CreateRelation/CreateKV, model operations for Get/Put/Delete/Scan, and transaction owner private staging/overlay decisions. These design names select canonical model carriers, not new duplicate value families. Associated InstanceToken is an adapter-owned opaque instance reference; ReadToken owns provider counted read pin plus coherent stamp and authorized context; WriteToken owns exclusive provider writer token, base cut, overlay/attempt identity and private staged state. Noncloneable, private construction/extraction. Transaction result associated VolatileCommit = transaction-owner CommittedVolatile containing in-process frontier/stamp only; no durable fields or historical retry identity. All fallible operations use error-owner G1vError; never reinterpret storage error as logical commit.

At begin, Core supplies valid scope permit and grant, adapter obtains exact scoped provider lease and binds semantic context to captured cut. For reads copy only admitted opaque physical member extents to reserved owned buffers, reconstruct owner canonical typed values through approved model/codec boundaries, return model ReadResult. For writes choose model operations and compute private candidate under same base; DDL exclusive, net empty refusal and overlay cursor invalidation remain as named profile. At commit validate transaction authorization, expected current root, admitted writer, complete prepared payload and reservation. Call provider publish using Commit-phase permit, prepared token and writer; provider checks and performs one physical swap inside its existing owner mutex, with no adapter callback or allocations in swap. Transaction owner alone converts exact known InstalledVolatile into preconstructed outcome after successful switch. Explicit End/Abort invoke storage owner cleanup and report Result only after verified cleanup; internal unprovable cleanup fences Unavailable, retains accounting. Core transports result unchanged. Cancellation after switch returns known volatile success; no process-restart resolver. No changes to manager's existing overall transaction responsibility or commit publication algorithm. Host/example creates concrete storage-memory and supplies this reusable adapter; tests use same adapter rather than implementing transactions in fixture/example.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [transaction.contract.md](../../samueldb-storage-api/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [lib.contract.md](lib.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-A7849A04DE14814CBD84-R156-01.** The transaction adapter MUST select owner-defined typed carriers, use injected storage-api only and remain sole logical decision adapter above provider installed evidence.

**TEST-A7849A04DE14814CBD84-R156-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R156-01).** NotRun: run one reusable generic adapter with concrete memory provider and independently instrumented reference StoragePort test fixture; exact typed model operation outputs match intended reference, and provider test probes return only installed-root evidence, no commit receipt. No transaction→storage-memory dependency.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### R157 adapter correspondence and operation ownership

Implement the revised statically generic EnginePort (database) and VolatileStorePort (engine) with transaction-owned VolatileAbort = AbortedVolatile, VolatileCommit = CommittedVolatile. Initialize moves RequestGrant through provider initialization; checked pending registry lease and public Ready remain Core/registry, not adapter. Read and write tokens retain exact admitted provider instance and pin/writer/base scope; each member access operation explicitly admits one counted provider child borrow, enumerates immutable complete member count/shapes, copies exact covered extents through reserved buffers and drains child once on every disposition. Writer base acquisition uses the provider's existing base pin, not a second root or cursor pin. Reconstruct complete relevant typed descriptor/key/row state under owner validation from the in-memory membership layout in storage-api/batch, invoking only the narrow existing encoding-role pass-through exposed through approved storage-api; model-owned carriers contain the canonical Value and typed key/row types. No direct dependency on encoding/types and no independent encoder. Validate full relevant inventory/descriptor/key coverage and live operation scope before concluding NotFound, successful Page or final disposition; incomplete, denied, malformed or resource-blocked member state is typed refusal, not partial success or hidden inventory disclosure.

Resolve caller ObjectRef by exact name in admitted main or opaque qualified object handle under same pinned catalog; never treat raw ID bytes as authority or bind latest catalog to old snapshot. Create input is declaration-only spec excluding authoritative raw identifiers; adapter invokes single catalog identity allocator for object/field IDs and preserves burn on private failure. Relation/KV model validates types/shape/null/key domain and exact canonical key identity; overlay returns staged marker not invented visible position. Point committed Get and page entries preserve original visible_commit_position; modified records only gain new prospective position at validated successor, public confirmed only after owner switch. Cursor continuation remains scoped token, Page disposition More(C)|Complete, no empty success to hide missing cover.

Adapter abort consumes only its active WriteToken, verifies no known switch and invokes exact prepared/writer cleanup; returns transaction-owned AbortedVolatile only on proven abort/no-publication and required cleanup. Commit freezes exact payload and calls provider one physical switch; if canceled or refused before publish, discard prepared explicitly when not transferred. Consumed provider publish failure ownership remains provider-private exact cleanup/fenced accounting; no duplicate discard. On installed evidence map precomputed CommittedVolatile unchanged even if later cleanup fails. Adapter close_admission and retire_instance delegate existing exact provider gate/cleanup observations, never manufacture Closed from dropped token or abandon unresolved accounting. Close remains non-admitting even when DrainIncomplete. These refinements do not add optional features or change the selected first-cell graph.

Object-scoped user reads admit only the exact authorized data partition and catalog binding metadata view; do not enumerate global hidden objects or expose raw count. Complete root preparation preserves untouched members by independently admitted internal opaque maintenance-copy role and resource grant. It does not decode or project those unrelated protected values; if complete copy authorization or coverage cannot be demonstrated, refuse before provider prepare/publication.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [batch.contract.md](../../samueldb-storage-api/src/batch.contract.md) · [transaction.contract.md](../../samueldb-storage-api/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [object_id.contract.md](../../samueldb-catalog/src/object_id.contract.md) · [commit.contract.md](commit.contract.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-A7849A04DE14814CBD84-R157-01.** MUST bind typed requests to complete authorized physical inventory and preserve logical position/outcome evidence across reconstructed reads and rollback.

**TEST-A7849A04DE14814CBD84-R157-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R157-01).** NotRun: create relation at (1,1), insert key=7 at frontier2; old pinned reader retains committed value/position2 after writer stages updated value (Staged with no position). Abort writer produces AbortedVolatile after exact drain. Fresh read remains committed position2; corrupt/incomplete member inventory refuses before any NotFound or complete page.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Late mutation after durable batch freeze.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md).

**REQ-A7849A04DE14814CBD84-R159-01.** D1C MUST freeze the named authorized operation, its original scope, coherent base and final supported nonempty effect before WAL handoff; no late stage or cursor closure may alter that effect.

**TEST-A7849A04DE14814CBD84-R159-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R159-01).** NotRun: Freeze one accepted Put; attempt another stage after Deciding; resolve exact first batch only and reject contradictory replay.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Private intended descriptor must bind exactly to reserved target. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

### Durable adapter and recovered-state authority handoff
The transaction-owned reusable D1C-ID1 adapter implements the Core DurableEnginePort through allowed Core, WAL, storage-api and catalog/model/schema/security/resource owners. Recovery is injected via a transaction-owned abstract RecoveredStateSource contract: recovery crate implements it (existing recovery→transaction), returning an owner-witnessed opaque recovered state tied to the exact already held provider instance, current fence, selected mode3, StoreID, coherent cut and complete allocation/outcome evidence. It is consumed by move/adoption; cannot supply arbitrary Ready or reconstruct from display identity. Transaction cannot import the recovery crate or own checkpoint selection. Host/composition supplies the same qualified provider lease and injected adapter; only transaction owner publishes the coherent state/outcome after recoverable handoff. Pure catalog validation of supplied H/ID returns inert candidate descriptor, not owner issuance. Transaction owns physical reservation barrier witness and original scope before allowing qualified identity issue; catalog owns logical candidate/descriptor and checked role validation, not physical truth. Existing G1-V adapter remains unchanged.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [407-r065-d1c-catalog-receipt-reconciliation.md](../../../docs/implementation/407-r065-d1c-catalog-receipt-reconciliation.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [recovery_state.contract.md](../../samueldb-recovery/src/recovery_state.contract.md).

**REQ-A7849A04DE14814CBD84-R160-01.** Mode3 create MUST build full supported descriptor and existing D1C.1 canonical frozen request privately using proposed H+1; field IDs assigned from 1 in creation order with complete schema qualification. Do not expose pending object ID or accept arbitrary supplied IDs. After qualified standalone reserve, create MUST consume exact target/digest once using normal supported create semantics.

**TEST-A7849A04DE14814CBD84-R160-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R160-01).** NotRun: With H=1 prepare nonzero ID2 and field IDs1,2 privately; reject bad schema before submit. After qualified reserve deny added field/change name under same original identity, never rewrite reservation or reallocate.

**REQ-A7849A04DE14814CBD84-R160-02.** The durable transaction adapter MUST consume recovered state from the injected owner on the same actual held provider/fence and refuse an independently reconstructed readiness token without importing recovery directly.

**TEST-A7849A04DE14814CBD84-R160-02 (NotRun; verifies REQ-A7849A04DE14814CBD84-R160-02).** NotRun: inject a matching qualified recovery owner and exact current provider, adopt one coherent F/E/H cut; independently swap to a same-label provider with another fence or remove allocation proof; refuse before serving and retain original cleanup. Compile-negative transaction→recovery direct edge.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Mode 3 D1C-ID1 only. The adapter MUST adopt the recovered handoff at most once with the exact bound provider instance and fence; duplicate delivery cannot create a second owner. No change to G1-V, existing formats, or positive reclaim/repair qualification.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-A7849A04DE14814CBD84-R161-01.** The adapter MUST adopt the recovered handoff at most once with the exact bound provider instance and fence; duplicate delivery cannot create a second owner.

**TEST-A7849A04DE14814CBD84-R161-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R161-01).** Adopt once, lose acknowledgement and deliver identical handoff again; one adapter owns authority. Same StoreID on another provider instance fails adoption.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

The proposed G1-V-Q0 bridge is transaction-owned, consuming the existing bound read admission via host composition; query only depends on the narrow Transaction read interface, not Core or physical storage. Semantic interface (not Rust ABI): admit borrowed read + relation/scope/request budget → private attempt lease with exact immutable source descriptor and profile; open full typed relation scan under attempt → owned scan child; next consumes previous internal continuation and returns privately charged ordered page + More(opaque replacement) or Exhausted, distinct from refusal; close scan child → release checked only for that child; finish consumes attempt with verified exhaustion and charged staged output, then linearizes transfer under existing parent/scope/deadline/cancellation gate. Maintain output-attempt registration through gate even after scan child is closed; it is a separate accounting/lifecycle obligation, never another Read. Failed or ambiguous drain yields no successful result and preserves cleanup ownership. No public cursor/lease re-export and no new direct Transaction dependency.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [budget.contract.md](../../samueldb-resource/src/budget.contract.md) · [executor.contract.md](../../samueldb-query/src/execution/executor.contract.md).

**REQ-A7849A04DE14814CBD84-R164-01.** Transaction MUST validate and release against the original parent at the final gate with cursor work drained but the attempt lease still registered; do not authorize a closed/fenced parent from the continued existence of a child.

**TEST-A7849A04DE14814CBD84-R164-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R164-01).** NotRun: complete page N and close scan cursor; pause before finish then End parent and resume; no result, parent retention drains once. Control finish wins first, result successfully transferred exactly once.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 166 — Architecture and owner boundary reconciliation

Transaction owns a narrow host-forwarded Q0 read port whose public shape contains no Core token/type: Begin returns opaque Attempt; Open consumes its unique open right and creates one owned Scan child; page borrows Scan with private exact next position and returns More(page) or Last(page, Exhausted witness); empty More is not exhaustion. Only Transaction issues Exhausted when the frozen storage read owner proves complete reference coverage. Explicit Close consumes Scan and returns bound Drained for that attempt or remains cleanup-pending, never synthesizing Drained. Finish consumes Attempt plus authentic Exhausted and Drained for same source/attempt and a Resource-owned charged output envelope, checks current parent/scope and result budget, then moves original charge+value once; no datatype-specific callbacks within transfer. On denial all charged output remains with exactly one cleanup owner; never both return an owned value and schedule its drop. Abort/drop releases only attempt-owned resources once. Witnesses are non-forgeable, noncopyable and generation/scope-bound, never publicly exposed to arbitrary host/query callers.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [budget.contract.md](../../samueldb-resource/src/budget.contract.md) · [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [lib.contract.md](../../samueldb-query/src/lib.contract.md).

**REQ-A7849A04DE14814CBD84-R166-01.** Transaction MUST keep owner attempt alive through finish after child drain; reject incomplete, cross-attempt, duplicated or foreign witnesses and unqualified result charges, without closing caller Read.

**TEST-A7849A04DE14814CBD84-R166-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R166-01).** NotRun: Try Exhausted from attempt A, Drained from B and a same-size result envelope charged in C; refuse all such substitutions. Valid A witnesses plus A charge commit once, while second consumption is statically unavailable or refused before transfer.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Independent feasibility verdict, documentary only: existing R157 G1-V immutable scoped member inventory and associated opaque borrow/drain fit Q0 without a new storage edge or format. Core is sole logical final-transfer fence; physical backing guard is not an authorization authority. Proposal does not activate Q0 or change existing baseline selectors.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [state.contract.md](state.contract.md) · [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [iterator.contract.md](../../samueldb-storage-api/src/iterator.contract.md) · [batch.contract.md](../../samueldb-storage-api/src/batch.contract.md).

**REQ-A7849A04DE14814CBD84-R167-01.** Transaction MUST mint Exhausted only after consuming all checked view-relative ordinals and each member extent exactly once in one admitted Relation partition, using existing descriptor/typed codec and strict canonical key order validation; no zero-effective grant, NoRows, final-looking page, duplicate or truncated extent proves exhaustion. Close consumes only scan and retains attempt registration. Submit immutable prepared evidence and one Resource-owned charged envelope to the Core final gate; compare parent’s captured root/cut, not current global root. Neither Transaction nor Storage may hold a second public release lock.

**TEST-A7849A04DE14814CBD84-R167-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R167-01).** NotRun: Pin R1 with keys -1,2,256; publish R2 while scan progresses. R1 result still completes once in old order. Truncate last member or inject duplicate canonical key despite matching count: no Exhausted/result. End original parent after proven drain but before finish: no transfer, exact attempt charges cleaned once.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

For optional narrow SQL0-Q0 only, expose an owner-issued non-escaping relation scope from the exact borrowed Q0 Read plus an explicitly selected previously authorized stable RelationID. The adapter resolves that single ID through existing pinned Catalog and Security gates, not by exposing catalog lookups to caller SQL. It projects the exact authorized reference names and allowed field IDs/types/use roles internally; names return no hidden fields and no general discovery. Bind expected tenant/incarnation, parent, root/frontier/catalog epoch, schema, comparator and local scope revision; stale revisions refuse. Host data values and AST never constitute this scope. Authorize all reference uses including implicit PK ordering and guarded predicates. Begin uses the same checked scope and same parent when receiving exact typed request; scope resolution starts no scan and consumes no separate Read or writer. The entry vends no raw handles, independent lease renewal, external comparator, receipt or publication authority. Release through Q0 unchanged.

Controlling design references: [catalog.contract.md](../../samueldb-catalog/src/catalog.contract.md) · [97-sql0-dialect-and-entry.md](../../../docs/implementation/97-sql0-dialect-and-entry.md) · [98-sql0-binding-and-exact-predicates.md](../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-A7849A04DE14814CBD84-R168-01.** Transaction MUST mint owner-private single-relation binding from the original typed read capability and refuse stale/foreign/spliced descriptor evidence before any Q0 scan.

**TEST-A7849A04DE14814CBD84-R168-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R168-01).** NotRun: same spelling items in different incarnations and changed epoch. A read pinned to the first incarnation cannot use scope, field aliases or SQL result rights from the second, and neither failed translation nor retry acquires another Read.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

For the separate SDL0-Q0 adapter, reuse the checked one-relation naming/descriptor capability already described for SQL0-Q0, as an internal adapter owner operation over the original Q0 borrowed Read. The descriptor, authority and current scope are dialect-independent; do not call the SQL surface or activate its selector. Supply only the same exact authorized spelling, immutable descriptor and allowed field usage from the named RelationID on this same cut; SDL bare folding and quotes are frontend input rules not an alternate Catalog lookup. Two eligible callers with matching display names cannot exchange relation scopes. Existing typed proof and final-transfer gate are unchanged. No new Transaction dependency or extra read, and no public neutral argument authority.

Controlling design references: [107-sdl-universal-ir-and-authority.md](../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [catalog.contract.md](../../samueldb-catalog/src/catalog.contract.md).

**REQ-A7849A04DE14814CBD84-R169-01.** Transaction MUST expose the same owner-private single-relation descriptor scope on the already authorized Q0 Read without activating any SQL or SDL parser package inside Transaction.

**TEST-A7849A04DE14814CBD84-R169-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R169-01).** NotRun: Query with separately compiled SDL scope can bind old admitted relation after new head; a fabricated spelling or foreign descriptor refuses without a second read or SQL module.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate candidate for the restricted local volatile two-role join on an already admitted G1-V Read. No modification to existing single-source Q0 semantics, broader SQL-J1 LIMIT/ORDER BY/D1C alternatives, physical providers, layouts, graph or build/runtime selection. One Core final release authority, no public cursor.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [state.contract.md](state.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [iterator.contract.md](../../samueldb-storage-api/src/iterator.contract.md).

**REQ-A7849A04DE14814CBD84-R170-01.** Transaction MUST admit one JoinAttempt with exact captured parent/cut, distinct L/R role handles and typed bindings even for same ObjectID. Open one left scan; issue the next outer ordinal only after validating an actual next left row, with checked unique no-wrap ordinal and frozen owned charged row. Open exactly one fresh right replay from its scoped start for that exact outer row and same original cut (never latest). Each right EOF and Drained proof binds attempt, role, exact child, outer ordinal and frozen view, both consumed before completing that outer row or accepting next. Full left EOF and drain plus checked completion of one right replay per accepted outer row yield one private join-complete witness; zero left rows require zero right replays but both roles still bound/authorized. No LIMIT/ORDER BY special completion/early stop, no two single-source public attempts.

**TEST-A7849A04DE14814CBD84-R170-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R170-01).** NotRun: Left keys [1,2] and right [3,4]; replay right fully independently for each left. Substitute right EOF from outer1 for outer2 or swap self-join roles: refuse no output. Right empty with exact EOF permits one left-null decision per qualified left row; right error before EOF cannot be interpreted as unmatched.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Restricted proposed typed one-source global reduction using original Q0 and sole Core final gate. No new authority, grouping, HAVING, spill, remote, join, SQL adapter, format or runtime activation claimed here. This branch uses existing generic by-value final-transfer slot through the trusted Q0 adapter and original Core gate. Query builds distinct CompleteAggregate backing and validates synthetic position/type shape outside the gate; Resource owns ChargedBuffer<CompleteAggregate> and the exact original ticket, while Transaction authenticates source scope, exhaustion/drain and charged-envelope association without inspecting aggregate semantics or requiring immutable stored FieldIds on output. Existing source-row CompleteRead is unchanged. No second result path, callback or allocation inside the Core gate. AGG0 does not admit filters or policy transformation operators; immutable local row visibility and deny-before-scan still apply.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [state.contract.md](state.contract.md) · [authorization.contract.md](../../samueldb-security/src/authorization.contract.md).

**REQ-A7849A04DE14814CBD84-R171-01.** Transaction MUST provide the existing original one-source Q0 scan and exact Exhausted plus Drained proofs without interpreting accumulator type, aggregate semantics, qualifying count or empty identity. Physical inventory and row-page sizes, denied/unavailable/canceled paths, and no visible row before EOF are not reducer inputs or proof of empty.

**TEST-A7849A04DE14814CBD84-R171-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R171-01).** NotRun: Source inventory includes header/fields plus one authorized row; no structural metadata becomes COUNT. Compare authorized empty terminal with cancellation before final scan and with failed drain: only first yields owner-qualified end and drain; latter paths produce no result.

**REQ-A7849A04DE14814CBD84-R171-02.** The original checked Transaction handoff MUST accept only the same attempt-bound opaque charged envelope and trustworthy completion evidence, without treating synthetic aggregate output slots as source-field identifiers or granting an alternate publication path.

**TEST-A7849A04DE14814CBD84-R171-02 (NotRun; verifies REQ-A7849A04DE14814CBD84-R171-02).** NotRun: aggregate proven complete on A, prepare compatible-looking envelope on B. Original final gate refuses mismatch and refunds via one owner; control A CompleteAggregate moves once with positional descriptors and no stored field allocations.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 187 — Proposed Q0-ORDER1 owner handoff and resource isolation

In this cell provide the original Q0 scan and one exact Exhausted and Drained observation from the same attempt. Neither a completed permutation nor empty projection proves scan closure. Do not interpret sorting, comparator policy or output order at the transaction port; do not offer alternate reads, extra cursors or current-root retry. A new writer root does not replace the borrowed original cut.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [executor.contract.md](../../samueldb-query/src/execution/executor.contract.md) · [cancellation.contract.md](../../samueldb-query/src/cancellation.contract.md).

**REQ-A7849A04DE14814CBD84-R187-01.** Transaction MUST preserve original single-source cut and separate EOF/drain proof through ordered processing.

**TEST-A7849A04DE14814CBD84-R187-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R187-01).** O-13: publish a newer writer root after original scan begins; completed sorted result may only refer to old captured cut, with exact Exhausted and Drained proof.


## Revision 194 — Scoped design closure

Point binding belongs to Transaction through the existing registered Core read adapter: BeginPoint takes the authenticated original read capability, already permitted immutable local namespace identity and typed inert lookup, then validates identity, exact KV kind and pinned descriptor, exact key type/codec and authorized lookup plus result use before one storage point-read. Resolve spelling against that explicitly permitted descriptor only; same-named Relation or another KV namespace does not enter read. Check current local policy fence at admission, use the original immutable root, and reserve private result backing before obtaining owner evidence. Run one point observation under the original borrowed token; no escaping token, raw provider handle or public native Get. Found carries the actual non-null TypedValue with owner-issued visible version evidence from the same cut; NotFound requires actual scoped point absence/tombstone evidence. A denied, failed, incomplete or unqualified observation cannot generate NotFound. Copy/materialize and charge privately; do not manufacture a receipt or expose version evidence from unauthorized key. Close the exact point child and create bound Drained only upon confirmed release. If closure is unknown retain the registered obligation and do not finish. Pass authenticated bound witnesses and prepared result to the Core Finish path, which alone transfers it. Resource/byte encoding remains existing G1-V authorities and no new durable formats.

Controlling design references: [transaction.md](../../../docs/implementation/crates/transaction.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [state.contract.md](state.contract.md) · [manager.contract.md](manager.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-A7849A04DE14814CBD84-R194-01.** Transaction MUST prove the exact selected KV point observation and close its original child without publishing interim native Get results or manufacturing absence.

**TEST-A7849A04DE14814CBD84-R194-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R194-01).** K1-T1: two authorized visible objects have similar names, one Relation and one KV. Request is bound to the KV; mutate selector to Relation or wrong key type, require refusal before any point read. Genuine absent key yields NotFound only with completed point evidence; denied lookup, Null value or lost child-drain cannot return NotFound.

**Design handoff disposition:** SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged.

**Remaining gate:** Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.

## Revision 214 — Owner-approved LV5 original writer cancellation bridge

This existing Transaction EnginePort implements the exact writer-only cancel request using the original Core-issued, private-construction CancelPermit and original retained instance token. It checks permit eligibility, exact token/root identity and immutable LocalContext against the same policy bound to the live LocalPrincipal during initialization, and checks current live adapter metadata identity. No data action, quota, physical writer token, cleanup permit or new effect authority is created by cancellation. Foreign/same-label distinct incarnation, stale child or unavailable owner refuses. No provider call under the Transaction metadata guard; delegate the original permit and instance token to the same existing VolatileStorePort. That actual provider owns exact writer child correspondence and same-mutex ordering with prepare/publication, and returns the original CancellationObservation (AppliedBeforePublication or PublicationAlreadyWon), not a manufactured transaction receipt. No new dependency, feature, file, context-changing policy, external I/O or durable operation is selected.

Prepublication cancellation error propagates from actual owner; existing commit failure discards only exact private metadata candidate if inserted, provider owns consumed prepared root disposal, and explicit terminal writer drain settles its original private stage/writer, never a new abort transaction. If publication won, return known installed CommittedVolatile unchanged, with existing evidence qualification and no late cancellation check that overwrites the result. Terminal cleanup cannot discard the installed successor. The observer and actual deterministic scheduling reside in the existing selected provider/host verification roles, not Transaction. Other profiles (durability, protected storage, Q0 read attempts, external cancellation) stay independent and unchanged.

**REQ-A7849A04DE14814CBD84-R214-01.** MUST forward cancellation only for the exact live original owner through the existing provider gate, preserving its before/after publication observation and actual installed receipt semantics; no guessed order or new publication/abort authority.

**TEST-A7849A04DE14814CBD84-R214-01 (separate local evidence; documentary NotRun).** Via actual public Core writer handle and genuine MemoryStore, observe actual prepared-before-gate and actual installed-after-gate boundaries; cancellation acknowledged before switch refuses/no frontier or epoch change, then terminal drain releases exactly original private obligations. Cancellation acknowledged after switch leaves one known CommittedVolatile and new/old reader distinction. Delayed stale/foreign cancellation cannot touch any replacement. The exact independent target/run register records observations separately; this contract alone confers no runtime/hosted acceptance.


## Revision 215 — Private Q0 inspection dispatch

**REQ-A7849A04DE14814CBD84-R215-01.** The owner-internal inspection MUST use original ReaderToken identity, original catalog cut, exact object/name authorization and independent Q0 role grant before entering physical inventory. It retains the immutable descriptor only under its metadata read guard and invokes no arbitrary callback, Query/provider-external consumer or reentrant result processing. It returns only owner-private inert verified count/page metadata, not a data result or completion token; existing EnginePort read remains byte-for-byte unchanged. A future exact registered attempt and trusted Query result binder must qualify before any public entry is allowed.

**TEST-A7849A04DE14814CBD84-R215-01 (NotRun for complete production contract).** A scratch-only distinct TestPort request forwards all real write/open/pin operations and invokes a temporary inert inspection witness hook, never the baseline Scan dispatcher. Verify denial, budget failure, old pin/empty EOF, fresh 5/3 coverage, exact ledger restoration, and actual close. The hook and wrapper are excluded from candidate source; public Q0 remains NotRun.


## Revision 216 — Registered static adapter and charged result custody

**REQ-A7849A04DE14814CBD84-R216-01.** Q0Adapter MUST retain one immutable reviewed evaluator E in the registered owner adapter, not accept a per-call evaluator/callback. Forward existing EnginePort operations unchanged. Derive exact object/field role manifest from immutable request; authorize against original pinned catalog/layout and registered attempt before counted ObjectData borrow. Invoke the reviewed evaluator once outside Core/provider gates using only the lending authorized scanner; actual provider drain precedes positive attempt marking. Reobserve actual monotonic provider floor post-drain, preserving original deadline; validate outer vector, every row buffer and nested allocation-bearing scalar against attempt lineage and exact projection width. Settle all private work grant charges before seal. Every refusal explicitly destroys nested scalar/row/result custody, accounting errors remain refusals. Core alone moves the exact sealed result once; no public result or release permission from evaluator or scanner.

**TEST-A7849A04DE14814CBD84-R216-01 (NotRun for complete production contract).** Exercise actual registered host with Q0ReferenceExecutor, compare exact typed order/filter/projection and empty-result control, denial, stale pin/clock and insufficient budgets; verify no partial publication, no wrong-lineage nested backing, checked disposal, and baseline operations. Full production clock/provider qualification remains outside this scoped synthetic local cell.

The optional host-only synthetic release observer is attached immutably to the Q0Adapter before registration, default absent. The registered adapter projects only that original borrowed observer into Q0Binding. It is not request data, no evaluator replacement, callback or clock substitution. Its bounded one-shot Core-owned pauses occur outside the final gate; after known transfer an observer failure cannot withdraw the moved result. Scope remains local synthetic verification.

Typed validation is an explicit immutable static evaluator preflight after Security has authorized every requested role on the exact owner layout, and before marking/acquiring the member borrow. It MUST reject malformed AST, invalid parameter binding, incompatible declared type or missing required field without request-relevant physical count/read. The evaluator may rederive the exact plan from the same immutable request and layout during execution; no per-call evaluator or authority substitution.


## Revision 217 — Independent attempt-specific cooperative cancellation

**REQ-A7849A04DE14814CBD84-R217-01.** Q0Adapter MUST use the actual Core attempt permit at cooperative checkpoints before typed preflight/physical scan, after typed validation before marking started, immediately after successful checked scan drain, and during metered nested result verification. Q0Scanner exposes a read-only checkpoint to the statically bound reviewed evaluator; it cannot grant cancellation, issue a new attempt or invoke the provider. A cancel observed before acquisition is no-borrow, after acquisition requires actual end_members and checked charges, and after drain cannot reopen the borrow. Candidate cleanup explicitly releases every value, row and outer ticket; no cancellation-induced prefix/empty result or premature refund. Core final gate still arbitrates exact cancel versus one move; disposal does not close/end/invalidate parent Read. Unresolved physical or charge cleanup remains fenced. Ordinary Read/Scan and LV5 writer semantics unchanged.

**TEST-A7849A04DE14814CBD84-R217-01 (NotRun for complete contract; actual scoped evidence recorded separately).** Actual registered Query host: cancel fresh prepared attempt before dispatch; cancel after staged/checked provider drain before final gate; observe cancel loses after known move, stale/foreign attempt cannot affect another, and exactly same original Read accepts a new attempt following known-clean cancellation. Transaction/Memory baseline verification rerun; controlled mid-scan provider latch not claimed without actual fixture.


## Revision 218 — exact local SQL0-Q0 owner binding

**REQ-A7849A04DE14814CBD84-R218-01.** The existing static reviewed Q0Evaluator seam now also derives inert operation-local Resolved from the owner-lent descriptor, with preflight and checked disposal. This is an internal cross-crate source interface of the one existing Registry-qualified adapter, not a stable external provider substitution protocol; no caller changes evaluator, pin, grant, release gate or scanner. Native Q0 preserves early field-use validation and exact ordinary request path. SQL0-Q0 first checks parsed charge owner/input, direct explicit stable reference and original current object admission; complete field roles and typed validation precede member borrow, and one old Q0 attempt retains sole EOF/drain/final transfer. All resolved scratch settles before grant seal. No new Core or provider edge.

**TEST-A7849A04DE14814CBD84-R218-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Actual selected host SQL0-Q0 uses the existing query_q0 entry and cancellation ticket. The existing typed Q0 and all broader runtime qualification remain separate; no release beyond verified native cases.

No new package edges, Core gate, provider activation, runtime release, durable/wire format or general query compatibility is granted by this scoped safe-Rust candidate. Prior clauses and design maturity outside this exact profile remain unchanged.


## Revision 219 — static AGG0 owner interface and shared read lifecycle

**REQ-A7849A04DE14814CBD84-R219-01.** Q0AggregateEvaluator and Q0AggregateAdapter constitute a separate static request/associated backing through the existing Q0EnginePort. Startup requires exact reviewed static specialization when TypedQuery is enabled; Core independently verifies actual binding class before attempt registration. No ordinary static projection review activates aggregate requests. Base EnginePort delegation is shared, as are original attempt check, clock binding, private physical inventory open/execute/EOF/drain/current clock, outer lineage validation and final seal/checked refusal disposal. Aggregate complete unique operand role preauthorization and exact typed validation precede the shared physical borrow. Query receives only the distinct aggregate lending interface and inert original lineage marker, no owner permit, physical count or result-release callback. The reviewed evaluator checks private positional typed nested aggregate backing under original lineage before sole Core transfer. Grant settlement and disposal remain checked and outside the gate. Ordinary Q0 and SQL0-Q0 request/result/cancel interfaces and separate static review remain intact; no copied scan/final-transfer implementation.

**TEST-A7849A04DE14814CBD84-R219-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Both ordinary and q0-read-extension Transaction clippy --all-targets with warnings denied passed. Targeted native Transaction tests: 5 unit tests and 4 compile-fail doctests passed, including the new aggregate row and scanner negative controls. Actual host aggregate data/permission/cancellation and other independent evidence recorded separately. Full acceptance and wider qualification NotRun.

This exact native volatile candidate changes no package edges, source formats, Core gate, external service, runtime activation or wider profile maturity. Earlier clauses remain authoritative outside this scoped refinement.


## Revision 220 — GROUP0 grouped owner integration

**REQ-A7849A04DE14814CBD84-R220-01.** The separate Q0GroupedAdapter/Q0GroupedEvaluator binds only the exact GROUP0 reviewed static specialization using the inherited Q0EnginePort and private binding class. No global aggregate result or projection review qualifies GROUP0. After complete current Security grouping/key/operand/derived-output admission, prepare MUST return charge-owned fixed measured group-table state on this exact attempt lineage before physical scan acquisition/mark_scan_started. Consume this state exactly once in the existing shared scan lifecycle; if scan or clock admission refuses before dispatch, checked disposal of the original prepared state is mandatory. Any impossible success without consuming the exact prepared state is refused and disposed. Query receives only the separate grouped lending row and comparison marker, never raw permit, physical count or final-gate callbacks. The grouped positional/result validation and nested disposal remain Query-owned; outer lineage, exact physical EOF/drain/current clock and one final seal remain shared Transaction/Core owners. Existing AGG0 and Q0/SQL/SDL paths preserve their distinct request, result and selected behavior.

**TEST-A7849A04DE14814CBD84-R220-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Selected actual grouped host and owner checks are recorded separately. Added compile-negative controls for unavailable physical count and private grouped lending-row construction. Full GROUP0 acceptance and wider runtime qualification NotRun.

This exact local candidate changes no package edges, source format, Core gate, external service or wider profile maturity. Earlier clauses remain authoritative outside this scoped refinement.


## Revision 220 — approved exact Q0-ORDER1 original owner handoff

**REQ-A7849A04DE14814CBD84-R220-02.** Q0OrderAdapter/Q0OrderEvaluator form a separately reviewed exact typed read and projection-only output path through the existing Q0EnginePort; Core checks distinct ordered static binding. All complete role checks and typed validation precede prepare_stage, which reserves fixed original stage capacity before any physical member borrow. The shared scan owner hands an opaque stage through exact physical EOF and checked drain; insufficient capacity, failed open, incomplete scan or clock refusal releases only the owned prepared/staged backing while preserving unresolved owner obligations. Successful stage leaves its Metadata read guard before Query's materialization, ensuring no descriptor/row source/scan is available to the sort; a newer writer can publish independently without replacing staged original rows. Post-drain materialization receives only a check-only original owner checkpoint and inert original attempt lineage; it consumes staged data. Final projection row width, outer and nested exact lineage and current owner conditions are checked outside the same existing Core sole transfer gate. Checked failure disposal and grant settlement remain shared, no alternate source/lifecycle/read, raw ownership or duplicate result publication. No SQL/SDL/grouped/generic sort semantics selected by ORDER1. Existing projection and aggregate callers continue through the same shared source helper with identity post-drain materialization; other package qualification remains independent.

**TEST-A7849A04DE14814CBD84-R220-02 (NotRun for full acceptance; scoped local evidence follows).** Selected Transaction q0-read-extension cargo check and all-target Clippy -D warnings passed, 5 unit and 5 compile-fail doctests passed. Actual ordered Query materialization and live owner integration are independently tested by the registered host; exact order, late failure, cancellation and transfer evidence recorded separately; broader NotRun.


### Joint Rev220 integration note

The GROUP0 and Q0-ORDER1 clauses above share the single inherited Transaction inventory/scan, explicit EOF, checked drain and Core transfer gate. The prechecked object selector now distinguishes Aggregate, Grouped and Ordered purpose variants without converting any one role to another. GROUP0 retains exact pre-scan charged preparation and single consumption; ORDER1 uses the distinct post-drain private materialization and cooperative current-attempt checkpoint. Each remains separately reviewed and activated, with no mixed request or new dependency.


## Revision 221 — SQL-J1 local reference owner implementation

**REQ-A7849A04DE14814CBD84-R221-01.** One reviewed JoinAdapter uses Q0EnginePort and the existing join-specific registered binding class: one original Read, attempt grant and lineage, both selected stable relation IDs prechecked before descriptor access. Resolve complete role field manifests; authorize both roles before value/type binding or any provider member count. Execution owns one private Scan Started state, exact completed child closure followed by original-pin no-members observation, original monotonic drain tick and existing Q0 seal. No second public query, new release gate, result slot, provider callback or raw member access. Query owns join truth semantics, alias/literal/type binding, role-specific output assembly and backed result validation.

**TEST-A7849A04DE14814CBD84-R221-01.** join_frozen_row_refunds_all_four_distinct_role_charges checks exact original attempt lineage and resource return for Equality, ON residual, WHERE and projection; actual two-role host integration must independently verify full EOF/drain, INNER/LEFT semantics, errors and final cancellation. Legacy fixture status unchanged.


## Rev221 — SDL-K1 transaction implementation

**REQ-A7849A04DE14814CBD84-R221-K1-01.** K1Adapter uses the original Core Q0EnginePort with distinct static point binding; no shared scan proof can satisfy it. Under original retained read pin and current authorization the evaluator binds the exact typed key only after descriptor check, reserves one charged native result cell, starts exactly one point child, and invokes native Get. Positive same-pin no-member cleanup and actual pin-clock observation precede point-resolved and point-child-drained witnesses. Seal consumes both; Core alone transfers. Checked disposal releases key/value, buffer, and grant on refusal/cancel; only positive drain attestation marks a failed child clean.

**TEST-A7849A04DE14814CBD84-R221-K1-01 (verifies REQ-A7849A04DE14814CBD84-R221-K1-01).** Exercise cancellation before point dispatch, during membership and after drain; transfer-won leaves published value intact. Wrong key or denied rights yields refusal; complete absent yields NotFound, never a Page or partial result. Independent final integration evidence is recorded in the separate verification register; hosted CI and production qualification remain NotRun.


### Joint Rev221 integration note

SQL-J1 and SDL-K1 remain separate, default-off statically reviewed roles on the same original Core transfer/cancellation gate. Join requires its exact same-pin left/right replay closure and may not substitute point evidence; K1 requires its exact single point child and may not substitute scan evidence. Both manifest feature selections can compile together without cross-admitting a request. No additional provider, publication gate, or dependency edge is introduced.

Rev221 R194 exact selector clarification: the request supplies only an inert stable ID and neutral syntax, not a raw-name ObjectRef. The trusted registered adapter checks current rights and retrieves the exact immutable descriptor by stable ID under the original captured Catalog cut; Model mints its opaque ObjectRef::Handle locally before Query receives any descriptor/key binding. No second lookup, caller-minted handle, or raw-name fallback is admitted. The handle is not returned to the requestor.


## Rev224 — D1C-ID1 transaction replay and stage prerequisite

**REQ-A7849A04DE14814CBD84-R224-01.** Selected create candidate validator checks exact mode3 original scoped key, TxID nonzero, ObjectID >=2; candidate only. No new reverse owner edge or durable adapter implemented from unqualified replay. Actual same-provider/fence adoption, typed schema/model/catalog apply and current durable authorization prerequisites still held.

**TEST-A7849A04DE14814CBD84-R224-01 (verifies REQ-A7849A04DE14814CBD84-R224-01).** Selected replay rejects invalid identity/duplicate scope, checked raw candidate cannot claim physical or logical receipt; prior live volatile/Q0 profiles unchanged. Exact local scoped evidence recorded separately; whole-provider and production qualification remain NotRun.


## Rev225 — selected D1C-ID1 candidate custody

**REQ-A7849A04DE14814CBD84-R225-01.** DurableCreateStage MUST authorize the exact current typed action before candidate key/names; compare independent candidate F/E/H and Catalog basis; admit privately typed Catalog descriptor only for the exact proposed candidate ID, then revalidate current security and cancellation. No provider call, durable receipt or canonical descriptor encoding. Actual recovered inventory adoption, native same-fence handoff, and typed descriptor canonical request encoder/recomputation remain required before live issuance.

**TEST-A7849A04DE14814CBD84-R225-01.** Pass: selected compilation and strict Clippy; typed preflight lifecycle/real native integration NotRun.


## Rev226 — canonical D1C create request and mutation binding

**REQ-A7849A04DE14814CBD84-R226-01.** The Stage owner MUST revalidate exact typed Catalog projection and Security authorization under the originating current attempt. Encode the complete descriptor through the approved Storage API/Encoding edge and exact D1C.1 request for selected proposed ObjectID, prior catalog epoch and StoreID-derived tenant, compare domain-separated digest with original key/digest before returning a private charged stage. Retain only canonical descriptor bytes; release request scratch. Inert encode_catalog_mutation revalidates attempt, same grant, exact reserved target 1, Bytes allocated-ID key, old version absent, inline canonical descriptor via WAL typed writer. No physical submit, burn, receipt or coherent installed authority. Explicitly held: durable owner adoption and publication.

**TEST-A7849A04DE14814CBD84-R226-01 (NotRun documentary status; actual local evidence separately tracked).** Actual Core/Registry+Security+Catalog+Transaction stage fixture recomputes exact KV digest and frame, rejects altered original digest, wrong scope/action, cancellation, incomplete inventory and duplicate name, relinquishes every charge; no frontier or H advance.


## Rev227 — exact cross-dispatch first closed-root owner

**REQ-A7849A04DE14814CBD84-R227-01.** The first closed-root coordinator MUST consume immutable charged original typed create stage, complete empty replay candidate, same-owner prepaid empty catalog candidate, and own the exact concrete provider/instance/reachable object for its lifetime. It must reject Stage physical submission, false genesis, mismatched current original request, policy/scope/ledger, stale phase, media, prefix or writer/object coordinate; reserve a checked original ID2 through actual typed WAL append with independent exact post-barrier written-prefix readback before advancing private H. Bind terminal to exact original TxID, prior reservation bytes, same physical object and newer physical sequence; preallocate typed catalog insertion and complete Begin/canonical mutation/Commit batch before single append. Recheck owner Authorization before submit. Only typed WAL positive barrier and written-prefix verification plus preallocated candidate install may expose private coherent F1/E1/H2 and exact historical candidate. Unknown or unproven cleanup retains original charges and fences; no retry/new original, stable ID issue or public receipt. A reserve-only unresolved owner cannot be settled as complete. Scope only explicit first fresh closed fixture; normal reopen adoption, arbitrary previous history, subsequent operations, ordinary read, external durable receipt and production media qualification remain held.

**TEST-A7849A04DE14814CBD84-R227-01 (NotRun design status; execution evidence tracked separately).** Linked actual cross-dispatch native fixture verifies independent exact reservation bytes and complete batch append, actual private root F/E/H, old cut preservation, and refusal of alternate, stale or incorrect original prefix. Selected regressions verify prior semantic candidate and structural proofs.


## Rev228 — successive exact creates and selected historical verification

**REQ-A7849A04DE14814CBD84-R228-01.** The selected same-instance active-segment create-only coordinator MUST preserve the exact committed private Catalog/Replay owners and complete verified WAL prefix across successive distinct originals. First reservation independently proves native published clean genesis before any submission. Next private Stage derives complete names from the owner inventory under current authorization, never accepts caller completeness or repeats original key; capacity preflight occurs before the next physical Reserve. Verify current exact prior terminal bytes/digest, writer/object/media and monotonic physical sequence; derive next allocation H, following physical ordinals and F/E with checked arithmetic, no semantic operation count cap or reset. Separate post-barrier full-prefix readback from candidate reconciliation and preallocated typed install; advance H without F/E on exact reservation, then advance F/E only after genuine full terminal and candidate install. Preserve old immutable catalog at prior cuts. No public receipt, row-only write, arbitrary-root adoption, abort/rotation or open authority. Known pending reservation or uncertain submission/cleanup remains fenced.

**TEST-A7849A04DE14814CBD84-R228-01 (NotRun documentary status; actual local execution separately registered).** Independent actual same native fixture exercises two distinct create stages, original reservations/typed terminal batches at ordinals 0..7, H3/F2/E2, old and new exact catalog cuts and duplicate original/name or stale prefix refusals; prior first-root and structural regressions preserved.

## Revision 229 — Closed native fixed-catalog row coordinator

**REQ-A7849A04DE14814CBD84-R229-01.** After a fully verified native create-only sequence, the local coordinator MAY consume its actual native port/instance/object, exact committed prefix and retained Catalog into the selected private row lane. Retain prior create outcomes separately without changing allocation coordinates. Initial Model is empty only because original known lane has no data effects. Current qualified implementation supports one final typed KV Put or Delete in a live Write dispatch, not semantic limits for general D1C. Require current original d1c.write digest, scope, exact canonical typed request, current authorized action/name/object bound to the actual Catalog private candidate, exact preceding WAL bytes and checked monotone sequence, current Model old position and changed value, prepaid row history/outcome, and independently verified typed WAL append plus physical prefix before installation. F advances once; E/H unchanged. All Model and outcome checks MUST precede physical token preparation; revalidate policy again immediately before append and explicitly dispose all original pre-submit tokens on refusal. WAL append Err means before possible provider submission; actual post-submit uncertainty is a checked Unknown stage, never an ordinary refusal. All conditional errors before submission refuse, after possible submission retain/fence original native and logical custody; no public Core receipt, no native row abort submit, no general relation/multiple-effect live adoption, no recovered/rotated writer or further Catalog changes within this lane. Earlier create functionality remains unchanged.

**TEST-A7849A04DE14814CBD84-R229-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R229-01).** Run native create sequence then original row Put, update, Delete under distinct live dispatches, verify historical private versions including tombstone, old position, duplicate original, stale expected position, no-op, wrong prefix/digest/permission and exact H/E retention. Native unknown after possible submit MUST preserve original and fenced owner, never a positive public result.

Design requirement and runtime evidence remain distinct. This append-only body does not activate any new production profile.

## Revision 230 — Atomic native fixed-catalog relation and mixed row batch

**REQ-A7849A04DE14814CBD84-R230-01.** Extend only the selected Rev229 private native row lane. The commit_row API MUST accept a nonempty canonical ordered set of final KV and Relation Put/Delete effects from the exact same current original request. No arbitrary count limit; checked counts, complete charged transient typed rows, original policy tokens, ordered Model views, and preallocated Model and outcome capacity govern admission. Obtain current per-object permission and compare supplied metadata with the actual retained Catalog before exposing prefix validation: exact stable object ID/name and descriptor epoch; for a Relation every ordered field ID, UTF-8 name, declared domain, nullability, and sole primary field identity. Decode complete canonical typed key and row, preserving all cells in owner field order and explicit Null. A Delete never decodes a value. Fail on malformed, duplicate, stale, denied, no-op or mixed Catalog effect without partially installing another effect. One Model batch against the same original base; one exact canonical WAL terminal and one row outcome at successor F; E/H unchanged. Revalidate every current per-effect policy token before preparing physical write and once more immediately before append; explicitly settle every transient/pre-submit candidate on refusal. Positive physical barrier still requires complete private Model install and checked disposal; any ambiguity fences original owner, history and outcome. The fixed Catalog transition, native row abort hold, public receipt hold, recovered/rotated writer hold and previous create lane remain unchanged.

**TEST-A7849A04DE14814CBD84-R230-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R230-01).** Use actual native active WAL after distinct Relation/KV creates; commit multiple final effects to both objects at one F. Preserve ordered typed integer/decimal/text/nullable cells and primary IDs; old snapshot sees neither new version, next cut sees all, delete installs tombstone, update requires exact old position. A denied object, altered descriptor field identity, late malformed cell, wrong digest, stale/no-op effect or inadequate grant MUST refuse the entire batch before physical append and settle every charge. Reopened independent typed recovery must show identical private effects and coordinates. Cancellation or provider Unknown after possible submission cannot yield publication or original key reuse. No public readiness is inferred from local tests.

The Rev229 single-KV positive subset remains preserved historically. This amendment extends the local candidate implementation scope, not production profile activation or public transaction outcome authority.

## Revision 231 — Current confirmed-cut owner-private typed Get

**REQ-A7849A04DE14814CBD84-R231-01.** The selected local native row coordinator MAY provide an owner-private point result only under a current Core Read attempt (no original write/retry, same ledger) and the exact retained current F/E/H. This is not an arbitrary historic query or public result authority. Pre-authorize requested name with DurableAction::Get before any Catalog lookup or disclosure, then bind actual exact object ID/name and descriptor epoch; verify all Relation field identities, declared domains, nullability and primary role against the actual immutable owner. Canonical key MUST decode in that exact domain. Require complete checked unsealed WAL prefix of exact previously installed extent, digest, terminal ordinal and F and native owner's independently verified current exact file bytes and same last successful barrier sequence; do not infer stability from caller digest alone. Verify both before lookup and after constructing the result. Model reads only current immutable private cut, no staged/future or recovered owner. Return Found with original visible committed position and independently charged typed value/complete ordered row, or true authorized NotFound for absent/tombstone. Denied/invalid/unsupported/canceled/corrupt/foreign is not NotFound. Null inside a typed row remains an actual field. Copy only from the same owner ledger; explicitly release original key and every copied nested charge on refusal, revalidate policy and cancellation before owner-local result, and retain original history untouched. No provider mutation, F/E/H advance, public result gate, historical query, cursor, or write recovery implied.

**TEST-A7849A04DE14814CBD84-R231-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R231-01).** Use private native actual Relation/KV Get on the same confirmed WAL/Model cut, exact wide Integer and Decimal/Text/Null fields and visible original positions. Authorized missing/deleted key results absent; wrong object/name/field/order/type, stale/future or altered physical prefix, changed sequence/foreign ledger, denied policy or cancellation refuse instead of absence; no copied nested charge leaks. Confirm original retained history remains after disposing private copy.

The documented requirement and actual runtime evidence are distinct; this amendment preserves prior bodies and adds no public profile activation.

## Revision 232 — Current confirmed-cut owner-private typed Scan first page

**REQ-A7849A04DE14814CBD84-R232-01.** The selected local native row coordinator MAY provide one private bounded ascending Scan page under a current exact Core Read attempt and distinct DurableAction::Scan right; Get, Commit or a raw page size cannot imply permission. Reuse the exact current F/E/H, current incarnation/ledger, immutable Catalog/name/object/ordered descriptor identity and independent complete native confirmed WAL prefix checks of Rev231 before and after Model selection/copy. Lower inclusive and upper exclusive bounds MUST be independently exact complete typed canonical keys. Model owns current visible versions, latest tombstone suppression, declared-domain key comparison (not raw CV1 frame order), equal range empty, reversed range InvalidValue, positive requested page and explicit has-more proof. No arbitrary semantic key/page count limit; checked grants and actual visible owner entries govern storage. Copy only the returned immutable live keys and complete typed values/rows with original visible positions to an independently charged private result; retain exact owner history and settle all transient bounds, borrowed reference envelope, nested scalar backing and result envelope on every refusal or cancellation. Revalidate exact current action and native prefix immediately before owner-local result. A denied object, bad bound, incomplete/changed prefix or exhausted/canceled copy is an error, never a successful empty/partial page. A has-more result is private truncation evidence only, not a pinned opaque authenticated cursor or proof of public read/result publication. This method accepts no raw after bound. Existing current Get remains private and same scope. Public read sessions, write-overlay scans, opaque continuation/resume, history queries and recovered writer remain held.

**TEST-A7849A04DE14814CBD84-R232-01 (NotRun; verifies REQ-A7849A04DE14814CBD84-R232-01).** Exercise actual native current mixed Relation/KV history with authorized ascending signed Integer, Text and Bytes domain ordering, tombstone suppression, exact live original positions, bounded first page with and without has_more, equal/reversed/typed invalid bounds, malformed prefix, distinct Scan vs Get authorization, cancellation and insufficient grant with all charges settled. After any valid page disposal, original history and F/E/H remain unchanged. Compile-negative private result construction; no public opaque cursor capability.

This append-only design adds owner-private candidate scope only. Runtime evidence, public result publication and full profile qualification remain distinct.

## Rev255 — selected exact private create owner retirement

**REQ-A7849A04DE14814CBD84-R255-01.** Under private-staging-retirement-fixture, retain the exact actual successful terminal Core child sequence alongside existing physical coordinates and prefix digest. A retire_for_inspection call MUST borrow the original Option-held coordinator and verify the live selected cleanup-only Core permit, lineage, exact latest original operation (StoreID, scope, window, kind, key, digest, child), complete known private Catalog and replay, no staged/reserved/uncertain work, exact terminal position/location and scan of complete unsealed prefix. Refusal before consumption leaves original Option and Native object untouched. On acceptance take the exact coordinator once and invoke the trusted concrete owner's consuming physical drain callback on the actual Native object, not copied path/ID. A callback error MUST retain original logical replay/Catalog charges unresolved; no reusable object/receipt is returned. Only known physical drain success allows checked disposal of the known private logical inventory. Core retains its original DecidedUnpublished child and Registry claim; this seam is not fresh writer admission, public visibility, ordinary settlement or production authority. The callback's returned inert evidence is not autonomous verification of physical truth: concrete Native independently checks last physical origin, original object/fence and actual retained bytes.

**TEST-A7849A04DE14814CBD84-R255-01.** Selected actual owner fixture must exercise exact cleanup permit and prior-prefix mismatch preserving original slot, exact Native object consumption, original physical drain success and retained Core claim. Callback uncertainty must not permit repeated consumption or claim transfer. Tests for production-qualified writer handoff remain NotRun.

## Rev258 — exact original logical dependency disposal evidence

**REQ-A7849A04DE14814CBD84-R258-01.** Under selected private-staging-settlement-fixture, retire_for_inspection_with_disposition MUST derive exact inert original instance projection from the actual original private Catalog custody and retain checked charged immutable original key and complete physical prefix before invoking the existing exact cleanup-only original coordinator consumption. Return PrivateOriginalLogicalDrain only after actual concrete Native consuming callback positively succeeds and all original private Catalog/replay resources dispose with checked accounting, as already required by original retire_for_inspection. Retain full original scope revision, StoreID/provider/generation and exact child sequence, original request window/key/digest, typed actual terminal tx/object/commit position/WAL writer/object/ordinal, F/E/H, exact context/full prefix/digest/extent as evidence. No caller labels, synthetic plan, replay-only observation or retroactive marker is sufficient. Pre-effect refusal retains original coordinator and releases candidate marker buffers; post-consumption unknown retains original unresolved logical debt and marker charges without producing positive disposition. No reissue, writer, receipt or ordinary Core/Registry release; only the separately selected S2 owner retirement protocol can consume this private marker.
