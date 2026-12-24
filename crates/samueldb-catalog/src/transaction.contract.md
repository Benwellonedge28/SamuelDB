---
document_id: "SDB-DOC-F801630D54F40DAD4578"
title: "Rust contract: crates/samueldb-catalog/src/transaction.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 12
package_revision: 232
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-catalog/src/transaction.rs"
contract_level: 4
design_path: "crates/samueldb-catalog/src/transaction.contract.md"
implementation_path: "crates/samueldb-catalog/src/transaction.rs"
parent_contract: "docs/implementation/crates/catalog.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F801630D54F40DAD4578-9E73E878F3","REQ-F801630D54F40DAD4578-53D0C7ED15","REQ-F801630D54F40DAD4578-R149-01","REQ-F801630D54F40DAD4578-R149-02","REQ-F801630D54F40DAD4578-R156-01","REQ-F801630D54F40DAD4578-R159-01","REQ-F801630D54F40DAD4578-R160-01","REQ-F801630D54F40DAD4578-R223-01","REQ-F801630D54F40DAD4578-R225-01","REQ-F801630D54F40DAD4578-R226-01","REQ-F801630D54F40DAD4578-R227-01","REQ-F801630D54F40DAD4578-R228-01","REQ-F801630D54F40DAD4578-R232-01"]
test_ids: ["TEST-F801630D54F40DAD4578-2B1D6194EB","TEST-F801630D54F40DAD4578-9F652EF53E","TEST-F801630D54F40DAD4578-36E14C9B42","TEST-F801630D54F40DAD4578-R149-01","TEST-F801630D54F40DAD4578-R149-02","TEST-F801630D54F40DAD4578-R156-01","TEST-F801630D54F40DAD4578-R159-01","TEST-F801630D54F40DAD4578-R160-01","TEST-F801630D54F40DAD4578-R223-01","TEST-F801630D54F40DAD4578-R225-01","TEST-F801630D54F40DAD4578-R226-01","TEST-F801630D54F40DAD4578-R227-01","TEST-F801630D54F40DAD4578-R228-01","TEST-F801630D54F40DAD4578-R232-01"]
referenced_requirement_ids: ["F14","F73"]
prior_document_sha256: "dd9a6081d20c27becd71c023bcf590f3f73143ed6bb0082691e36b804c69f55d"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3c5ed33052453c04cd470ce97ec6ddad114fddde17643191638b29f21f30fa09"
paired_requirement_tests: [{"requirement":"REQ-F801630D54F40DAD4578-R149-01","test":"TEST-F801630D54F40DAD4578-R149-01","status":"NotRun"},{"requirement":"REQ-F801630D54F40DAD4578-R149-02","test":"TEST-F801630D54F40DAD4578-R149-02","status":"NotRun"},{"requirement":"REQ-F801630D54F40DAD4578-R156-01","test":"TEST-F801630D54F40DAD4578-R156-01","status":"NotRun"},{"requirement":"REQ-F801630D54F40DAD4578-R159-01","test":"TEST-F801630D54F40DAD4578-R159-01","status":"NotRun"},{"requirement":"REQ-F801630D54F40DAD4578-R160-01","test":"TEST-F801630D54F40DAD4578-R160-01","status":"NotRun"},{"requirement":"REQ-F801630D54F40DAD4578-R223-01","test":"TEST-F801630D54F40DAD4578-R223-01","status":"NotRun"},{"requirement":"REQ-F801630D54F40DAD4578-R225-01","test":"TEST-F801630D54F40DAD4578-R225-01","status":"NotRun"},{"requirement":"REQ-F801630D54F40DAD4578-R226-01","test":"TEST-F801630D54F40DAD4578-R226-01","status":"NotRun"},{"requirement":"REQ-F801630D54F40DAD4578-R227-01","test":"TEST-F801630D54F40DAD4578-R227-01","status":"NotRun"},{"requirement":"REQ-F801630D54F40DAD4578-R228-01","test":"TEST-F801630D54F40DAD4578-R228-01","status":"NotRun"},{"requirement":"REQ-F801630D54F40DAD4578-R232-01","test":"TEST-F801630D54F40DAD4578-R232-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-catalog/src/transaction.rs

**SDL-W1 seam:** SDL-W1 CREATE produces a proposed D1C descriptor. It never allocates caller-supplied physical IDs or changes catalogue epoch outside an accepted transaction. [Write design](../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-catalog/src/transaction.rs` · **Owner:** [catalog authority](../../../docs/implementation/crates/catalog.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F73](../../../docs/implementation/features/F73.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized CatalogDelta with expected epoch and dependency proofs → staged descriptor effects for the transaction authority.

This file operates inside the catalog boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Recheck current epoch and descriptor generations at the serialized decision and publish catalog and row effects through the same WAL outcome.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
A stale epoch needs a fresh authorized plan, whereas an uncertain durable decision requires Resolve rather than restaging.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Two deltas prepared at epoch 8 cannot both publish as if based on epoch 8, and a failed publication exposes no new descriptor.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## OFF1 schema cutover authority (R066)

Publish retired IDs (nonreusable), active generation and approved mapping atomically. Serialize activation and write terminal decisions; older staged writes must not publish under the new fence. Devices not yet admitted do not hold cutover open.

## Commit-aligned online index cutover (R070)

Serialize full cutover at exact coverage W and publish descriptor/root plus post-W maintenance role in one decision. Ordinary replacement closes stale generation admission; integrity quarantine separately revokes use of enrolled executions. Do not reclaim until actual scoped leases and recovery references release.

## Exact-cut materialized view selection (R075)

View refresh CAS binds expected generation, predecessor coverage frontier, source domain and staged exact manifest. Publish root/stripes, descriptor and applied frontier atomically. A late stale worker cannot replace a newer active frontier or transplant compaction bytes under an older identity.

## Attribute provenance and reclassification (R079)

Publish attribute registry or classification change, scoped audit and invalidation frontier atomically. Lost acknowledgement resolves same generation; no duplicate activation or return to old rule.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ExclusiveWriter, CapturedBase and FrozenCreateRequest; output StagedSingleDDL or known local/durable disposition from the owning coordinator, never a publication by this module. Verify writer/scope, one create/no row mutations and catalog epoch; in D1C bind replay key/digest and reserved target. Rejected staging leaves earlier admissible state intact; uncertain durability follows coordinator fencing. Fixture: CreateKV alone can stage; CreateKV plus Put cannot share first-profile DDL batch.

## Paired interface R091 · J06

[Integration rule J06](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j06) · [Counterpart](../../../crates/samueldb-catalog/src/version.contract.md).

J06 consumer of catalog/version. Recheck expected epoch and writer scope at authoritative decision; in D1C freeze single allowed create with no row writes and preserve replay proof ownership. Only a known commit advances catalog coordinate. Fixture: qualified successful creation publishes reserved successor; canceled or durable abort leaves prior catalog epoch unchanged.

## Implementation acceptance R096-QUERY-02

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C02 no mixed mode DDL. Under the same isolated D1C writer scope, stage a single valid CreateKV and complete through normal replay-keyed durable decision. In control try to stage Put in the same create batch before decision, then abandon the private batch; Put is refused by profile and there is no mixed catalog+data terminal, shadow descriptor or advanced catalog epoch. Retain original DDL receipt and exact created descriptor only for the known committed request.

## End-to-end schedule R099-Q02-3

[Implementation schedule Q02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q02) · [Step 1](../../../crates/samueldb-catalog/src/version.contract.md#end-to-end-schedule-r099-q02-1) · [Step 2](../../../crates/samueldb-schema/src/field.contract.md#end-to-end-schedule-r099-q02-2). Documentary acceptance only; not executed.

Q02/3 authority-owned decision. Submit independently admitted single qualified create with replay identity, exact frozen layout and expected epoch, not row mutations. Valid known outcome atomically installs catalog epoch 2 and associated receipt, with commit coordinate from owner. Control fence after staging and before known decision: no invented advancement/abort or speculative retry, follow governing ownership and unknown-outcome behavior.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For synthetic D1C capture frozen one-create request, exact replay scope, observed durable terminal proof, catalog/data coordinates and publisher-visible descriptor. Independent replay verifies one committed creation/receipt with no user-row mutations. Interrupt after append with uncertain barrier: known catalog epoch must not advance on guess, abort or retry cannot be fabricated, and any contradictory second outcome blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Keep catalog transaction-side module within allowed core/schema/types/error edges: accept scoped proposed delta and validated decision evidence, prepare private immutable descriptor candidate, and leave serialized commit authority to existing coordinator interface. Do not add catalog-to-WAL/transaction implementation edge to obtain a terminal receipt; uncertain or missing outcome stays fenced and may not publish or retry offsets as fresh work.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

When the coordinator supplies verified durable create decision and matching expected epoch/replay scope, publish exact descriptor and associated receipt under existing authority. If append/barrier outcome remains unknown, fence affected writer and retain unresolved reservation according to physical ownership; report uncertainty through coordinator, not guessed abort, catalog epoch advance or new replay attempt. Release only proven-returned staging resources.

## Master clause reconciliation R119 M09-013

[Pinned master clause M09-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L371-L371) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-013). Reviewed-partial; design only, runtime NotRun.

Freeze typed catalog-side mutation basis and expected counter/generation inside the common owner commit attempt rather than opening an independent catalog transaction. Synthetic first D1C single-create remains separate from row-only writes even if both use same stable schema roles. A mixed batch or changed expected metadata is rejected before an authority claim, and uncertain terminal cannot become a speculative catalog publish.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V required for staging exactly one create and exposing it only via coordinator-owned in-process publication. LV2 coherent epoch/frontier and rejection of DDL-plus-data mixture under same writer are minimum runtime evidence. Missing coherent known effect keeps activation gated or returns scoped refusal; no simulated WAL or receipt. D1C one-create replay identity, barrier decisions and checkpoint metadata are separately qualified by synthetic durable profile.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Keep this module as catalog-side proposal/decision consumption over core/schema/types/error, not dependency on transaction coordinator implementation, log driver or consensus backend. Existing coordinator owns authoritative writer fencing, decision and receipts. If a matching decision cannot be proved, stop publication and preserve unknown/ownership semantics; staged descriptor helper cannot substitute for a commit engine.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Capture phase order for standalone qualified CreateRelation, settled owner decision, published descriptor and returned volatile frontier, then run same writer with mixed DDL-plus-Put attempt. Independent schedule predicts no mixed durable or volatile success; failing staged call cannot make a row visible or mint replay receipt. Include transcript of expected old pin versus new pin and actual call/resource counters, distinguishing refused mixed stage from any later intentional standalone creation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L29: OFF1 schema cutover authority (R066) | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R108 | Review section |
| Data model | L29: OFF1 schema cutover authority (R066) | Review section |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L81: Failure decisions R112 | Review section |
| Serialization | L31: literal candidate | Review context |
| Compatibility | L93: Release qualification relevance R122 | Review section |
| Observability | L69: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: Commit-aligned online index cutover (R070) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F801630D54F40DAD4578-9E73E878F3 | 14 | requirement_group |
| REQ-F801630D54F40DAD4578-53D0C7ED15 | 19 | requirement_group |
| TEST-F801630D54F40DAD4578-2B1D6194EB | 24 | evidence_group |
| TEST-F801630D54F40DAD4578-9F652EF53E | 69 | evidence_group |
| TEST-F801630D54F40DAD4578-36E14C9B42 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Input: authorized exclusive writer, captured base root and expected catalog epoch, frozen single-create delta, applicable dependency witness and exact decision basis. Output: private StagedSingleDDL or coordinator-issued result/projection; catalog-side proposal consumption over core/schema/types/error is not the transaction crate implementation.

Controlling and related design paths: [catalog.md](../../../docs/implementation/crates/catalog.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [407-r065-d1c-catalog-receipt-reconciliation.md](../../../docs/implementation/407-r065-d1c-catalog-receipt-reconciliation.md) · [version.contract.md](version.contract.md) · [validation.contract.md](validation.contract.md) · [object.contract.md](object.contract.md).

### Normative behaviour and paired verification

**REQ-F801630D54F40DAD4578-R149-01.** MUST ensure first G1-V/D1C create is only staged operation, revalidate scope/current writer/expected epoch and descriptor eligibility through coordinator before decision, and bind proposed successor to same candidate. No mixed DDL/data batch, no catalog-created independent commit/WAL admission and no prior-reader half-published descriptor.

**TEST-F801630D54F40DAD4578-R149-01 (NotRun; verifies REQ-F801630D54F40DAD4578-R149-01).** NotRun: prepare CreateKV alone at epoch 3, attempt Put in same batch; mixed call refuses without admitting its row and no independently published descriptor. With independently authorized fresh single-create basis, coordinator makes one volatile switch; previous pinned reader sees prior epoch 3 and new reader sees root/epoch 4. No durable receipt in G1-V.

**REQ-F801630D54F40DAD4578-R149-02.** MUST preserve definitive pre-publication refusal versus certain published result versus unresolved durable decision. In D1C require matching owner-issued terminal evidence/replay scope, prior epoch and encoded descriptor binding; unknown append/barrier fences affected writer and retains unresolved ownership for original resolution. A stale epoch needs fresh authorized preparation, not reusing uncertain key or minting receipt.

**TEST-F801630D54F40DAD4578-R149-02 (NotRun; verifies REQ-F801630D54F40DAD4578-R149-02).** NotRun: under separately qualified D1C mode 2, simulate admitted create epoch 2 with lost durable terminal reply; no exposed descriptor or success inferred at catalog boundary while uncertain, no fresh mutation. Original scoped resolution proving exact committed identity yields one install and matching receipt from owner; mismatch in digest/epoch refuses. Compare counters and uncertain reservation handoff.

### Applicability and open decisions

G1-V owner decision is volatile only, no WAL, exported retry identity or durable receipt; D1C durable behavior only under separately qualified owner proof. Catalog never imports concrete transaction, storage or WAL implementation.

**Open before D4:** Open: concrete admitted callback/evidence port, actual decision synchronization, D1C replay/fencing and reservation-release proof. No public ABI frozen.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### G1-V ID reservation and publication separation

The exclusive writer supplies current authorized create scope and captured expected catalog epoch to the catalog-owned logical-ID boundary. Catalog consumes provisional identity values according to object_id and object, preserving the allocation cursor independent of the writer overlay and immutable catalog root. Before issuing any identity, reject an already nonempty writer stage, unsupported create, stale expected epoch, malformed spec or absent authorization; resource checks precede the specific reservation. If a private create candidate subsequently fails or is aborted, discard candidate effects and resources only; never rewind or reuse issued ID values. This changes no published catalog epoch, root, data frontier or name registry. Commit installs that exact frozen descriptor at its single coherent successor switch only via the coordinator-owned G1-V decision. Candidate identity issuance, skipped/burned IDs and publication are not interchangeable counters. Txn/cursor identity allocation remains separate transaction/MVCC ownership. D1C replay identity, WAL and uncertain durable decisions remain governed by their own admitted path.

Controlling design references: [object_id.contract.md](object_id.contract.md) · [object.contract.md](object.contract.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [version.contract.md](version.contract.md).

**REQ-F801630D54F40DAD4578-R156-01.** MUST preserve owner-issued identity consumption independently of rollbackable descriptor effects and advance published catalog coordinates only through known volatile coordinator publication.

**TEST-F801630D54F40DAD4578-R156-01 (NotRun; verifies REQ-F801630D54F40DAD4578-R156-01).** NotRun: at epoch/frontier (0,0), stage CreateKV with object ID 2 and cancel before switch; no object visible and same root/counters. Reattempt eligible same name via new writer, receive ID 3; commit yields exactly (1,1), name once. Verify no hidden catalog entry for ID 2 and no D1C receipt.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### Reservation order follows catalog version evidence (R157)
Apply catalog/version REQ-874CC0537DBD7B0FBCFB-R149-01 before the R156 object allocator issue boundary: check the same authorized expected epoch plus representable successor under the exclusive writer, and required coordinator successor witness. Known stale/exhausted successor is ineligible before allocation or name consumption. Once a candidate ObjectID is issued and burned, later failure discards unpublished descriptor/name/storage reservations only, not the allocation cursor. Catalog never substitutes a new descriptor or authorizes commit; the coordinator still publishes exactly one coherent known volatile decision or no effect. Cross-reference the object_id R157 owner case rather than duplicate acceptance fixtures.

Controlling design references: [version.contract.md](version.contract.md) · [object_id.contract.md](object_id.contract.md) · [object.contract.md](object.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Scope: synthetic G2-D1C mode 2 only. Preserve all G1-V semantics and the assigned on-disk encoding. This design adds no authority, source dependency, format ID or runtime evidence.

Controlling design references: [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md).

**REQ-F801630D54F40DAD4578-R159-01.** MUST distinguish mode 2 descriptor staging and verified terminal commit; only matching durable owner evidence permits publishing a one-step successor epoch with its descriptor. A G1-V staged or process-local result grants no durable commit or lookup receipt.

**TEST-F801630D54F40DAD4578-R159-01 (NotRun; verifies REQ-F801630D54F40DAD4578-R159-01).** NotRun: install a candidate from prior E=2 and lose the reply before proof of terminal durability. Do not display E=3 or synthesize receipt; qualify same admitted replay identity against durable owner evidence before resolution.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Candidate D1C-ID1, provisional fresh-store mode 3 only; synthetic, not activated. Mode 1, mode 2 preassigned fixtures, G1-V, and all existing encodings and fixtures remain unchanged. This adds no dependency edge or authority.

Controlling design references: [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md).

**REQ-F801630D54F40DAD4578-R160-01.** MUST stage entire descriptor before requesting terminal commit and distinguish reservation, abort and commit. Only exact terminal authority installs descriptor and epoch; reserve-only preserves frontier/epoch, returns no terminal receipt and requires same-key resolution or fenced unknown.

**TEST-F801630D54F40DAD4578-R160-01 (NotRun; verifies REQ-F801630D54F40DAD4578-R160-01).** NotRun: At epoch E=0 and frontier 0 preserve a reachable reservation without TxBegin. Reopen with empty logical catalog and H=2; matching replay key does not allocate or manufacture abort; mismatching digest conflicts.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-F801630D54F40DAD4578-R223-01.** Explicit volatile allocator profile guard preserves prior behavior and refuses using a durable or other context for rollbackable volatile ID allocation. Actual immutable descriptor staging and mode3 terminal publication remain held until separately admitted reservation, commit and owner root evidence.

**TEST-F801630D54F40DAD4578-R223-01 (verifies REQ-F801630D54F40DAD4578-R223-01).** Original volatile tests; d1c selected compilation and guard verification, no mode3 allocation receipt or publication claimed. Actual integrated evidence is recorded separately.


## Rev225 selected D1C-ID1 authority prerequisite

REQ-F801630D54F40DAD4578-R225-01: The separate durable scope MUST use the original Core open instance, root, store, provider, generation, scope and current request ledger. Preparation MUST bind exact original d1c.create key, digest, window and child; validate complete reported name inventory and exact typed creation; refuse duplicate names, malformed inventory, stale epoch, missing coverage and unsupported keys before a private candidate is returned. H+1 is arithmetic only. The exact fields and key bytes remain charged and must be released or transferred by their owner. Raw metadata cannot authorize publication; committed descriptor projection remains held until nonforgeable owner proof exists.

TEST-F801630D54F40DAD4578-R225-01: Exercise selected profile and prior independent profiles, including scope mismatch and incomplete/invalid observation controls applicable to this owner. Exact local run evidence is retained separately; full durable integration and physical recovery acceptance remain NotRun.


## Rev226 — private typed descriptor projection

**REQ-F801630D54F40DAD4578-R226-01.** Expose exact ordered typed descriptor inputs only under the original current Stage or Write permit, checked successor catalog epoch, original ledger, and projected sequential nonzero field IDs. Relation primary identity is exact and nonnullable admitted key; KV has no primary. Borrow the candidate and attempt; no byte encoding, logical installation, issued ObjectID, or receipt. The coordinator must revalidate at use boundaries.

**TEST-F801630D54F40DAD4578-R226-01 (NotRun in design; verifies REQ-F801630D54F40DAD4578-R226-01).** Independently exercise current Core owner private relation and KV candidate descriptor projection; exact user candidate 2 and successor epoch 1, literal names and FieldIDs in creation order, verified primary/nullable/type code; deny foreign/expired attempt and preserve original H/F/E. Recover actual encoding golden bytes through Encoding/Transaction integration rather than duplicate the codec here. Actual local verification separately registered.


## Rev227 — private original custody and historical candidate inventory

**REQ-F801630D54F40DAD4578-R227-01.** MUST capture original Stage/Write child and dispatch; exact-origin revalidation compares both and capture phase. A later Reserve/Commit/Write revalidation compares exact live original owner/scope/instance/ledger/key/window/digest, monotone child or later same-child dispatch; not a stage-token, durable reserve, terminal, or installation proof. Private closed-create candidate inventory starts with inert genesis F0/E0/H1, checks full prior coordinates and unique exact ID/name/original key+window, prepaid capacity, and checked successor before exposing private exclusive append token. Installation moves ownership only into preallocated storage with no allocations, updates planned coordinates together; failed preparation returns original charged candidate, discard keeps root unchanged, uncertainty preserves original nested charges. History inventory retains exact typed entries, historical cut hides later entries; no positive committed descriptor exists and no actual provider or recovery qualification. Closed create lane only: allocation holes, row effects and imported history remain held.

**TEST-F801630D54F40DAD4578-R227-01 (NotRun in design; verifies REQ-F801630D54F40DAD4578-R227-01).** Actual static Core bound owner verifies same dispatch rejected for later carry, foreign original rejected, later exact original accepted while old stage revalidation refuses; pre-submit discard preserves coordinates, two typed private candidate additions, historical cut and future refusal, exact prepaid capacity refusal with returned original; policy/ledger remain owner-bound. Full terminal owner adoption and public historical read NotRun. Actual scoped local verification separately registered.


## Rev228 — private typed history and successive create inventory

**REQ-F801630D54F40DAD4578-R228-01.** MUST derive next private create name inventory from every actual retained candidate entry under exact owner and ledger, with charged borrowed exact UTF-8 names, exact ID and creation epoch. Independent prepaid capacity refusal before possible reserve; recheck append slot. Every failed inventory walk after allocation explicitly settles its exact temporary retained backing. Historical private descriptor validates exact originating owner and ledger; no fabricated durable installed authority.

**TEST-F801630D54F40DAD4578-R228-01 (NotRun in design; verifies REQ-F801630D54F40DAD4578-R228-01).** Actual Core fixture checks successive privately installed relation and KV from scoped inventory, old root historical discipline, capacity precheck, exact names, and short-work refusal after allocation with successful explicit cleanup. Actual multi-create durable transaction owner evidence separately registered. Actual scoped local evidence separately registered.

## R232 cancellable owner-private descriptor lookup and terminal negative fence

REQ-F801630D54F40DAD4578-R232-01: `DurableCatalogCandidate::candidate_at_with_cancel` MUST preserve the original exact instance, provider, tenant/client scope, original resource ledger, cut and logical ID checks of the private historical lookup. Cancellation is polled before, during and after its charged inventory walk; cancelled or stale scope cannot return absence or an object. The candidate MUST enter a one-way negative-only unresolved latch before fencing nested entries and outer retained backing. All candidate lookup, inventory, capacity and preparation entry points must reject unresolved custody even if the retained inventory is empty and no descriptor iteration would have touched Resource accounting. Private append refuses unresolved state and returns original prepared custody unchanged. The latch is not an authorization fact or public durable evidence; raw coordinates remain inert diagnostics. No new package, type, dependency or mode.

TEST-F801630D54F40DAD4578-R232-01 (NotRun): Actual live Core owner creates an empty prepaid Catalog, observes ordinary exact absence, fences it, and attempts same-original point (both entry points), name inventory and capacity. Every attempted use refuses and ledger release/admission/snapshot cannot attest cleanup. Cancellation refuses a live exact pre-authorized descriptor walk. Verify earlier committed candidate lookup and rows remain unchanged on ordinary successful path. Distinguish narrow private inventory from durably recovered/public Catalog authority.

## Rev255 — private latest-create cleanup identity comparison

**REQ-F801630D54F40DAD4578-R255-01.** validate_retirement_owner MUST compare the exact original Catalog binding to the supplied Core cleanup-only identity (instance, StoreID, scope, provider qualification and generation), exact same charged inventory ledger, original latest private create window/key/digest and successor coordinates. Reject unresolved, empty, mismatching or foreign inventory. This read-only comparison exposes no descriptor, grants no cleanup or writer authority and does not prove physical drainage, terminal publication or current writer permission. Transaction separately verifies its exact terminal child and prior scan. No new dependency or format.

## Rev258 — exact original retired identity projection

**REQ-F801630D54F40DAD4578-R258-01.** retirement_identity MUST perform existing complete exact original private Catalog cleanup comparison (actual original root, lease, provider, StoreID, scope revision, latest prepared create window/key/digest, exact coordinates and charged ledger) before returning only an inert same-instance root projection from the actual original Catalog owner. Raw IDs or equal labels MUST NOT create the projection. The projection retains neither Catalog entries nor authorization; Transaction's selected positive actual retirement and Core/Registry settlement own subsequent state transitions.

## R261 — fixed post-stage recovered Catalog
**REQ-F801630D54F40DAD4578-R261-01.** The selected private recovered Catalog MUST bind the exact fresh Registry root, instance, provider, generation, settlement, child, current post-stage Core permit and grant lineage. Construction only in Recovery; validation for exact Recovery or Retirement. Require F=E+1 and H=E+1, prior create F=E, exact complete contiguous allocations 2..H and original terminal identity, latest original digest/key and unique names/transactions. Descriptor shape retains exact typed sequential fields, one admitted nonnullable primary or KV key/value type, exact canonical descriptor and operation identity; no re-creation/reservation/ID issuance. Transaction independently authenticates bytes, actual complete descriptor and allocation census, decoded types and original outcome from current observed WAL before these neutral projections are accepted. Catalog does not own WAL encoding, physical barrier, authorized Model serving or policy. Keep retained nested buffers checked, release on pre-install refusal; uncertainty irreversibly fences this local object and all nested charge. Getter data are private diagnostic projections, never absence, public disclosure or next-stage authority. No new wire format.
**TEST-F801630D54F40DAD4578-R261-01 (design NotRun).** Actual static owner linked positive and altered/omitted/reordered roster/field/coordinate/stale/grant controls; distinguish actual linked evidence from local unit regression in the separate register. Strict Clippy and selected/default-off graph. Production and public activation remain NotRun.
