---
document_id: "SDB-DOC-D1B98881B6EEF0A138D3"
title: "Rust contract: crates/samueldb-catalog/src/validation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 252
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-catalog/src/validation.rs"
contract_level: 4
design_path: "crates/samueldb-catalog/src/validation.contract.md"
implementation_path: "crates/samueldb-catalog/src/validation.rs"
parent_contract: "docs/implementation/crates/catalog.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D1B98881B6EEF0A138D3-9E73E878F3","REQ-D1B98881B6EEF0A138D3-53D0C7ED15","REQ-D1B98881B6EEF0A138D3-R149-01","REQ-D1B98881B6EEF0A138D3-R149-02","REQ-D1B98881B6EEF0A138D3-R161-01","REQ-D1B98881B6EEF0A138D3-R216-01","REQ-D1B98881B6EEF0A138D3-R251-01","REQ-D1B98881B6EEF0A138D3-R252-01"]
test_ids: ["TEST-D1B98881B6EEF0A138D3-2B1D6194EB","TEST-D1B98881B6EEF0A138D3-045C4D0ACB","TEST-D1B98881B6EEF0A138D3-FCECD3959D","TEST-D1B98881B6EEF0A138D3-R149-01","TEST-D1B98881B6EEF0A138D3-R149-02","TEST-D1B98881B6EEF0A138D3-R161-01","TEST-D1B98881B6EEF0A138D3-R216-01","TEST-D1B98881B6EEF0A138D3-R251-01","TEST-D1B98881B6EEF0A138D3-R252-01"]
referenced_requirement_ids: ["F14","F73"]
prior_document_sha256: "877a4f7df24a9e2cec9d92f0901cd9c13b1cadc5063b1989d1061b90fe24fd7c"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3aaffd86459db5726232a3d18e47bd8ccfd24697084e05866d4cc14530c10447"
paired_requirement_tests: [{"requirement":"REQ-D1B98881B6EEF0A138D3-R149-01","test":"TEST-D1B98881B6EEF0A138D3-R149-01","status":"NotRun"},{"requirement":"REQ-D1B98881B6EEF0A138D3-R149-02","test":"TEST-D1B98881B6EEF0A138D3-R149-02","status":"NotRun"},{"requirement":"REQ-D1B98881B6EEF0A138D3-R161-01","test":"TEST-D1B98881B6EEF0A138D3-R161-01","status":"NotRun"},{"requirement":"REQ-D1B98881B6EEF0A138D3-R216-01","test":"TEST-D1B98881B6EEF0A138D3-R216-01","status":"NotRun"},{"requirement":"REQ-D1B98881B6EEF0A138D3-R251-01","test":"TEST-D1B98881B6EEF0A138D3-R251-01","status":"NotRun"},{"requirement":"REQ-D1B98881B6EEF0A138D3-R252-01","test":"TEST-D1B98881B6EEF0A138D3-R252-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-catalog/src/validation.rs

**D1C seam:** Checks must cover unique IDs/names, known field types and primary-key invariants on input, and contiguous epochs plus creation positions starting from the restored checkpoint. Do not consult an index as a substitute for required catalog records. [D1C specification](../../../docs/implementation/71-d1c-catalog-records.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-catalog/src/validation.rs` · **Owner:** [catalog authority](../../../docs/implementation/crates/catalog.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F73](../../../docs/implementation/features/F73.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped typed input, expected schema/profile and epochs → accepted checked record or rejection

This file operates inside the catalog boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check lengths, domains, permissions and state prerequisites before effecting call; never add implied conversion

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidInput, Inexact, Unsupported or Denied as owner contract

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Schema epoch drift, forbidden field and over-bound input each refuse without staging mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## D1C descriptor-to-receipt reconciliation (R065)

Given mode-2 validated immutable descriptors, derive the exact §72 logical create preimage from prior epoch, the reserved-target Put, absent old version and original encoded descriptor/ID. Bind StoreID/TenantID, return scoped position/digest to verifier. Never synthesize a terminal receipt.

## Attribute provenance and reclassification (R079)

Validate immutable field ID and exact canonical type of each registered policy dependency. Same displayed name and shape under new identity cannot satisfy old compilation proof.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input VerifiedD1CCheckpoint and CoveredFrontier; output SemanticallyQualifiedCatalog under D1C only. Validate reserved target and class plus tenant/ID/name, then order decoded epochs in checked scratch, require contiguous epochs and strictly increasing creation positions, and reconcile rows and receipts before becoming a trusted base. Release scratch on refusal; no ordinary readiness. Fixture: epochs 1,2 with ordered positions pass; 1,3 fails even if each record is well-formed.

## Paired interface R093 · Q11

[Integration rule Q11](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q11) · [Counterpart](../../../crates/samueldb-schema/src/constraint.contract.md).

Q11 producer of catalog-side descriptor witness for typed relation constraint staging. Verify reserved catalog authority, descriptor shape and coherent cut/epoch before passing frozen logical roles; witnesses do not certify any candidate row. Fixture: valid non-null key descriptor can qualify; duplicate field IDs refuse even if descriptor bytes individually decode.

## Implementation acceptance R094-QUERY-03

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A03 restart dependency order. Build a synthetic verified checkpoint with descriptor epoch 1 created at position 3 and one live row at position 4 referring to it. Admit catalog/row projection jointly. Change only row position to 3 and recompute the fixture's local structural evidence; semantic validation refuses because creation was not strictly earlier. Record qualified base identity only for first fixture; neither case activates writable recovery by structural proof alone.

## End-to-end schedule R098-Q02-1

[Implementation schedule Q02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q02) · [Step 2](../../../crates/samueldb-schema/src/validation.contract.md#end-to-end-schedule-r098-q02-2) · [Step 3](../../../crates/samueldb-catalog/src/catalog.contract.md#end-to-end-schedule-r098-q02-3). Documentary acceptance only; not executed.

Q02/1 catalog-before-rows. Synthetic D1C checkpoint C has immutable descriptor R created at position 4 with exact ordered fields k:Integer nonnull, cost:Decimal nullable and scoped catalog epoch 1, plus row at 5. Verify declared reserved target, scope and contiguous epoch before supplying descriptor witness. Malformed/unknown required descriptor refuses C; no replay-ready claim from raw frame checks. Retain private validation evidence, not new durable receipt.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For synthetic D1C, collect verified descriptor epochs, creation commit positions, reserved target and required base readiness disposition. Independent checker sorts decoded logical epochs and validates exact contiguous coverage and strict row-after-creation relation. Well-formed row at same commit position as its descriptor, detached typed descriptor or missing receipt reconciliation cannot yield a trusted base; readiness there blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Use allowed core/schema/types/error inputs to validate exact reserved catalog identity, descriptor shape, chronological epoch cover and cut consistency before trusting decoded records. Receive checked recovery/terminal evidence from owning orchestration rather than depending on physical replay implementation. Return immutable catalog validation witness for validated overlay or readiness; missing required descriptor or receipt reconciliation stops recovery, never infer metadata from rows.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A verified synthetic D1C descriptor at creation position 4 with compatible live row at 5 may pass semantic catalogs/rows validation once complete recovery and receipt evidence match. A row at 4 or required descriptor absent blocks trusted-base adoption by recovery owner. Release validation scratch, keep prior authoritative checkpoint view; retry only after newly verified recovery evidence, never by synthesizing missing descriptor or accepting raw proof hashes.

## Master clause reconciliation R120 M09-071

[Pinned master clause M09-071](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L454-L454) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-071). Reviewed-partial; design only, runtime NotRun.

A recovery candidate covers catalog roles and model data with shared source scope, checkpoint class and exact recorded coordinates; neither typed decoder nor matching counts certifies joint evidence. Validate each required referenced descriptor was known at the appropriate recorded cut and reconcile receipts before accepting normal read exposure. An incomplete or contradictory catalog cannot be reconstructed from observed rows during ordinary recovery.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V requires coherent typed descriptor/key/epoch checks supporting LV2–LV3, not recovery-record parsing. Synthetic durable D1C separately requires class/target, original descriptor creation positions, contiguous epoch and receipt reconciliation before checkpoint or ordinary durable readiness. Recovery owner blocks on absent semantic evidence; may not treat valid bytes or passing volatile fixtures as startup proof.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use allowed core/schema/types/error interfaces to validate scoped descriptor semantics from recovery/transaction owner's supplied coverage. Catalog does not read replay streams independently, choose checkpoints or synthesize receipts from logical root. Missing required descriptor, mismatched creation ordering or unverified coverage denies ordinary readiness; retained prior authority belongs to owner, not fallback reconstruction from rows.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For volatile gate verify coherent logical catalog witness: table descriptor admitted under selected owner root and correct epoch, exact associated row binding, and refusal when root/epoch swapped. Independent witness combines actual descriptor projection and original tuple positions, not provider bytes. Separately qualified synthetic D1C checkpoint/control must verify creation strictly before row version, required catalog completeness and matching receipt evidence; no recovery readiness from volatile test.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L3: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L47: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D1B98881B6EEF0A138D3-9E73E878F3 | 14 | requirement_group |
| REQ-D1B98881B6EEF0A138D3-53D0C7ED15 | 19 | requirement_group |
| TEST-D1B98881B6EEF0A138D3-2B1D6194EB | 24 | evidence_group |
| TEST-D1B98881B6EEF0A138D3-045C4D0ACB | 61 | evidence_group |
| TEST-D1B98881B6EEF0A138D3-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Input: scoped typed descriptor/expected profile and epoch plus authoritative recovery/transaction coverage when applicable. Output: validated staged logical descriptor or semantically qualified D1C catalog base witness; catalog validates logical shape/identity/ordering only, consumes rather than creates recovery or receipt authority.

Controlling and related design paths: [catalog.md](../../../docs/implementation/crates/catalog.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [407-r065-d1c-catalog-receipt-reconciliation.md](../../../docs/implementation/407-r065-d1c-catalog-receipt-reconciliation.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [object.contract.md](object.contract.md) · [version.contract.md](version.contract.md) · [transaction.contract.md](transaction.contract.md).

### Normative behaviour and paired verification

**REQ-D1B98881B6EEF0A138D3-R149-01.** MUST validate authorized scope and profile before protected input, bound/decode exact qualified shape then verify unique IDs/names, roles, logical type and primary rules, expected captured root/epoch and completeness. No index or user key can substitute for missing authoritative descriptor; release validation scratch without affecting prior valid state.

**TEST-D1B98881B6EEF0A138D3-R149-01 (NotRun; verifies REQ-D1B98881B6EEF0A138D3-R149-01).** NotRun: valid one-field Integer nonnullable keyed relation under coherent G1-V tuple qualifies staged logical candidate; swap root/epoch, omit primary, duplicate IDs or give unsupported type; reject each before publishable candidate, unchanged active catalog and no partial resource charge left held.

**REQ-D1B98881B6EEF0A138D3-R149-02.** MUST for D1C mode 2 require reserved target and class agreement, tenant/key/object binding, exactly one live descriptor per positive contiguous epoch 1..manifest epoch with strictly increasing creation positions within manifest frontier, rows referencing descriptors created strictly before row positions and complete receipt/preimage reconciliation prior to trusted-base adoption. Missing or unexplained records block ordinary readiness; do not reorder physical storage or synthesize a receipt.

**TEST-D1B98881B6EEF0A138D3-R149-02 (NotRun; verifies REQ-D1B98881B6EEF0A138D3-R149-02).** NotRun: recovered manifest epoch 2/frontier 6 with descriptors at positions 2 and 5, matching owner receipts and associated live row at position 6 qualifies semantic witness. Substitute epoch sequence 1,3, class/target mismatch, duplicate descriptor, row at position 5 for second descriptor, or wrong original digest: refuse each base adoption and leave prior trusted state unchanged.

### Applicability and open decisions

G1-V validates immutable logical descriptors only, not WAL/segment/receipt bytes. D1C mode 2 recovery evidence requires separately qualified complete chain and owner decision; catalog does not select checkpoint or replay.

**Open before D4:** Open: exact validated record representation and bounded scratch-sort/accounting, real owner-issued recovery proof and independently executed fixtures; no new physical format or receipt authority.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Synthetic D1C-ID1 mode 3 only. No profile activation, new dependency edge or independent receipt authority. Prior profiles unchanged.

Controlling design references: [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [transaction.contract.md](transaction.contract.md).

**REQ-D1B98881B6EEF0A138D3-R161-01.** MUST split private preflight (captured scope, epoch, proposed typed object/layout, bounds) from terminal decision qualification (same frozen exact original operation scope/digest/TxID/ObjectID and verified durable reservation witness). Private validation yields no authority; terminal mismatch leaves original reservation consumed without publishing a descriptor.

**TEST-D1B98881B6EEF0A138D3-R161-01 (NotRun; verifies REQ-D1B98881B6EEF0A138D3-R161-01).** NotRun: Attach a valid reservation for operation A/ID ...02 to byte-compatible descriptor prepared for operation B. Refuse terminal publication; original H burn is unchanged and no scope detail is disclosed to B.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.

## Revision 216 — exact static context remains inline

**REQ-D1B98881B6EEF0A138D3-R216-01.** Expanded native reviewed descriptor provenance MUST remain in the original checked KV TypeContext without adding an uncharged allocation, erasing authority identity, or changing semantic validation. Catalog keeps the fixed native stack enum inline; the narrowly scoped large-enum lint exception documents this intentional layout, not a general suspension of safety checks. No new capacity ceiling or public authority.

**TEST-D1B98881B6EEF0A138D3-R216-01 (NotRun; verifies REQ-D1B98881B6EEF0A138D3-R216-01).** Rebuild the exact Q0 and ordinary G1-V selections under strict Clippy and run existing Catalog/schema preflight and host KV/regression tests. Evidence is in the separate register, not hosted qualification.


## R251 New-store exact structural mapping prerequisite

**REQ-D1B98881B6EEF0A138D3-R251-01.** Per Doc79 R250 ImportNewStore, require independently expected exact ImportMappingScope == proposed, both typed Core StoreId values distinct, exact independent source/target inventory store labels, source cut and source catalog epoch (epoch <= cut), independently expected target catalog epoch, nonzero selected archive/extent evidence labels. These are inert logical comparisons, not validated source archive or freshness. D1C exact six declared scalar domains mapped in closed Relation and KV shapes only; no references, extensions, external objects or other models are interpreted by this cell (explicit Unsupported). Source and target object inventories and mapping length must match over the explicitly selected inventory, including zero if both empty. Object labels nonreserved >=2, descriptor epochs positive; exact source and target descriptor epochs <= independently expected corresponding catalog epochs; unique source and target descriptor epochs and object bijection in their own store. Doc71 D1C Create admits exactly one live descriptor per positive catalog epoch; this selected subset permits gaps without claiming full inventory coverage. Equal numeric local IDs in two different StoreIDs are legal, never proof of borrowed authority; target allocation freshness remains independently issued. Exact typed field IDs scoped by corresponding object pair, nonempty relation with total unique explicit field bijection, exactly one primary, unchanged declared types, nullability and primary roles; no display-name inference, casts, defaults or optional substitutions. KV requires identical exact key/value declarations and supported key type with no field map. Canonical output is source object ascending unsigned big-endian ID, then source field ascending ID within each object. Input inventory enumeration is not target row layout order; actual target schema/ordinal and native row reconstruction remain owner prerequisites. Complete input extent (native fixed entry sizes, nested field specs/mappings), checked aggregate sizes, per-visit work and cancellation, prepaid retained vectors before output construction, checked bounded writes and explicit independent known cleanup on every validation refusal. No arbitrary semantic cap; O(O² + sum(F²)) metered scans over exact input, not comparator callbacks or unmetered sorting. Output owns inert complete object/field plan under original Resource ticket and provides exact scope plus checked field slices and explicit release. No mapping hash/serialization format invented; current grant/export/import, archive full inventory/authentication, independently minted target identity and actual target owner commit/readback, cross-model references, typed source row copying and real target receipts remain independently held. Source operation logs, WAL, aborts, allocation high-water, runtime credentials and old receipts cannot enter mapping or new target runtime.

**TEST-D1B98881B6EEF0A138D3-R251-01 (NotRun; verifies REQ-D1B98881B6EEF0A138D3-R251-01).** Independent literal unsigned 128-bit maximum, different enumeration same exact output, equal local labels across stores and reused field labels under separate parents, foreign or changed source/target/cut/extent/catalog epochs and stale target descriptor epoch beyond independent target bound, same StoreID, duplicate/collapsed object or field, missing/extra/unmapped, duplicate epoch, incompatible type/null/primary or unsupported model and KV key, cancellation and early/late Work/Input/Memory/Retained resource refusal with zero known released ledger; exact empty inventories. No target mutation or production evidence. Actual selected local source evidence recorded separately.


## R252 Actual independent target Catalog staging prerequisite

**REQ-D1B98881B6EEF0A138D3-R252-01.** Preserve the qualified R251 structural mapping boundary and Doc79 R250 mode distinction. An actual retained detached B1 source verified by Backup under independent exact footer, raw extent digest and typed complete selected object inventory supplies only original immutable source descriptor and canonical row/key values. The original live source database must not be needed; exact retained source must remain independently recheckable before and after target work. The isolated target Native fixture provisions a wholly fresh physical namespace under a distinct independently specified test StoreID, fresh writer/client/operation identities and actual Checkpoint manifest/Native CurrentDescriptor genesis encoders; no source Store.meta, CURRENT, WAL, old grants, outcome ledger or receipts copied. Registry/Core and Security retain original separate local target context. Derive exact relation creation declarations from source descriptor in explicitly selected declaration order; expected target request bytes remain inert until actual target ordinary local Create prepare, Reserve and Commit reach private native terminal installation. Read actual already allocated target Catalog descriptor/object/epoch/fields from its qualified private candidate. Validate an explicit source-ID to actual target-ID mapping against independently expected target catalog epoch 1; equal local numeric IDs across different source/target StoreIDs are not shared identity or allocation authority. Decode source key and row via exact owner codec, map explicit parent-scoped field identities into actual target declaration order, encode under the actual target descriptor and independently decode the new immutable target row request. In the exact two-field fixture compare all canonical scalar bytes, not just limb magnitude. Hold the original Core DecidedUnpublished disposition after actual Create; never convert it into Completed or mint a new attempt/ordinary row release by assumption. The typed row proposal is explicitly disposed without submission. A subsequent row attempt must refuse before dispatch; independent read-only native reopen counts only the exact fresh reservation+Create batch, no imported row/outcome terminal. Original source stays intact and independently rechecks. No public writer handle, globally qualified StoreID issuance, actual full import, production authority, copied receipt, source replay, row commit or source/target shared atomicity. No Catalog source or Cargo graph change for this linked qualification.

**TEST-D1B98881B6EEF0A138D3-R252-01 (NotRun; verifies REQ-D1B98881B6EEF0A138D3-R252-01).** Actual detached source B1 F6/E2/H4, complete selected relation old version6 with wide Integer 9007199254740993 and Decimal 12.3, independently fresh target genesis and actual Catalog Create F1/E1/H2. Verify exact adopted target descriptor and field binding; new canonical target row preimage independent expected operation/namespace, no source receipt, no later dispatch or write; physical target reopen four exact WAL records, source archive recheck unchanged after target. Literal source vector control remains separate from real qualified detached source. Actual source-linked host and lint evidence separately recorded.
