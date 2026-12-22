---
document_id: "SDB-DOC-EF43C6D266191A5DB0D1"
title: "Rust contract: crates/samueldb-model/src/key_value/entry.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 194
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/key_value/entry.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/key_value/entry.contract.md"
implementation_path: "crates/samueldb-model/src/key_value/entry.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EF43C6D266191A5DB0D1-8BCC922F12","REQ-EF43C6D266191A5DB0D1-666DC17444","REQ-EF43C6D266191A5DB0D1-R153-01","REQ-EF43C6D266191A5DB0D1-R153-02","REQ-EF43C6D266191A5DB0D1-R155-01","REQ-EF43C6D266191A5DB0D1-R155-02","REQ-EF43C6D266191A5DB0D1-R161-01","REQ-EF43C6D266191A5DB0D1-R194-01"]
test_ids: ["TEST-EF43C6D266191A5DB0D1-80F3EC842C","TEST-EF43C6D266191A5DB0D1-8DBAC4B228","TEST-EF43C6D266191A5DB0D1-36E14C9B42","TEST-EF43C6D266191A5DB0D1-R153-01","TEST-EF43C6D266191A5DB0D1-R153-02","TEST-EF43C6D266191A5DB0D1-R155-01","TEST-EF43C6D266191A5DB0D1-R155-02","TEST-EF43C6D266191A5DB0D1-R161-01","TEST-EF43C6D266191A5DB0D1-R194-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P031","P051","P099"]
prior_document_sha256: "843c01426f0424f3a1b83121255ef5ced6e6b6f5d3d0fc5b2fc4bb27ee0b1448"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dc89b3e88eacbf6a9e4ea44a345fa379075933d2ae571fc6c339a04b5d7a59c1"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-EF43C6D266191A5DB0D1-8BCC922F12","REQ-EF43C6D266191A5DB0D1-666DC17444"],"dependency":["TEST-EF43C6D266191A5DB0D1-36E14C9B42"],"verification":["TEST-EF43C6D266191A5DB0D1-36E14C9B42"]}}
paired_requirement_tests: [{"requirement":"REQ-EF43C6D266191A5DB0D1-R153-01","test":"TEST-EF43C6D266191A5DB0D1-R153-01","status":"NotRun"},{"requirement":"REQ-EF43C6D266191A5DB0D1-R153-02","test":"TEST-EF43C6D266191A5DB0D1-R153-02","status":"NotRun"},{"requirement":"REQ-EF43C6D266191A5DB0D1-R155-01","test":"TEST-EF43C6D266191A5DB0D1-R155-01","status":"NotRun"},{"requirement":"REQ-EF43C6D266191A5DB0D1-R155-02","test":"TEST-EF43C6D266191A5DB0D1-R155-02","status":"NotRun"},{"requirement":"REQ-EF43C6D266191A5DB0D1-R161-01","test":"TEST-EF43C6D266191A5DB0D1-R161-01","status":"NotRun"},{"requirement":"REQ-EF43C6D266191A5DB0D1-R194-01","test":"TEST-EF43C6D266191A5DB0D1-R194-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
---

# Rust contract: crates/samueldb-model/src/key_value/entry.rs

**Revision 045 P031:** [Candidate refinement](../../../../docs/implementation/278-p031-kv-conditional-batch.md). Existing authority remains controlling.

**Revision 042 P051:** [Candidate refinement](../../../../docs/implementation/220-p051-sdl-conditional-kv.md). Existing authority remains controlling.

**Revision 040 controlling candidate:** [Profile](../../../../docs/implementation/194-typed-kv-compare-and-swap.md) extends the existing contract without changing crate authority.

**Revision 030 model seam:** SDL-K1 uses the existing exact typed point-read and scope. NotFound requires verified absence; empty authorized value is still Found. [Acceptance](../../../../docs/implementation/140-sdl-document-kv-fixtures-and-paths.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/key_value/entry.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped key and version expectation plus staged value/tombstone → provisional mutation and commit-time CAS evidence.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate Missing, Tombstone and Value; explicit Null is a Value only in a separately qualified nullable KV profile. D1C/SDL-K1 reject Null values. Where CAS is qualified, validate expected revision rather than current value bytes.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Stale expectation is a scoped conflict, while unknown commit disposition requires Resolve and keeps the original expectation.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Change value A to B and then back to A at a new version; CAS using A's original version still refuses.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

Use exact scoped revision in compare-and-set. A→B→A is not unchanged even though the final bytes equal the original; old version expectations fail. Only a separately qualified nullable KV profile permits present typed Null as a value state on its own revision; it never satisfies absent admission. D1C/SDL-K1 reject it. Match and stage under one authorized cut and recheck at the commit authority.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-030](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-030), [M09-032](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-032), [M15-007](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m15-007).

The qualified local KV service binds namespace, exact key encoding, expected current revision and writer scope to one decision. CAS no-value and typed Null are distinct; A→B→A fails the original expectation despite equal value bytes. A lost commit reply resolves only through exact scoped request identity, not unconditional rerun.

## Implementation handoff R085

[Build order and qualification evidence](../../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ScopedKVPut/Delete, pinned exact key and visible base plus writer overlay; output provisional final mutation with original version. Validate typed key/value, distinguish no record from overlay tombstone; first D1C KV value is exact scalar, not Null and not CAS by ordinary Put. Failure releases temporary value and leaves overlay unchanged. Fixture: put then delete an originally absent key cancels that effect; deleting a never-visible key is NotFound.

## Paired interface R092 · N11

[Integration rule N11](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n11) · [Counterpart](../../../../crates/samueldb-types/src/scalar.contract.md).

N11 ← crates/samueldb-types/src/scalar.contract.md. StageScopedKVValue takes canonical key, admitted scalar evidence, expected revision where CAS is qualified, and scoped owner basis. Enforce namespace value policy before staging and keep tombstone/verified absence distinct from live value. Fixture a live zero-length Bytes is not a tombstone; D1C/SDL-K1 do not accept typed Null and a hypothetical nullable KV edition needs separate qualification.

## Implementation acceptance R094-MODEL-22

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

Fixture original overlay-empty D1C key Bytes([00]) receives Bytes(empty), then delete in the same valid write context, leaving no net Put/Delete for the originally absent key. Repeating delete on an originally and currently absent key instead returns NotFound; a failed operation must preserve earlier independent overlay entries and release just its private value reservation.

## End-to-end schedule R100-N05-2

[Implementation schedule N05](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n05) · [Step 1](../../../../crates/samueldb-model/src/key_value/namespace.contract.md#end-to-end-schedule-r100-n05-1) · [Step 3](../../../../crates/samueldb-model/src/key_value/mod.contract.md#end-to-end-schedule-r100-n05-3). Documentary acceptance only; not executed.

N05 role 2/3 · Under the frozen namespace and approved writer, stage non-null Bytes(empty) for key [0x7A] and let authoritative Put owner publish once. Immediately after commit inject dropped reply: no repeated Put as a resolution substitute. Typed Null is rejected by D1C, and interruption before actual staging leaves prior overlay unchanged.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R100-N05 pin namespace/value descriptor and exact Bytes key [7A], then verify owner-authorized D1C Put produces exactly one live Bytes(empty) at committed cut. Independently inspect exact result class and compare reply-loss/recovery counts before allowing success; Null cannot enter this namespace. A fresh blind Put used as outcome resolution, or reporting empty Bytes as NotFound, blocks qualification.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Require one authorized namespace/type/key binding and current scoped writer/reader context. Model validates logical key/value presence and prepares a staged effect or scoped observation; transaction/ storage owner verifies exclusion and terminal outcome through the caller. Distinguish overlay tombstone from absent committed key and non-null typed value; deny unqualified Null or CAS path and do not import durability just because producer gives a type-correct value.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Verified Missing, an overlay Tombstone, and live non-null Value such as Bytes(empty) remain distinct in D1C. No qualified operation may infer live value from Tombstone or treat scope/unavailable evidence as Missing. Drop uncommitted effect after stale expected revision; an unknown terminal outcome resolves under original scoped identity rather than a new Put. Null is not an initial D1C KV value.

## Master clause reconciliation R118 M09-033

[Pinned master clause M09-033](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L400-L400) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m09-033). Reviewed-partial; design only, runtime NotRun.

Where CAS is separately qualified, bind expected authorized visible revision or qualified absence condition to namespace, typed key and original operation identity. A tombstone can support scoped absence at that pinned cut but does not validate an obsolete expected live revision; A→B→A still invalidates the original expectation. Distinguish definitely stale refusal from uncertain post-decision completion: the latter resolves under original scope, never ordinary Put disguised as conditional retry.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Independently qualified D1C: typed non-null KV state at an exact committed cut requires separate evidence for live Bytes(empty), tombstone and proven absence plus original operation outcome where eligible. Invalid/unknown receipt or denied scope does not become NotFound, and no CAS/nullable extension is activated from D1C. Exit after verified authorized durable KV reopen/receipt controls under [d1c typed embedded profile](../../../../docs/implementation/70-d1c-typed-embedded-profile.md) and [d1c rows keys and reads](../../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume scope/type and original visible revision with overlay evidence passed by ownership boundary. Return logical update/observation through caller; model must not import storage, MVCC, transaction, codec or WAL to decide terminal effect. A checked logical candidate is not commit. Missing exact key identity or current visible proof gives scoped refusal without converting into NotFound or attempting a replacement mutation.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-VOL-KV: stage Bytes(empty) at fresh Bytes([AB]) key in explicitly admitted typed namespace, then delete same staged insertion before publication. Independent materialized map from starting empty remains empty and empty effective write does not advance frontier. Writer can observe staged live empty value before removal; another reader cannot. Capture overlay generation/outcome and no terminal durable effects; no CAS, ACL inference or retained-data fallback.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: Inputs, outputs and ownership | Review section |
| Ownership | L15: Inputs, outputs and ownership | Review section |
| Does not own | L35: Model façade, authority and relational binding (R082) | Review section |
| Requirements | L20: Behavior and invariants | Review section |
| Invariants | L20: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R108 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L15: Inputs, outputs and ownership | Review section |
| Behaviour | L20: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R085 | Review section |
| Concurrency | L18: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L55: literal candidate | Review context |
| Resource safety | L25: Failure and safety | Review section |
| Security | L25: Failure and safety | Review section |
| Errors | L25: Failure and safety | Review section |
| Recovery | L81: Failure decisions R113 | Review section |
| Serialization | L43: literal candidate | Review context |
| Compatibility | L93: Release qualification relevance R122 | Review section |
| Observability | L69: Implementation sign-off evidence R103 | Review section |
| Testing | L30: Observable acceptance | Review section |
| Acceptance criteria | L30: Observable acceptance | Review section |
| Traceability | L39: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EF43C6D266191A5DB0D1-8BCC922F12 | 20 | requirement_group |
| REQ-EF43C6D266191A5DB0D1-666DC17444 | 25 | requirement_group |
| TEST-EF43C6D266191A5DB0D1-80F3EC842C | 30 | evidence_group |
| TEST-EF43C6D266191A5DB0D1-8DBAC4B228 | 69 | evidence_group |
| TEST-EF43C6D266191A5DB0D1-36E14C9B42 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L46–51, Implementation handoff R085; L50: Input ScopedKVPut/Delete, pinned exact key and visible base plus writer overlay; output provisional final mutation with original version. Validate typed key/value, distinguish no record from overlay tombstone; first D1C KV value is exact scalar, not Null and not CAS by ordinary Put. Failure releases temporary value and leaves overlay unchanged. Fixture: put then delete an originally absent key cancels that effect; deleting a never-visible key is NotFound. | Review applicability and completeness |
| Required behaviour | L21–25, Behavior and invariants; L22: Separate Missing, Tombstone and Value; explicit Null is a Value only in a separately qualified nullable KV profile. D1C/SDL-K1 reject Null values. Where CAS is qualified, validate expected revision rather than current value bytes.; existing IDs REQ-EF43C6D266191A5DB0D1-8BCC922F12, REQ-EF43C6D266191A5DB0D1-666DC17444 | Review applicability and completeness |
| Ownership/dependency | L100–105, Dependency and authority boundary R129; L104: Consume scope/type and original visible revision with overlay evidence passed by ownership boundary. Return logical update/observation through caller; model must not import storage, MVCC, transaction, codec or WAL to decide terminal effect. A checked logical candidate is not commit. Missing exact key identity or current visible proof gives scoped refusal without converting into NotFound or attempting a replacement mutation.; existing IDs TEST-EF43C6D266191A5DB0D1-36E14C9B42 | Review applicability and completeness |
| Failure/recovery | L82–87, Failure decisions R113; L86: Verified Missing, an overlay Tombstone, and live non-null Value such as Bytes(empty) remain distinct in D1C. No qualified operation may infer live value from Tombstone or treat scope/unavailable evidence as Missing. Drop uncommitted effect after stale expected revision; an unknown terminal outcome resolves under original scoped identity rather than a new Put. Null is not an initial D1C KV value. | Review applicability and completeness |
| Acceptance evidence | L106–112, Implementation evidence packet R131; L110: G1-V specimen V131-VOL-KV: stage Bytes(empty) at fresh Bytes([AB]) key in explicitly admitted typed namespace, then delete same staged insertion before publication. Independent materialized map from starting empty remains empty and empty effective write does not advance frontier. Writer can observe staged live empty value before removal; another reader cannot. Capture overlay generation/outcome and no terminal durable effects; no CAS, ACL inference or retained-data fallback.; existing IDs TEST-EF43C6D266191A5DB0D1-36E14C9B42 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-EF43C6D266191A5DB0D1-8BCC922F12, REQ-EF43C6D266191A5DB0D1-666DC17444 and existing verification identifiers TEST-EF43C6D266191A5DB0D1-36E14C9B42 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped key, expected version and typed value/tombstone → staged intent. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [453-r122-master-dispositions-and-qualified-release-gates.md](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md) · [70-d1c-typed-embedded-profile.md](../../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [73-d1c-rows-keys-and-reads.md](../../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [220-p051-sdl-conditional-kv.md](../../../../docs/implementation/220-p051-sdl-conditional-kv.md) · [140-sdl-document-kv-fixtures-and-paths.md](../../../../docs/implementation/140-sdl-document-kv-fixtures-and-paths.md).

### Normative behaviour and paired acceptance

**REQ-EF43C6D266191A5DB0D1-R153-01.** MUST distinguish empty bytes, tombstone and authorized absence

**TEST-EF43C6D266191A5DB0D1-R153-01 (NotRun; verifies REQ-EF43C6D266191A5DB0D1-R153-01).** k1=Bytes(empty), k2 tombstoned, k3 absent; reads cannot collapse all three to missing. (NotRun).

**REQ-EF43C6D266191A5DB0D1-R153-02.** MUST bind CAS to exact revision rather than same current value

**TEST-EF43C6D266191A5DB0D1-R153-02 (NotRun; verifies REQ-EF43C6D266191A5DB0D1-R153-02).** k at v4=A, v5=B, v6=A; CAS expecting v4 refuses although bytes equal; D1C NULL value also refuses. (NotRun).

### Applicability and remaining decisions

Independently qualified D1C/SDL-K1 non-null KV; CAS separately qualified. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish scoped key, expected version and typed value/tombstone under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 155 — G1-V semantic reconciliation

G1-V KV entry distinguishes Live(value), staged Tombstone and original absence internally for correct overlay collapse, but the public point-read sees the current visible value only. Verified authorized absence, whether caused by a visible overlay tombstone or no record, yields NotFound; never expose tombstone provenance or historical deletion status. Bytes(empty)/Text(empty) are ordinary typed values and yield Found. Null is not a standalone G1-V KV value. Put is unconditional full scalar replacement/insertion; equal value still stages an effect. Delete checks current writer-visible existence, with no CAS/expected-revision semantics under G1-V; deleting a net new staged insertion cancels only that effect, while deleting an originally existing key retains the deletion. A failed stage changes neither prior overlay nor generation.

Controlling design references: [73-d1c-rows-keys-and-reads.md](../../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [namespace.contract.md](namespace.contract.md).

**REQ-EF43C6D266191A5DB0D1-R155-01.** MUST preserve internal tombstone/original-absence distinction without exposing private deletion provenance through public G1-V reads.

**TEST-EF43C6D266191A5DB0D1-R155-01 (NotRun; verifies REQ-EF43C6D266191A5DB0D1-R155-01).** NotRun: start with committed a=Bytes(empty), b absent; writer deletes a. Writer Get(a) and Get(b) both yield authorized NotFound without deletion-history field; old pinned reader retains Found(a) with empty value; writer second Delete(a) returns NotFound with unchanged overlay generation.

**REQ-EF43C6D266191A5DB0D1-R155-02.** MUST apply full-value unconditional Put including identical values, refuse Null and cancel only net new insert-delete effects.

**TEST-EF43C6D266191A5DB0D1-R155-02 (NotRun; verifies REQ-EF43C6D266191A5DB0D1-R155-02).** NotRun: initial k=Bytes([7]); stage identical Put(k,[7]) then commit with one volatile frontier advance. Next writer Put(new,empty) then Delete(new), leaving empty effective set and no frontier advance. In a fresh writer attempt Put(k,Null); refusal retains committed value.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Synthetic D1C-ID1 mode 3 only. No profile activation, new dependency edge or independent receipt authority. Prior profiles unchanged.

Controlling design references: [71-d1c-catalog-records.md](../../../../docs/implementation/71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](../../../../docs/implementation/72-d1c-transaction-execution.md) · [73-d1c-rows-keys-and-reads.md](../../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-EF43C6D266191A5DB0D1-R161-01.** MUST treat exact canonical typed key/value verification and supported old-version check as inputs to the admitted owner decision, not a terminal receipt. Illegal standalone Null, stale comparison, or reservation-only namespace does not become a durable write or widen the public CAS surface.

**TEST-EF43C6D266191A5DB0D1-R161-01 (NotRun; verifies REQ-EF43C6D266191A5DB0D1-R161-01).** NotRun: Against a committed Bytes-to-Integer namespace send standalone Null, then use a valid exact value with mismatched prior version under the existing fixture seam. Neither changes logical data or produces a commit receipt.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 194 — Scoped design closure

Expose non-null exact value or proven authorized absence from original pinned snapshot. Empty value is Found, tombstone omission does not reveal history. No CAS, writer overlay or synthetic commit position.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [namespace.contract.md](namespace.contract.md) · [database.contract.md](../../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-EF43C6D266191A5DB0D1-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-EF43C6D266191A5DB0D1-R194-01 (NotRun; verifies REQ-EF43C6D266191A5DB0D1-R194-01).** Bytes empty key returns FF; [7A] returns empty Bytes as Found. Incomplete proof never NotFound.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
