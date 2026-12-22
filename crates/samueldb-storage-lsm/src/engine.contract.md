---
document_id: "SDB-DOC-352ECA9BD4041092B833"
title: "Rust contract: crates/samueldb-storage-lsm/src/engine.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-lsm/src/engine.rs"
contract_level: 4
design_path: "crates/samueldb-storage-lsm/src/engine.contract.md"
implementation_path: "crates/samueldb-storage-lsm/src/engine.rs"
parent_contract: "docs/implementation/crates/storage-lsm.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-352ECA9BD4041092B833-813FFB0E44","REQ-352ECA9BD4041092B833-6D2BA34116","REQ-352ECA9BD4041092B833-R153-01","REQ-352ECA9BD4041092B833-R153-02"]
test_ids: ["TEST-352ECA9BD4041092B833-A2E94225D0","TEST-352ECA9BD4041092B833-1559B87472","TEST-352ECA9BD4041092B833-462CB555EF","TEST-352ECA9BD4041092B833-R153-01","TEST-352ECA9BD4041092B833-R153-02"]
referenced_requirement_ids: ["F48","P099"]
prior_document_sha256: "720190e7b2607093735b91be2010a54bcf5598af3a43af9c6bd88744067e7ecb"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b57baf83dca630ad217a33c87350da762a9a943ac74e7077a16a08263e44270f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-352ECA9BD4041092B833-813FFB0E44","REQ-352ECA9BD4041092B833-6D2BA34116"],"dependency":["TEST-352ECA9BD4041092B833-462CB555EF"],"verification":["TEST-352ECA9BD4041092B833-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-352ECA9BD4041092B833-R153-01","test":"TEST-352ECA9BD4041092B833-R153-01","status":"NotRun"},{"requirement":"REQ-352ECA9BD4041092B833-R153-02","test":"TEST-352ECA9BD4041092B833-R153-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-lsm/src/engine.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-lsm/src/engine.rs` · **Owner:** [storage-lsm authority](../../../docs/implementation/crates/storage-lsm.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F48](../../../docs/implementation/features/F48.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved configuration, provider registry and authority evidence → composed ready façade/entry point

This file operates inside the storage-lsm boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

## Exact physical projection and retirement (R080)

Read one coherent source set spanning memory and authoritative runs. An unpublished flush cannot evict its frozen input. Coalesce only repeated delivery of identical authoritative identity and bytes; contradictory payloads are corruption, not a tie.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M12-045](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-045), [M12-046](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-046).

Workload observations must distinguish queue wait, provider service, compaction interference and rejected admissions at the same qualified resource and pin regime. Record unresolved or cancelled attempts without relabeling them successful low-latency completions. A benchmark with stalled writers removed cannot justify automatic promotion; apply approved latency objective as a recommendation constraint, not a change to commit barriers.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

LsmProvider read admission receives frozen memtable/run source set and scoped comparator/horizon; first qualify all required sources, then produce one merged logical read. Manifest update is the sole transition replacing covered memory sources; never retire a still-required source on flush completion alone. Fixture private flushed run not selected by manifest cannot replace the frozen buffer after restart or concurrent scan.

## Paired interface R090 · B07

[Integration rule B07](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b07) · [Counterpart](../../../crates/samueldb-storage-lsm/src/memtable.contract.md).

B07 consumer of storage-lsm/src/memtable: bind one coherent memory/run read set under the admitted frontier; replace a frozen span only after verified manifest authority selects exact covering record evidence. If old and new physically overlap during the handoff, collapse only exact authoritative-identity-equal records. Finish outstanding reads before crediting freed memory. Fixture failed manifest compare leaves old tombstone suppressing older run value.

## Implementation acceptance R097-STORAGE-16

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate FLUSH-OVERLAP-CONSISTENCY: run fixture freezes memtable while old and exact replacement run may be visible in provider observation. Same authoritative identity and identical evidence may count once if governing path permits; divergent canonical bytes for that identity fail rather than choosing latest physical location. On uncertain manifest install preserve old/needed sources; release private merged scan buffers only after borrower drain.

## End-to-end schedule R099-S05-3

[Implementation schedule S05](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s05) · [Step 1](../../../crates/samueldb-storage-lsm/src/memtable.contract.md#end-to-end-schedule-r099-s05-1) · [Step 2](../../../crates/samueldb-storage-lsm/src/manifest.contract.md#end-to-end-schedule-r099-s05-2). Documentary acceptance only; not executed.

S05 read visibility, phase 3: compare named snapshots before tombstone and at latest horizon under control/known failure against independent version oracle. Before delete qualified reader sees k=v; latest remains absent even when run A and frozen A both observed during coherent handoff. Unknown authority does not permit reporting new current source-set selection from directory contents. Release each drained read and source dependency only through original scoped ownership.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: for named LSM engine, observe selected frozen memory interval, verified run set and authoritative manifest handoff. Independent same-snapshot oracle tracks tombstone shadowing an older lower-run value during failure after flush but before install. Any absence/visibility gap, duplicate unequal version collapse or early frozen owner refund blocks release. Complete qualified installs still require old borrower drain.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: construct optional LsmProvider only after admitted common port, resource grant, pinned memtable/run inventory and qualified manifest semantics. Read coherent source view and transfer requested mutation/stage result to owners; do not use standalone WAL authority or import transaction implementation. Missing manifest handoff leaves verified run private and older frozen source retained; inability to prove overlap cannot silently suppress tombstones.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: verified selected source set can furnish coherent merged view; flush complete but run not authoritatively installed is still private and no old memory source is retired. If old and new inputs overlap in eligible handoff, collapse only canonical identical authoritative identity. Conflict or unknown activation stops new selection, drains private scan state and resolves exact manifest instead of treating directory as proof.

## Master clause reconciliation R119 M12-045

[Pinned master clause M12-045](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L666-L666) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m12-045). Reviewed-partial; design only, runtime NotRun.

Track contention evidence by named wait boundary and applicable source generation, including waiting for frozen-run ownership, qualified publication or current resource credits. Separate provider processing time, unresolved result and excluded work from actual contention samples; incomplete cohort cannot prove low contention. A maintenance recommendation does not alter write order, drop a tombstone or unlock unresolved activation to improve the metric.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: qualified optional LSM engine opens reads on an exact coherent selected memtable/run set under current scope, independent of privately sealed flush output. Ambiguous manifest install or inconsistent overlap blocks treating the replacements as authoritative; preserve old required proofs and visibility where still qualified. Requalify actual selected manifest and identical admitted version proof before exposing new scan coverage.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: coherent current memtable/run scope derives from existing owner manifest and StoragePort, encoding, platform and resource contracts. Do not depend on concrete native layout, WAL or transaction to resolve roots, reassign decisions or emit receipt. When staged replacement or prior dependency is unproved, withhold new source-set selection and preserve involved retained owners through exact resolution.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet LSM-COHERENT-HANDOFF, NotRun: select live/frozen memory and immutable run sources under one named optional profile; lose confirmation after private flush while new read requests arrive. Independent oracle keeps original covered source and typed tombstone behavior until replacement authority known. Reviewer keeps before/after read and version results, exact manifest evidence and borrowed memory charges; no pair of equal identities with divergent bytes may merge.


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
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L53: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L53: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-352ECA9BD4041092B833-813FFB0E44 | 12 | requirement_group |
| REQ-352ECA9BD4041092B833-6D2BA34116 | 17 | requirement_group |
| TEST-352ECA9BD4041092B833-A2E94225D0 | 22 | evidence_group |
| TEST-352ECA9BD4041092B833-1559B87472 | 61 | evidence_group |
| TEST-352ECA9BD4041092B833-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: LsmProvider read admission receives frozen memtable/run source set and scoped comparator/horizon; first qualify all required sources, then produce one merged logical read. Manifest update is the sole transition replacing covered memory sources; never retire a still-required source on flush completion alone. Fixture private flushed run not selected by manifest cannot replace the frozen buffer after restart or concurrent scan. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate safe capabilities, recover, bind lifecycle and route typed calls to owning authorities; existing IDs REQ-352ECA9BD4041092B833-813FFB0E44, REQ-352ECA9BD4041092B833-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: Dependency boundary: coherent current memtable/run scope derives from existing owner manifest and StoragePort, encoding, platform and resource contracts. Do not depend on concrete native layout, WAL or transaction to resolve roots, reassign decisions or emit receipt. When staged replacement or prior dependency is unproved, withhold new source-set selection and preserve involved retained owners through exact resolution.; existing IDs TEST-352ECA9BD4041092B833-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: Failure decision: verified selected source set can furnish coherent merged view; flush complete but run not authoritatively installed is still private and no old memory source is retired. If old and new inputs overlap in eligible handoff, collapse only canonical identical authoritative identity. Conflict or unknown activation stops new selection, drains private scan state and resolves exact manifest instead of treating directory as proof. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: Worksheet LSM-COHERENT-HANDOFF, NotRun: select live/frozen memory and immutable run sources under one named optional profile; lose confirmation after private flush while new read requests arrive. Independent oracle keeps original covered source and typed tombstone behavior until replacement authority known. Reviewer keeps before/after read and version results, exact manifest evidence and borrowed memory charges; no pair of equal identities with divergent bytes may merge.; existing IDs TEST-352ECA9BD4041092B833-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-352ECA9BD4041092B833-813FFB0E44, REQ-352ECA9BD4041092B833-6D2BA34116 and existing verification identifiers TEST-352ECA9BD4041092B833-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authority-selected coherent run and memory source set to merged physical view.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [memtable.contract.md](memtable.contract.md) · [manifest.contract.md](manifest.contract.md).

### Normative behaviour and paired acceptance

**REQ-352ECA9BD4041092B833-R153-01.** Engine MUST retain frozen input until replacement run selection is confirmed.

**TEST-352ECA9BD4041092B833-R153-01 (NotRun; verifies REQ-352ECA9BD4041092B833-R153-01).** NotRun — Flush frozen keys 10–20 to sealed run but fail manifest CAS; read old selected memory source.

**REQ-352ECA9BD4041092B833-R153-02.** Engine MUST reject contradictory duplicate authoritative identities, not choose by layer order.

**TEST-352ECA9BD4041092B833-R153-02 (NotRun; verifies REQ-352ECA9BD4041092B833-R153-02).** NotRun — Memory and run carry same key/version identity with payload X and Y; return corruption rather than preference.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
