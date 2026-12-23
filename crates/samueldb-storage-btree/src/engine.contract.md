---
document_id: "SDB-DOC-238717DC39EECA3BF9CA"
title: "Rust contract: crates/samueldb-storage-btree/src/engine.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-btree/src/engine.rs"
contract_level: 4
design_path: "crates/samueldb-storage-btree/src/engine.contract.md"
implementation_path: "crates/samueldb-storage-btree/src/engine.rs"
parent_contract: "docs/implementation/crates/storage-btree.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-238717DC39EECA3BF9CA-813FFB0E44","REQ-238717DC39EECA3BF9CA-6D2BA34116","REQ-238717DC39EECA3BF9CA-R153-01","REQ-238717DC39EECA3BF9CA-R153-02","REQ-238717DC39EECA3BF9CA-R193-01","REQ-238717DC39EECA3BF9CA-R195-01","REQ-238717DC39EECA3BF9CA-R196-01"]
test_ids: ["TEST-238717DC39EECA3BF9CA-A2E94225D0","TEST-238717DC39EECA3BF9CA-1559B87472","TEST-238717DC39EECA3BF9CA-FCECD3959D","TEST-238717DC39EECA3BF9CA-R153-01","TEST-238717DC39EECA3BF9CA-R153-02","TEST-238717DC39EECA3BF9CA-R193-01","TEST-238717DC39EECA3BF9CA-R195-01","TEST-238717DC39EECA3BF9CA-R196-01"]
referenced_requirement_ids: ["F48","P099"]
prior_document_sha256: "a5e5a6e102ed500cc711ecd0355fb6daf3c9ff95000c17a004b0a9acef98daa5"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7cb7eb0030a1b335a88480704455cf03749752ac565042371ee3eb27d7abe741"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-238717DC39EECA3BF9CA-813FFB0E44","REQ-238717DC39EECA3BF9CA-6D2BA34116"],"dependency":["TEST-238717DC39EECA3BF9CA-FCECD3959D"],"verification":["TEST-238717DC39EECA3BF9CA-FCECD3959D"]}}
paired_requirement_tests: [{"requirement":"REQ-238717DC39EECA3BF9CA-R153-01","test":"TEST-238717DC39EECA3BF9CA-R153-01","status":"NotRun"},{"requirement":"REQ-238717DC39EECA3BF9CA-R153-02","test":"TEST-238717DC39EECA3BF9CA-R153-02","status":"NotRun"},{"requirement":"REQ-238717DC39EECA3BF9CA-R193-01","test":"TEST-238717DC39EECA3BF9CA-R193-01","status":"NotRun"},{"requirement":"REQ-238717DC39EECA3BF9CA-R195-01","test":"TEST-238717DC39EECA3BF9CA-R195-01","status":"NotRun"},{"requirement":"REQ-238717DC39EECA3BF9CA-R196-01","test":"TEST-238717DC39EECA3BF9CA-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate B-tree provider profile requires exact comparator/layout/codec, source and dependency selection, and owner publication/visibility authority; no baseline activation."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["BT-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-btree/src/engine.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-btree/src/engine.rs` · **Owner:** [storage-btree authority](../../../docs/implementation/crates/storage-btree.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F48](../../../docs/implementation/features/F48.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved configuration, provider registry and authority evidence → composed ready façade/entry point

This file operates inside the storage-btree boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate safe capabilities, recover, bind lifecycle and route typed calls to owning authorities

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported or not ready until recovery qualifies; no business decisions in launcher

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Interrupted readiness never accepts writes early
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Generation-bound storage and immutable B-tree publication (R080)

Read qualification and write qualification are separate. A locally valid candidate tree that loses expected-root comparison never becomes writable authority or displaces the previous tree.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M12-015](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-015), [M12-047](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-047).

Treat immutable B-tree provider as optional and qualify before advertising selection. Compare a full exact key/value/tombstone oracle at the same frozen frontier against authority; a provider that agrees on point lookups but reverses negative-number range order cannot be selected. Provider selection never changes isolation, retry behavior or exact typed numeric representation.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

B-tree engine admission receives expected PageRoot and explicit qualified provider/fence; establish candidate layout, verify root ancestry and interval lookups under named comparator, then expose reads only for the admitted root. Publication remains conditional and separately qualifies durability. Refused opening unwinds private cursors. Fixture healthy decoded root with stale expected generation cannot admit writes or supplant a previous authoritative root.

## Paired interface R092 · P02

[Integration rule P02](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#p02) · [Counterpart](../../../crates/samueldb-storage-api/src/iterator.contract.md).

P02 provider-side admission to storage-api/src/iterator: expose admitted pinned published PageRoot and typed ordering/range semantics via the existing storage-port boundary, not a provider's raw page pointers. Check exact root, comparator, interval and bounds before handing a counted dependency to the iterator. Refused or cancelled handoff drains cursor resources; current available root is not a fallback for a required earlier one. Fixture successor publishes between handle creation and first fetch: admitted iterator still reads original root only.

## Implementation acceptance R096-STORAGE-15

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate ROOT-QUALIFICATION-RACE: admit a B-tree reader against valid published root, then replace configured prospective writer role before it can be installed. Existing exact read pin can drain; writer cannot use admissible read topology evidence as current publication authority. A matching qualified current fence and complete candidate can request publish through owner. Lost writer installation does not release established old root's proof.

## End-to-end schedule R100-S04-2

[Implementation schedule S04](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s04) · [Step 1](../../../crates/samueldb-storage-btree/src/tree.contract.md#end-to-end-schedule-r100-s04-1) · [Step 3](../../../crates/samueldb-storage-btree/src/lib.contract.md#end-to-end-schedule-r100-s04-3). Documentary acceptance only; not executed.

S04 provider admission, phase 2: compare selected PageRoot, comparator and qualified writer or reader role independently before exposing operational handle. Control can admit proper owner-selected R2 after its separate publication; fault private R2 descriptor may decode but cannot replace current root or license direct writes. Existing R1 reader can drain scoped pins while failed candidate handle releases only its own resources.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: validate optional B-tree provider target against independent same-cut key oracle, exact old/new root and role admission trace. Keep published old root readable while candidate root has valid layout but lost expected-root race. Any normal write under candidate or successful old read against newer root is blocker. Close failed candidate handles without losing valid old reader pin; compare all keys and ordering, not counts.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: initialize optional B-tree engine through qualified storage-api/platform primitives and bounded resource owner, then validate selected PageRoot ancestry with the page/node seams. Offer admitted reads to composition separately from exact writer-fenced candidate publication. No recovery or transaction imports required for layout qualification. Refuse malformed required topology and unqualified durability rather than activating readable private roots.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: qualified verified immutable tree may admit scoped reads, but readable topology alone does not admit authoritative writer. Stale compare or unqualified barrier closes private writer staging while preserving prior read owner; unknown publication waits on original owner Resolve. No effect under stale root/fence and no alternative provider activated just to keep availability.

## Master clause reconciliation R120 M12-015

[Pinned master clause M12-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L629-L629) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m12-015). Reviewed-partial; design only, runtime NotRun.

Treat inclusion in initial provider candidates as a planning possibility, not qualification or default runtime availability. Bring optional B-tree layout through exact native/provider proof and pinned readable root before advertising its capabilities, qualifying writes separately. If only decoding/read prerequisites pass, expose no stronger writer path and do not select it over previously authoritative provider on structures existing alone.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: optional B-tree/B+tree provider does not inherit qualification from G1-V or D1C base. Require exact pinned topology, eligible comparator, verified complete required layout and qualified provider operation before named reads; candidate writes additionally need scoped fence/barriers. Keep candidate private or unsupported if proof missing; requalify exact root and requested guarantee without selecting a nearby readable tree.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: optional engine may use qualified StoragePort, encoding comparator, permitted platform functions and resource grants. Tree root verification belongs sibling layout/topology; do not import native backend, catalog or transaction to activate read/write owner. Missing exact current root and fence blocks promised access without accepting readable private tree or rewriting its keys.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Later-profile exclusion BTREE-NOT-D1C, NotRun: synthetic local D1C first-build trace runs typed admitted primary-key operations while requesting a disabled secondary/optional B-tree instance. Independent fixture proves no alternate provider opens or supplies completion, while current named native path remains correct when no unsupported capability requested. Any separately scoped B-tree demonstration needs its own provider, topology and exact semantics evidence; no initial durability inference from layout success.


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
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L71: literal candidate | Review context |
| Determinism | L47: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L59: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-238717DC39EECA3BF9CA-813FFB0E44 | 12 | requirement_group |
| REQ-238717DC39EECA3BF9CA-6D2BA34116 | 17 | requirement_group |
| TEST-238717DC39EECA3BF9CA-A2E94225D0 | 22 | evidence_group |
| TEST-238717DC39EECA3BF9CA-1559B87472 | 61 | evidence_group |
| TEST-238717DC39EECA3BF9CA-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-btree.md](../../../docs/implementation/crates/storage-btree.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: B-tree engine admission receives expected PageRoot and explicit qualified provider/fence; establish candidate layout, verify root ancestry and interval lookups under named comparator, then expose reads only for the admitted root. Publication remains conditional and separately qualifies durability. Refused opening unwinds private cursors. Fixture healthy decoded root with stale expected generation cannot admit writes or supplant a previous authoritative root. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate safe capabilities, recover, bind lifecycle and route typed calls to owning authorities; existing IDs REQ-238717DC39EECA3BF9CA-813FFB0E44, REQ-238717DC39EECA3BF9CA-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: Dependency boundary: optional engine may use qualified StoragePort, encoding comparator, permitted platform functions and resource grants. Tree root verification belongs sibling layout/topology; do not import native backend, catalog or transaction to activate read/write owner. Missing exact current root and fence blocks promised access without accepting readable private tree or rewriting its keys.; existing IDs TEST-238717DC39EECA3BF9CA-FCECD3959D | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: Failure decision: qualified verified immutable tree may admit scoped reads, but readable topology alone does not admit authoritative writer. Stale compare or unqualified barrier closes private writer staging while preserving prior read owner; unknown publication waits on original owner Resolve. No effect under stale root/fence and no alternative provider activated just to keep availability. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R131; L102: Later-profile exclusion BTREE-NOT-D1C, NotRun: synthetic local D1C first-build trace runs typed admitted primary-key operations while requesting a disabled secondary/optional B-tree instance. Independent fixture proves no alternate provider opens or supplies completion, while current named native path remains correct when no unsupported capability requested. Any separately scoped B-tree demonstration needs its own provider, topology and exact semantics evidence; no initial durability inference f […]; existing IDs TEST-238717DC39EECA3BF9CA-FCECD3959D | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-238717DC39EECA3BF9CA-813FFB0E44, REQ-238717DC39EECA3BF9CA-6D2BA34116 and existing verification identifiers TEST-238717DC39EECA3BF9CA-FCECD3959D are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authority configuration plus verified recovery and root selection to qualified engine entry.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [tree.contract.md](tree.contract.md) · [page.contract.md](page.contract.md).

### Normative behaviour and paired acceptance

**REQ-238717DC39EECA3BF9CA-R153-01.** Engine MUST distinguish read eligibility from writable root authority.

**TEST-238717DC39EECA3BF9CA-R153-01 (NotRun; verifies REQ-238717DC39EECA3BF9CA-R153-01).** NotRun — Recover valid root R8, but expected-root CAS sees R9; reads admitted only by existing evidence, no R8 write.

**REQ-238717DC39EECA3BF9CA-R153-02.** Engine MUST defer readiness until selected root recovery verifies.

**TEST-238717DC39EECA3BF9CA-R153-02 (NotRun; verifies REQ-238717DC39EECA3BF9CA-R153-02).** NotRun — Interrupt startup after candidate root seal but before selected-root verification; new write remains unavailable.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Separate candidate provider open from read eligibility and writable root authority; hand off exact root and generation only after the selected recovery proof. If writable authority is lost after open, existing qualified read capability may remain governed by original pins, but no mutation proposal proceeds under stale fence. Engine owns composition, not transaction commit.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [tree.contract.md](tree.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-238717DC39EECA3BF9CA-R193-01.** B-tree engine MUST NOT upgrade a read-eligible recovered root to write capability by successful page decode or elapsed time.

**TEST-238717DC39EECA3BF9CA-R193-01 (NotRun; verifies REQ-238717DC39EECA3BF9CA-R193-01).** Recover R1 for read-only mode and present a valid page. Attempt mutation with omitted current writer fence; zero root candidate publication/transaction effect, while explicitly allowed pinned read retains its independently qualified identity.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate B-tree provider profile requires exact comparator/layout/codec, source and dependency selection, and owner publication/visibility authority; no baseline activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### BT-V1 composed private generation custody
Engine takes already admitted synthetic source, exact private generation and P/K, Resource grant and original live pin. Decode/validate complete initial or predecessor tree; expose only point and ascending range. Edit path stages candidate in tree builder, owner retains old immutable source and all current reader pins. Candidate validation succeeds before any private owner-only compare of exact predecessor identity; no shared mutable root in selected scope. Composition returns private verified candidate to caller, not installed tree, durable writer, transaction commit or public provider. Caller separately admitting that exact candidate as another immutable fixture constitutes fresh verification, not storage publication. On grant refusal or stale predecessor before candidate handoff, drain private candidate and keep old source intact; unknown cleanup retains charge. Fixed Resource logical records, measured vector/byte capacities and no hidden temporaries counted exactly once; no allocation or effectful drop under owner terminal move. No WAL, recovery, crash semantics or actual provider opening inside pure cell.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [tree.contract.md](tree.contract.md) · [cursor.contract.md](cursor.contract.md).

**REQ-238717DC39EECA3BF9CA-R195-01.** BT-V1 engine MUST return a fully independent verified candidate or complete original read result without acquiring/installing database writer or changing predecessor.

**TEST-238717DC39EECA3BF9CA-R195-01 (NotRun; verifies REQ-238717DC39EECA3BF9CA-R195-01).** BT-05: prepare generation2 while generation1 reader remains live; compare old/new result; release candidate while old pin retains its ownership; deny stage or stale prior identity, no installed root or new durable receipt. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-btree/src/engine.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): BT-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-238717DC39EECA3BF9CA-R196-01.** Preserve exact approved role crates/samueldb-storage-btree/src/engine.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-238717DC39EECA3BF9CA-R196-01 (NotRun; verifies REQ-238717DC39EECA3BF9CA-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-btree/src/engine.contract.md membership and scope BT-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-238717DC39EECA3BF9CA-R234-01.** Compare exact original generation and ledger, staged candidate/owned complete result, no install or real snapshot/publisher. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-238717DC39EECA3BF9CA-R234-01 (NotRun in design; verifies REQ-238717DC39EECA3BF9CA-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
