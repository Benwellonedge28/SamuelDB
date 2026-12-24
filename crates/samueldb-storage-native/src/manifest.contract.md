---
document_id: "SDB-DOC-6908BE8955DC34063280"
title: "Rust contract: crates/samueldb-storage-native/src/manifest.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 225
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-native/src/manifest.rs"
contract_level: 4
design_path: "crates/samueldb-storage-native/src/manifest.contract.md"
implementation_path: "crates/samueldb-storage-native/src/manifest.rs"
parent_contract: "docs/implementation/crates/storage-native.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6908BE8955DC34063280-813FFB0E44","REQ-6908BE8955DC34063280-6D2BA34116","REQ-6908BE8955DC34063280-R151-01","REQ-6908BE8955DC34063280-R151-02","REQ-6908BE8955DC34063280-R159-01","REQ-6908BE8955DC34063280-R160-01","REQ-6908BE8955DC34063280-R161-01","REQ-6908BE8955DC34063280-R163-01","REQ-6908BE8955DC34063280-R224-01","REQ-6908BE8955DC34063280-R225-01"]
test_ids: ["TEST-6908BE8955DC34063280-A2E94225D0","TEST-6908BE8955DC34063280-C5E10E3BB0","TEST-6908BE8955DC34063280-D1764D4AC7","TEST-6908BE8955DC34063280-R151-01","TEST-6908BE8955DC34063280-R151-02","TEST-6908BE8955DC34063280-R159-01","TEST-6908BE8955DC34063280-R160-01","TEST-6908BE8955DC34063280-R161-01","TEST-6908BE8955DC34063280-R163-01","TEST-6908BE8955DC34063280-R224-01","TEST-6908BE8955DC34063280-R225-01"]
referenced_requirement_ids: ["F09","F11"]
prior_document_sha256: "0d82298669a335bdeede60ecbcab59559d05eed019689f2be97bc31364aacd6e"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e7e680e5995ba3e2619129a9b10a0b10c65270f0207ddb1a98e86afd5f3e03b4"
paired_requirement_tests: [{"requirement":"REQ-6908BE8955DC34063280-R151-01","test":"TEST-6908BE8955DC34063280-R151-01","status":"NotRun"},{"requirement":"REQ-6908BE8955DC34063280-R151-02","test":"TEST-6908BE8955DC34063280-R151-02","status":"NotRun"},{"requirement":"REQ-6908BE8955DC34063280-R159-01","test":"TEST-6908BE8955DC34063280-R159-01","status":"NotRun"},{"requirement":"REQ-6908BE8955DC34063280-R160-01","test":"TEST-6908BE8955DC34063280-R160-01","status":"NotRun"},{"requirement":"REQ-6908BE8955DC34063280-R161-01","test":"TEST-6908BE8955DC34063280-R161-01","status":"NotRun"},{"requirement":"REQ-6908BE8955DC34063280-R163-01","test":"TEST-6908BE8955DC34063280-R163-01","status":"NotRun"},{"requirement":"REQ-6908BE8955DC34063280-R224-01","test":"TEST-6908BE8955DC34063280-R224-01","status":"NotRun"},{"requirement":"REQ-6908BE8955DC34063280-R225-01","test":"TEST-6908BE8955DC34063280-R225-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-native/src/manifest.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-native/src/manifest.rs` · **Owner:** [storage-native authority](../../../docs/implementation/crates/storage-native.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F11](../../../docs/implementation/features/F11.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified candidate and A/B slot evidence select a recoverable manifest authority.

This file operates inside the storage-native boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Confirm store lineage, parity and identity, exact reachable members, and independently known required frontier. Missing required higher-generation members quarantine; only provider-proven incomplete candidates with all previously required history can leave older authority eligible.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
AuthorityUnknown fences writes when a newer established descriptor is invalid.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Present valid generation 8 plus independently established but unreadable generation 9; refuse selecting 8.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## D1C slot and rooted object selection (R061)

Given exact selected mode-2 bootstrap, read candidate A/B descriptors under stable root identity; validate parity/monotonic generation and independently established authority, then verify referenced manifest, catalog/row/outcome objects plus sealed and active WAL descriptors. Required new authority with missing member is not permission to fall back to a valid old slot. An old slot can be selected after interrupted replacement only when recovered authority evidence proves required history preserved. Manifest publication uses one expected-generation comparison, temp write, file barrier, authorized parity replace and directory barrier as specified by D1C. Do not choose files by name, freshness or readable content. Unreferenced stages confer no authority. Fixture higher valid descriptor with a missing required outcome object quarantines and leaves all files unchanged.

## Restart-safe rewrap runs (R072)

Freeze ordered scoped object/wrapper references from an admitted source manifest, with original wrapper generations and complete membership proof. A changed object at the same locator is not the old entry. Record proof from authoritative ancestry before classifying exact live prior reference as superseded or removed.

## Repair against the authoritative root (R077)

Preserve exact winning manifest as compare basis even when required members are torn. Log scoped damage classification without exposing ordinary Ready. Neither an older readable root nor a complete-looking unpublished stage may become authority by availability.

## Verified WAL and checkpoint replay boundaries (R079)

Preserve the selected authenticated higher authority when a required member fails; do not choose older readable state. Correlate damage by exact digest and dependencies, not file names.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input qualified bootstrap and independently established expected root/fence; output one verified selected descriptor or isolation evidence. Parse bounded object table, require unique identities across kinds and exact ordered sealed references, then verify active identity separately from immutable members. Own reference pins only under selected scope and release private candidates on refusal, retaining current required history. Manifest with a valid sealed member and distinct active pair passes; reusing the active pair as an immutable descriptor refuses.

## Paired interface R091 · H04

[Integration rule H04](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h04) · [Counterpart](../../../crates/samueldb-storage-native/src/segment.contract.md).

H04 consumer of storage-native/src/segment: match candidate's exact scope, kind, identity, measured length and existing full-object digest against required membership; verify member installation/barriers under expected root before selecting new authority. Missing required current member does not permit choosing a readable predecessor merely to pass verification. Fixture a valid object body with a digest computed over payload only cannot qualify under complete-file digest contract; drain unowned staging without dropping unresolved evidence.

## Implementation acceptance R094-STORAGE-04

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate ROOT-INSTALL: qualify exact frozen immutable object closure, then authorize expected generation/fence and named slot/parent publication barriers. Fault after slot write but before parent barrier acknowledgment: retain selected and candidate dependencies while independently resolving original attempt; report no retirement. Only after proven qualified result may current generation advance. Mutation of expected root during staging refuses rather than re-labeling staged descriptor.

## End-to-end schedule R098-S03-1

[Implementation schedule S03](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s03) · [Step 2](../../../crates/samueldb-storage-native/src/recovery.contract.md#end-to-end-schedule-r098-s03-2) · [Step 3](../../../crates/samueldb-recovery/src/analysis.contract.md#end-to-end-schedule-r098-s03-3). Documentary acceptance only; not executed.

S03 root selection, phase 1: provide authenticated/qualified current D1C descriptor g+1 and readable predecessor g, then corrupt required g+1 member before opening. Retain exact selected-root identity and report damaged requirement; no fallback selection merely because g is intact. Control all required g+1 object identities/closure qualify. Private parse buffers drain; selected scope and unresolved proof pins remain protected.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: build the qualified native F1/D1C physical-selection seam, tracing independent expected-root, expected predecessor and scoped referenced members. Fixture authenticated newer descriptor has missing required object and older descriptor still complete. Independent oracle expects newer required-damage classification and no fallback/mutation, even if row digest appears healthy. No normal Ready, repair side effect or private stage disposal during unresolved selection.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: consume qualified native file/segment/object evidence and named storage-api/platform publication guarantees. Build a private expected-predecessor successor, verify all immutable membership and selected-slot conditions, and return physical publication/unknown evidence to existing owners. Never introduce a dependency on WAL replay or transaction crates; their typed decision interpretation occurs later. Required missing bytes and a readable older slot cannot justify substitution of established newer authority.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Failure-decision sheet: Private candidate verified but not installed permits only known-private candidate cleanup after borrower drain; older selected root remains authoritative. Slot/namespace outcome unknown retains both required predecessor and candidate evidence until original exact authority resolves. Confirmed newer selected root with damaged required member isolates that newer authority rather than reviving readable predecessor. Native provider reports physical facts; recovery owns logical readiness.

## Master clause reconciliation R118 M12-006

[Pinned master clause M12-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L616-L616) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m12-006). Reviewed-partial; design only, runtime NotRun.

A D1C candidate whose sealed-chain entries refer to the same object-table member more than once must fail membership verification before authority comparison, even when every individual lookup and length/digest check succeeds. The ordered sealed chain is not a bag of valid files. Retain prior exact authority when rejection is proved private; unreadable current authority is not thereby repaired by any complete candidate.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: D1C physical authority selection requires exact bootstrap scope, authoritative descriptor/slot ancestry, required object closure and known publication context. Candidate member verification permits inspection only. Unreadable required object of newer established authority or unknown slot result blocks ordinary release; protect exact predecessor/candidate dependencies and do not choose older readable root as fallback.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: approved platform and StoragePort provide exact file/namespace proofs; encoding and native member helpers supply manifest bytes/role validation. Recovery, WAL and transaction do not become native manifest dependencies; decision/receipt info is physical referenced evidence here. Missing or damaged required member leaves current selected scope unqualified; native manifest cannot infer logical readiness or choose older root.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-MANIFEST-PARITY, NotRun: derive expected selected slot and exact root/lineage/member inventory independently from synthetic bootstrap fixture; keep predecessor readable and fault one mandatory outcome member of established newer descriptor. Reviewer requires exact damage bound to newer identity and no selection of predecessor. Compare unchanged source byte hashes and dependency pins after refusal. The readable older root is not a substitute even with same logical cut.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R112 | Review section |
| Serialization | L101: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R122 | Review section |
| Observability | L67: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6908BE8955DC34063280-813FFB0E44 | 12 | requirement_group |
| REQ-6908BE8955DC34063280-6D2BA34116 | 17 | requirement_group |
| TEST-6908BE8955DC34063280-A2E94225D0 | 22 | evidence_group |
| TEST-6908BE8955DC34063280-C5E10E3BB0 | 67 | evidence_group |
| TEST-6908BE8955DC34063280-D1764D4AC7 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Qualified bootstrap, exact admitted root/fence, independently required frontier and bounded candidate slot/member evidence yield verified physical descriptor selection or isolation; manifest bytes do not decide logical replay.

Controlling and related design paths: [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

### Normative behaviour and paired verification

**REQ-6908BE8955DC34063280-R151-01.** MUST validate store lineage, generation/parity and unique scoped object identities across roles; verify all exact immutable referenced members and distinct active identity, not directory-discovered files, before returning selected physical descriptor.

**TEST-6908BE8955DC34063280-R151-01 (NotRun; verifies REQ-6908BE8955DC34063280-R151-01).** Construct exact candidate with sealed references S1,S2 and separately reachable active A, then alias active descriptor to sealed S2 under matching length; reject alias even with individually valid frame bytes; unlisted readable orphan supplies no authority (NotRun).

**REQ-6908BE8955DC34063280-R151-02.** MUST preserve required current/higher-generation authority when one member missing or unknown; never choose older readable root solely for readability. Only provider-proven incomplete candidate outside required history can leave verified predecessor eligible, under exact slot and barrier protocol.

**TEST-6908BE8955DC34063280-R151-02 (NotRun; verifies REQ-6908BE8955DC34063280-R151-02).** Higher generation G2 is required, one referenced member missing; older G1 remains complete. Isolate, no fallback/truncate. Separate uninstalled candidate G3 proven incomplete outside required history with all required G2 closure verified leaves G2 eligible under controlling rule; physical result still not Ready or logical frontier (NotRun).

### Applicability and open decisions

D1/D1C authority slots and native physical identity only; recovery checks logical history, coordinator decides effects; protected freshness from separate authorized P1R1 authority.

**Open before D4:** Qualified target slot/rename+barrier and exact D1 field/role fixtures, crash qualification and recovery handoff remain NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Applies only to the selected local synthetic G2-D1/D1C provider profile. No implementation, capability qualification, physical guarantee, new format field, or change to G1-V follows.

Controlling design references: [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-6908BE8955DC34063280-R159-01.** The manifest port MUST leave incumbent selection unchanged or unresolved until the exact successor reachability and same-slot/root publication evidence qualify; do not return candidate authority on a path receipt alone.

**TEST-6908BE8955DC34063280-R159-01 (NotRun; verifies REQ-6908BE8955DC34063280-R159-01).** NotRun: Stage parity slot B with a valid manifest but omit the required barrier for a newly reachable member. Neither candidate adoption nor rewriting the older slot qualifies.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-6908BE8955DC34063280-R160-01.** Native manifest selection MUST accept mode3 coverage only through the exact verified outcome object and verified reachable history, including reserve-only position zero; clean genesis is the only verification path to missing OutcomeRef with H=1. Older selection cannot bypass omitted allocation evidence.

**TEST-6908BE8955DC34063280-R160-01 (NotRun; verifies REQ-6908BE8955DC34063280-R160-01).** NotRun: Use a reserve-only position-zero candidate lacking the outcome object and an older readable slot without a verifiable required suffix. Refuse adoption of either as a substitute, retain H evidence.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Existing wording verify mode3 allocation coverage could place logical H reconstruction inside native storage despite dependency ceiling. Clarification applies to the proposed synthetic D1C-ID1 profile only; no new formats or changes to mode1/2 or G1-V.

Controlling design references: [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-6908BE8955DC34063280-R161-01.** Native manifest MUST report physical selected slot, referenced exact immutable member/role and namespace/file proof under the original qualified scope. Acceptance of mode3 as writable MUST additionally consume exact owner-coordinated OutcomeRef and complete reachable allocation-coverage qualification; native layer MUST NOT decode or reconstruct logical H, admission or receipt authority, synthesize or drop missing OutcomeRef, or import WAL, Recovery or Transaction to do so. Unresolved membership/coverage keeps incumbent or unresolved selection without activation.

**TEST-6908BE8955DC34063280-R161-01 (NotRun; verifies REQ-6908BE8955DC34063280-R161-01).** NotRun: Provide physically readable manifest at position0 with reserve history and wrong/missing outcome member. Physical/readiness stages remain separate and ordinary writes denied. Physically valid correct member without owner's complete coverage proof cannot authorize mode3. Verified clean genesis exception uses exact owner proof, never position0 alone.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Authenticate/qualify and match only within selected profile; protected custody/checkpoint evidence cannot substitute for qualified exact allocation-root coverage. Retain separate barriers and outcomes in any later explicitly approved design.

Controlling design references: [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-6908BE8955DC34063280-R163-01.** Manifest selection MUST reject mixed candidate/profile relationships before projecting root, logical frontier or allocation proof; older matching entries cannot bypass uncertainty.

**TEST-6908BE8955DC34063280-R163-01 (NotRun; verifies REQ-6908BE8955DC34063280-R163-01).** NotRun: Archived manifest advertises same logical frontier but independently sourced protected scope and different store allocation ledgers. No root published, fallback manifest selection or WAL reclaim.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 224 — Exact plain native physical fixture implementation

**REQ-6908BE8955DC34063280-R224-01.** Exact full F1 Manifest descriptor/storage identity and payload digest, checked object and sealed count/extent, sorted unique typed physical pairs, exact sealed descriptors and predecessor relationships, active separate. Outcome reference must name exact outcome object unless clean genesis structural shape; position-zero non-genesis absent outcome refuses. Structural view alone cannot qualify retained allocation/terminal coverage or publish non-genesis.

**TEST-6908BE8955DC34063280-R224-01 (verifies REQ-6908BE8955DC34063280-R224-01).** Exact true clean genesis fixture and wrong digest/CRC; non-genesis position-zero absence refused despite valid F1 and digest. Observed scoped local evidence is separately recorded. Production/host qualification, generic reopen/rotation and hosted CI remain NotRun.


## Revision 225 — Original prefix and physical reopen/staging prerequisite

**REQ-6908BE8955DC34063280-R225-01.** Verified structural manifest exposes exact predecessor digest, active predecessor and checked original sealed object descriptors/first-last commit coordinate/previous digest, allowing physical reopen/immutable staging checks without granting semantic terminal or outcome coverage. Candidate retains existing checkpoint position/catalog/policy and all prior exact object and sealed history references; successor predecessor and prior seal bytes must match.

**TEST-6908BE8955DC34063280-R225-01 (verifies REQ-6908BE8955DC34063280-R225-01).** Actual fresh header-only candidate physically stages new required outcome-shaped member, new writer header and next immutable manifest without altering CURRENT; non-genesis position-zero missing actual outcome ref refuses. Actual scoped local evidence is recorded separately; production/host qualification, positive non-genesis slot publication and writable reopen remain NotRun.
