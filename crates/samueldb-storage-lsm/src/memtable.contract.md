---
document_id: "SDB-DOC-3A196E0F33129441B593"
title: "Rust contract: crates/samueldb-storage-lsm/src/memtable.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-lsm/src/memtable.rs"
contract_level: 4
design_path: "crates/samueldb-storage-lsm/src/memtable.contract.md"
implementation_path: "crates/samueldb-storage-lsm/src/memtable.rs"
parent_contract: "docs/implementation/crates/storage-lsm.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3A196E0F33129441B593-813FFB0E44","REQ-3A196E0F33129441B593-6D2BA34116","REQ-3A196E0F33129441B593-R153-01","REQ-3A196E0F33129441B593-R153-02","REQ-3A196E0F33129441B593-R193-01","REQ-3A196E0F33129441B593-R195-01","REQ-3A196E0F33129441B593-R196-01"]
test_ids: ["TEST-3A196E0F33129441B593-A2E94225D0","TEST-3A196E0F33129441B593-FEAEA5B23F","TEST-3A196E0F33129441B593-83E15902D6","TEST-3A196E0F33129441B593-R153-01","TEST-3A196E0F33129441B593-R153-02","TEST-3A196E0F33129441B593-R193-01","TEST-3A196E0F33129441B593-R195-01","TEST-3A196E0F33129441B593-R196-01"]
referenced_requirement_ids: ["F48"]
prior_document_sha256: "a125f31d214425c64d9a69481c931380e6ebe64086cb0d0a2b49c456b9fd93cf"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2b213c7f087749ea335fab43f4e1dc0435ea8b492c7f7a9e9643d5569d42fb59"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-3A196E0F33129441B593-813FFB0E44","REQ-3A196E0F33129441B593-6D2BA34116"],"dependency":["TEST-3A196E0F33129441B593-83E15902D6"],"verification":["TEST-3A196E0F33129441B593-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-3A196E0F33129441B593-R153-01","test":"TEST-3A196E0F33129441B593-R153-01","status":"NotRun"},{"requirement":"REQ-3A196E0F33129441B593-R153-02","test":"TEST-3A196E0F33129441B593-R153-02","status":"NotRun"},{"requirement":"REQ-3A196E0F33129441B593-R193-01","test":"TEST-3A196E0F33129441B593-R193-01","status":"NotRun"},{"requirement":"REQ-3A196E0F33129441B593-R195-01","test":"TEST-3A196E0F33129441B593-R195-01","status":"NotRun"},{"requirement":"REQ-3A196E0F33129441B593-R196-01","test":"TEST-3A196E0F33129441B593-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate LSM provider profile needs exact run/manifest/codec/overlap and retention proof plus selected authority; no baseline storage change."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["LSM-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-lsm/src/memtable.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-lsm/src/memtable.rs` · **Owner:** [storage-lsm authority](../../../docs/implementation/crates/storage-lsm.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F48](../../../docs/implementation/features/F48.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded region of typed records plus expected generation → layout fragment or verified decoded range

This file operates inside the storage-lsm boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check offsets/ordinal/typed representation and build privately before activation

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt/ResourceExhausted on invalid boundary; never truncate committed visible bytes

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Near maximum/padded malformed length safely refuses without excessive allocation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact physical projection and retirement (R080)

Freeze one immutable qualified interval; later inserts belong elsewhere. Preserve version identities and tombstones in its run. A cancelled flush retains the frozen source until authority resolves replacement; conflicting bytes at the same identity fail.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Flush admission freezes one exact admitted identity interval and retains a read dependency until its replacement run is verified and selected by the owner. Put later writes in separate live interval, read from the coherent set, and delay memory refund until detached readers drain. Fixture new insert after freeze is never attributed to frozen run and failed activation leaves frozen contents reachable.

## Paired interface R090 · B07

[Integration rule B07](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b07) · [Counterpart](../../../crates/samueldb-storage-lsm/src/engine.contract.md).

B07 producer to storage-lsm/src/engine: freeze one scoped ordered span of admitted records with version/tombstone identities, handing an immutable borrowed source to the engine. New writes remain in another interval. Do not release frozen memory because private run generation finished; ensure source coverage remains continuously selected until replacement authority and existing borrowers drain. Fixture reads during failed flush activation still see frozen tombstone.

## Implementation acceptance R096-STORAGE-22

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate FROZEN-INTERVAL-OWNERSHIP: freeze span A then admit span B, with a tombstone in B shadowing version in A. Crash after writing frozen private output before manifest install; reopen under verified state/replay rules, preserving both applicable records and never claiming B in flushed A interval. Release temporary flush capacity only when original run status is proven; pins to old visible memory generation survive while borrowers drain.

## End-to-end schedule R099-S05-1

[Implementation schedule S05](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s05) · [Step 2](../../../crates/samueldb-storage-lsm/src/manifest.contract.md#end-to-end-schedule-r099-s05-2) · [Step 3](../../../crates/samueldb-storage-lsm/src/engine.contract.md#end-to-end-schedule-r099-s05-3). Documentary acceptance only; not executed.

S05 interval freeze, phase 1: in named optional LSM provider freeze immutable interval A with committed value k=v, then accept later interval B with tombstone under owning scoped semantics. Flush A only, pause after verification. Its private run proof cannot contain B or evict A; hold counted source dependencies until manifest adoption is known. Control ordered candidate records match frozen span exactly.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: named LSM test captures exact frozen input identities and separate post-freeze accepted interval, owner-selected manifest evidence and live reader refs. Independently confirm late insert never enters frozen run; fail activation after successful private flush. Missing prior readable state, refund before final admitted borrow drains, or treating flush confirmation as root authority invalidates signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: bound freeze to exact accepted immutable key/version interval from current provider authority and existing resource charge. After private freeze, hand stable span to sorted-run writer; do not call logical transaction coordinator or evict before verified manifest replacement. Inserts after freeze remain separately owned. Unresolved flush or failed proof leaves prior admitted sources available and charged while borrowers drain.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: frozen exact span may be written as private run preserving order/version identities; later insert belongs to another interval and cannot be included retroactively. Known unpublished flush failure leaves frozen data readable and eligible for owner-controlled retry. Unknown activation holds both source and replacement proof; memory credits return only after qualified detachment and last borrower drain.

## Master clause reconciliation R120 M14-024

[Pinned master clause M14-024](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L726-L726) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m14-024). Reviewed-partial; design only, runtime NotRun.

Visible value for an admitted cut follows existing version/tombstone authority through frozen-memory and run handoff, not physical presence in the newest source. If old and newly flushed sources briefly overlap, a matching exact identity may represent one logical version; mismatched canonical content cannot be tie-broken by source priority. Verify coherent source set before claiming absence so delayed flush cannot remove a visible tombstone prematurely.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: later qualified LSM flush starts from an exact scoped, admitted frozen interval and keeps later records in a separate owner state. Private verified run cannot replace frozen input before owner-proved manifest selection; failure or uncertainty holds protected resources. Requalify same-attempt exact manifest resolution and drain existing child readers before removing old interval or returning charge.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: approved StoragePort, resources and encoding maintain an immutable frozen interval and admitted version order; transaction authority supplies already scoped effect inputs through existing boundary, not a direct tx import. A successful private flush cannot retire memory, publish effects or bypass current manifest. Missing bounded coverage preserves frozen source and refuses complete flush proof.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet MEMTABLE-FREEZE-POSTWRITE, NotRun: freeze A containing put, admit later B containing tombstone and halt private flush before qualified install. Independent ordered span ledger expects flush covers only A and latest coherent read sees applicable B semantics; frozen A held for eligible old reads. Reviewer retains exact input Ranges, verified manifest disposition and final charge release after last borrow, not provider flush timestamp alone.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L77: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L89: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3A196E0F33129441B593-813FFB0E44 | 12 | requirement_group |
| REQ-3A196E0F33129441B593-6D2BA34116 | 17 | requirement_group |
| TEST-3A196E0F33129441B593-A2E94225D0 | 22 | evidence_group |
| TEST-3A196E0F33129441B593-FEAEA5B23F | 55 | evidence_group |
| TEST-3A196E0F33129441B593-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: Flush admission freezes one exact admitted identity interval and retains a read dependency until its replacement run is verified and selected by the owner. Put later writes in separate live interval, read from the coherent set, and delay memory refund until detached readers drain. Fixture new insert after freeze is never attributed to frozen run and failed activation leaves frozen contents reachable. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check offsets/ordinal/typed representation and build privately before activation; existing IDs REQ-3A196E0F33129441B593-813FFB0E44, REQ-3A196E0F33129441B593-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: Dependency check: approved StoragePort, resources and encoding maintain an immutable frozen interval and admitted version order; transaction authority supplies already scoped effect inputs through existing boundary, not a direct tx import. A successful private flush cannot retire memory, publish effects or bypass current manifest. Missing bounded coverage preserves frozen source and refuses complete flush proof.; existing IDs TEST-3A196E0F33129441B593-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: Failure decision: frozen exact span may be written as private run preserving order/version identities; later insert belongs to another interval and cannot be included retroactively. Known unpublished flush failure leaves frozen data readable and eligible for owner-controlled retry. Unknown activation holds both source and replacement proof; memory credits return only after qualified detachment and last borrower drain. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Worksheet MEMTABLE-FREEZE-POSTWRITE, NotRun: freeze A containing put, admit later B containing tombstone and halt private flush before qualified install. Independent ordered span ledger expects flush covers only A and latest coherent read sees applicable B semantics; frozen A held for eligible old reads. Reviewer retains exact input Ranges, verified manifest disposition and final charge release after last borrow, not provider flush timestamp alone.; existing IDs TEST-3A196E0F33129441B593-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-3A196E0F33129441B593-813FFB0E44, REQ-3A196E0F33129441B593-6D2BA34116 and existing verification identifiers TEST-3A196E0F33129441B593-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Frozen exact record/version span to private flush input and protected readable memory state.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [run.contract.md](run.contract.md) · [manifest.contract.md](manifest.contract.md).

### Normative behaviour and paired acceptance

**REQ-3A196E0F33129441B593-R153-01.** Frozen flush input MUST exclude subsequent insertions outside captured span.

**TEST-3A196E0F33129441B593-R153-01 (NotRun; verifies REQ-3A196E0F33129441B593-R153-01).** NotRun — Freeze sequence 30–40 then insert seq 41; run plan contains no 41.

**REQ-3A196E0F33129441B593-R153-02.** Memtable MUST retain credits and readable frozen input until publication and borrower detachment are qualified.

**TEST-3A196E0F33129441B593-R153-02 (NotRun; verifies REQ-3A196E0F33129441B593-R153-02).** NotRun — Cancel flush before manifest selection while a reader borrows frozen interval; memory remains available.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Freeze captures exact ordered entry extent and owner generation; subsequent appends remain in a distinct live extent. Freeze transfers only the original retained backing into a read-only flush lease, not a mutable shared cursor. Discharge charge only once original borrowers have drained and qualified replacement selection is confirmed; release of one flush consumer is not sufficient.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [run.contract.md](run.contract.md) · [engine.contract.md](engine.contract.md).

**REQ-3A196E0F33129441B593-R193-01.** Memtable freeze MUST NOT expose post-freeze entries through the original flush lease or refund backing while an original borrower still exists.

**TEST-3A196E0F33129441B593-R193-01 (NotRun; verifies REQ-3A196E0F33129441B593-R193-01).** Freeze positions 1–3, then append position 4; original flush sees exactly 1–3. Complete run selection but hold one reader of original backing: no refund yet. Drop original reader and settle; refund original charge once, position 4 stays live.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate LSM provider profile needs exact run/manifest/codec/overlap and retention proof plus selected authority; no baseline storage change..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### LSM-V1 private exact freeze
The selected synthetic row domain key:u64, version:u64>0 from independent caller, operation Put(u64) or Delete; comparator key ascending then version descending numeric, exact identity (key,version), no time or ID authority. Admission preholds bounded fixed Vec entry capacity, source snapshot generation and independent collation. Append strictly private fixed records until configured capacity; full refuses before change, no unqualified flush, WAL or logical commit. Freeze consumes exact original immutable entries and moves private source custody to sorted freeze owner; subsequent synthetic insertions only in separately admitted next buffer, never original. Sort one full charged private copy (old original retained) deterministically with safe in-place insertion sort moving fixed records by comparison, checked visited work before each compare/move; no unbounded scratch. Validate pairs strictly ordered after sorting; equal identity and identical op coalesces via checked compact prefix, divergent op is conflict invalid, not chosen by insertion order. Old backing remains held until sorted run and original resource cleanup settled. Empty freeze valid and produces empty run; no publication authority. Grant exhaustion mid-sort discards private sort result, preserves original source.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [run.contract.md](run.contract.md) · [engine.contract.md](engine.contract.md).

**REQ-3A196E0F33129441B593-R195-01.** LSM-V1 freeze MUST create exact immutable sorted entries from one retained original extent and reject divergent duplicate identities or unadmitted growth.

**TEST-3A196E0F33129441B593-R195-01 (NotRun; verifies REQ-3A196E0F33129441B593-R195-01).** LS-01: insert (K2,v4,Put7),(K1,v2,Put5),(K1,v3,Delete),(K1,v2,Put5); freeze sorted K1,v3 Delete;K1,v2 Put5;K2,v4 Put7. Differing value at repeated K1,v2 invalid. Deny sorting grant halfway, no sorted run returned. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-lsm/src/memtable.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): LSM-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-3A196E0F33129441B593-R196-01.** Preserve exact approved role crates/samueldb-storage-lsm/src/memtable.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-3A196E0F33129441B593-R196-01 (NotRun; verifies REQ-3A196E0F33129441B593-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-lsm/src/memtable.contract.md membership and scope LSM-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-3A196E0F33129441B593-R234-01.** Fixed charged append input, separate charged insertion-sort freeze with duplicate exact coalescing and conflicting identity rejection. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-3A196E0F33129441B593-R234-01 (NotRun in design; verifies REQ-3A196E0F33129441B593-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
