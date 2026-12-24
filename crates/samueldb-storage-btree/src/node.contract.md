---
document_id: "SDB-DOC-F054B59EBEF09A209BC0"
title: "Rust contract: crates/samueldb-storage-btree/src/node.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-btree/src/node.rs"
contract_level: 4
design_path: "crates/samueldb-storage-btree/src/node.contract.md"
implementation_path: "crates/samueldb-storage-btree/src/node.rs"
parent_contract: "docs/implementation/crates/storage-btree.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F054B59EBEF09A209BC0-813FFB0E44","REQ-F054B59EBEF09A209BC0-6D2BA34116","REQ-F054B59EBEF09A209BC0-R153-01","REQ-F054B59EBEF09A209BC0-R153-02","REQ-F054B59EBEF09A209BC0-R193-01","REQ-F054B59EBEF09A209BC0-R195-01","REQ-F054B59EBEF09A209BC0-R196-01"]
test_ids: ["TEST-F054B59EBEF09A209BC0-A2E94225D0","TEST-F054B59EBEF09A209BC0-BD8C88C062","TEST-F054B59EBEF09A209BC0-83E15902D6","TEST-F054B59EBEF09A209BC0-R153-01","TEST-F054B59EBEF09A209BC0-R153-02","TEST-F054B59EBEF09A209BC0-R193-01","TEST-F054B59EBEF09A209BC0-R195-01","TEST-F054B59EBEF09A209BC0-R196-01"]
referenced_requirement_ids: ["F48"]
prior_document_sha256: "514e217d1e4085c51cfe3bb12c1cff0eba7527fb665b813136acf58768c5d52a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "59890ad8f8afaff320f1e135cb4f298d59cd17b6ac4a0235979d9621b0cf050c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F054B59EBEF09A209BC0-813FFB0E44","REQ-F054B59EBEF09A209BC0-6D2BA34116"],"dependency":["TEST-F054B59EBEF09A209BC0-83E15902D6"],"verification":["TEST-F054B59EBEF09A209BC0-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-F054B59EBEF09A209BC0-R153-01","test":"TEST-F054B59EBEF09A209BC0-R153-01","status":"NotRun"},{"requirement":"REQ-F054B59EBEF09A209BC0-R153-02","test":"TEST-F054B59EBEF09A209BC0-R153-02","status":"NotRun"},{"requirement":"REQ-F054B59EBEF09A209BC0-R193-01","test":"TEST-F054B59EBEF09A209BC0-R193-01","status":"NotRun"},{"requirement":"REQ-F054B59EBEF09A209BC0-R195-01","test":"TEST-F054B59EBEF09A209BC0-R195-01","status":"NotRun"},{"requirement":"REQ-F054B59EBEF09A209BC0-R196-01","test":"TEST-F054B59EBEF09A209BC0-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate B-tree provider profile requires exact comparator/layout/codec, source and dependency selection, and owner publication/visibility authority; no baseline activation."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["BT-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-btree/src/node.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-btree/src/node.rs` · **Owner:** [storage-btree authority](../../../docs/implementation/crates/storage-btree.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F48](../../../docs/implementation/features/F48.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Pinned physical root and parent interval, bounded decoded node and qualified comparator → verified leaf entries or verified child routing references.

This file operates inside the storage-btree boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate key order and generation-qualified routing before using the node. Immutable children may be shared only through references validated under the selected root.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Refuse malformed, cyclic or out-of-interval reference topology before treating any affected scan as complete. The owning profile maps structural failure to its typed corruption disposition.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A child outside its parent interval or an ancestry cycle is refused; an explicitly referenced valid immutable child may be shared between two qualified root generations.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Generation-bound storage and immutable B-tree publication (R080)

Validate bounded node extents, key monotonicity, nonoverlapping child intervals and exact child reference membership under the pinned physical root. An explicitly referenced unchanged immutable child may be shared, but cycles or child intervals escaping their parent fail structural verification. Peer membership and partition placement are out of scope.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

The immutable node verifier takes exact qualified node reference and inherited comparator interval. Decode its local role, validate sorted keys or reference edges and disjoint routing intervals, then propagate child requirements without adopting descendants by file-name guess. Keep a bounded ancestry check; reject cycles/invalid references before root promotion. Fixture shared immutable child can pass when expressly referenced by the new root; an unreachable sibling copy cannot repair missing topology.

## Paired interface R091 · H05

[Integration rule H05](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h05) · [Counterpart](../../../crates/samueldb-storage-btree/src/page.contract.md).

H05 consumer of storage-btree/src/page: accept exact layout-verified page and independently validate parent interval, comparator and child identity constraints. Layout success cannot prove node topology; refuse wrong generation, impossible routed interval or ancestry cycle. Retain root pin while traversing children, release scratch after rejection. Fixture well-formed page with separator outside parent key domain is not routed or patched using another root.

## Implementation acceptance R096-STORAGE-16

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate GRAPH-CYCLE-WITH-VALID-PAGES: build fixture in which each raw page is structurally valid and sorted but parent/child edges form a cycle across two different IDs. Bound ancestry verification and refuse corrupt topology before successful cursor completion. Control generation may share one immutable verified descendant only as allowed by its topology constraints and exact qualified references; failed inspection releases transient traversal work and retains outer snapshot ownership until drained.

## End-to-end schedule R099-S04-2

[Implementation schedule S04](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s04) · [Step 1](../../../crates/samueldb-storage-btree/src/page.contract.md#end-to-end-schedule-r099-s04-1) · [Step 3](../../../crates/samueldb-storage-btree/src/cursor.contract.md#end-to-end-schedule-r099-s04-3). Documentary acceptance only; not executed.

S04 topology verification, phase 2: consume qualified layout under pinned root, canonical comparator and parent interval. Control replacement child reference is in scope and routes exactly; negative refers to valid decoded child outside parent interval or wrong pinned generation. Refuse topology before accepting new root evidence; retain existing authorized tree eligibility. Clear temporary traversal state once borrowers drain, with no fallback by adjacent in-bounds page address.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: optional exact B-tree candidate target traces scoped node identities, parent interval, ancestry edges and comparator. Independent small fixture uses valid page layouts whose references loop or point outside parent range. Any successful complete traversal or repair-by-newer-page substitution blocks; accepted immutable shared child requires exact reference from right root. Drain failed bounded traversal while keeping outer counted root.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: consume layout-verified bounded page from sibling page module and qualified comparator/root interval supplied by tree traversal; check role, separator ordering and verified scoped child identities before returning bounded routing edges or leaf content. Hold root dependency through descent and release only private validation state. Layout success is necessary but not reachability; malformed edge cannot be inferred from neighboring readable pages.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: bounded physically valid page may be inspected as layout fact; cycle, wrong generation or child outside inherited interval refuses logical routing before result completeness. Drain traversal scratch but retain outer root lease while borrowed children finish. Retry needs qualified same-root verified edge or explicit fresh root admission by tree owner, never consult a neighboring path to repair topology by likeness.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/14-storage-provider-qualification.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

An immutable node's cached local decode may be reused across permitted shared references, but cached topology validation may be reused only under the same scoped root, qualified comparator and inherited parent interval. A node valid under one parent can violate another parent's separator bounds while its bytes and identity remain identical. Recheck contextual edge proof before successful routing and leave root publication unavailable if the new context has not been validated.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: optional B-tree topology can be consumed only after exact published root scope, qualified comparator and valid inherited child intervals beyond physical page verification. Stale or looping/incorrectly bounded edge stops affected traversal without ordinary success or fallback. Requalify topology against same eligible root/context and drain private reads; valid page layout alone never activates that node/range.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: sibling page verification, encoding-qualified comparator and exact parent/root context carried through StoragePort suffice for topology checks. No imports of query, catalog or transaction internals to derive comparator or define active tree root. Out-of-interval edge, invalid ancestry or stale generation blocks traversal and remains independent of logical commit, even when page independently verifies.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet BTREE-CACHED-NODE-CONTEXT, NotRun: decode one physically immutable valid node, evaluate it in two parent intervals where keys satisfy only the first. Independent ordered domain oracle requires cache reuse of local decode only, not inherited routing/complete proof; wrong interval stops. Reviewer keeps root scope/candidate cycle marks, comparator proof, expected intervals and drained traversal resources independently of any published tree status.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L53: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F054B59EBEF09A209BC0-813FFB0E44 | 12 | requirement_group |
| REQ-F054B59EBEF09A209BC0-6D2BA34116 | 17 | requirement_group |
| TEST-F054B59EBEF09A209BC0-A2E94225D0 | 22 | evidence_group |
| TEST-F054B59EBEF09A209BC0-BD8C88C062 | 55 | evidence_group |
| TEST-F054B59EBEF09A209BC0-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-btree.md](../../../docs/implementation/crates/storage-btree.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: The immutable node verifier takes exact qualified node reference and inherited comparator interval. Decode its local role, validate sorted keys or reference edges and disjoint routing intervals, then propagate child requirements without adopting descendants by file-name guess. Keep a bounded ancestry check; reject cycles/invalid references before root promotion. Fixture shared immutable child can pass when expressly referenced by the new root; an unreachable sibling copy cannot repair missing to […] | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate key order and generation-qualified routing before using the node. Immutable children may be shared only through references validated under the selected root.; existing IDs REQ-F054B59EBEF09A209BC0-813FFB0E44, REQ-F054B59EBEF09A209BC0-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: Dependency and authority boundary: sibling page verification, encoding-qualified comparator and exact parent/root context carried through StoragePort suffice for topology checks. No imports of query, catalog or transaction internals to derive comparator or define active tree root. Out-of-interval edge, invalid ancestry or stale generation blocks traversal and remains independent of logical commit, even when page independently verifies.; existing IDs TEST-F054B59EBEF09A209BC0-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: Failure decision: bounded physically valid page may be inspected as layout fact; cycle, wrong generation or child outside inherited interval refuses logical routing before result completeness. Drain traversal scratch but retain outer root lease while borrowed children finish. Retry needs qualified same-root verified edge or explicit fresh root admission by tree owner, never consult a neighboring path to repair topology by likeness. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Worksheet BTREE-CACHED-NODE-CONTEXT, NotRun: decode one physically immutable valid node, evaluate it in two parent intervals where keys satisfy only the first. Independent ordered domain oracle requires cache reuse of local decode only, not inherited routing/complete proof; wrong interval stops. Reviewer keeps root scope/candidate cycle marks, comparator proof, expected intervals and drained traversal resources independently of any published tree status.; existing IDs TEST-F054B59EBEF09A209BC0-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F054B59EBEF09A209BC0-813FFB0E44, REQ-F054B59EBEF09A209BC0-6D2BA34116 and existing verification identifiers TEST-F054B59EBEF09A209BC0-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Pinned page identity and inherited interval to verified leaf/child routing references.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [page.contract.md](page.contract.md) · [tree.contract.md](tree.contract.md).

### Normative behaviour and paired acceptance

**REQ-F054B59EBEF09A209BC0-R153-01.** Node verifier MUST reject overlapping or escaping child ranges.

**TEST-F054B59EBEF09A209BC0-R153-01 (NotRun; verifies REQ-F054B59EBEF09A209BC0-R153-01).** NotRun — Parent interval [20,40) with children [20,32) and [31,40); no verified traversal.

**REQ-F054B59EBEF09A209BC0-R153-02.** Node verifier MUST reject topology cycles despite otherwise valid page layout.

**TEST-F054B59EBEF09A209BC0-R153-02 (NotRun; verifies REQ-F054B59EBEF09A209BC0-R153-02).** NotRun — Child B references ancestor A with valid checksums; traversal detects cycle, preserves outer root pin.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Each child routing descriptor belongs to the exact admitted parent interval and immutable root; validate checked extent and comparator-defined range with deterministic ordering. For complete validation, track visited identities under the traversal grant against ancestor cycles and contradictory duplicate references. Do not infer permitted shared topology unless the selected format explicitly defines it.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [page.contract.md](page.contract.md) · [cursor.contract.md](cursor.contract.md).

**REQ-F054B59EBEF09A209BC0-R193-01.** Node validation MUST reject a child whose identity/interval escapes the admitted parent or repeats an ancestor before exposing it to traversal.

**TEST-F054B59EBEF09A209BC0-R193-01 (NotRun; verifies REQ-F054B59EBEF09A209BC0-R193-01).** Root interval [0,10), node child interval [8,12) with valid page bytes: refuse route. Separate fixture routes child back to its ancestor with valid extent/checksum: refuse cycle without unbounded traversal.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate B-tree provider profile requires exact comparator/layout/codec, source and dependency selection, and owner publication/visibility authority; no baseline activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### BT-V1 bottom-up validation
The exact candidate inventory is a closed vector of frames for one nonzero generation, slot i = ordinal i, all same P. Ordinals contiguous 0..N-1, root N−1, N≥1. Leaves form initial contiguous prefix (left→right), all branches reference only smaller ordinal children (same generation), so cycles impossible. Allocate one charged metadata row per admitted frame before scan: incoming parent count (checked and max 1), optional subtree min/max, depth, first and last-exclusive leaf ordinal. Decode each frame exactly once in ordinal order. Leaf keys strictly increasing, globally adjacent leaf keys strictly increase (empty leaf only sole root). Leaf metadata depth 0 and leaf interval [i,i+1). For branch, child count≥2≤K, branch separator equals child's computed min; all children nonempty, equal child depth and contiguous increasing child leaf intervals; previous max < next min. Parent span min/max first/last, depth checked child+1, interval union. Increment child incoming once. Completion requires every nonroot incoming=1, root=0, root leaf interval [0,leaf_count), all original frame slots consumed. Child-before-parent and unique incoming imply a tree whose unique sink is root; no hidden disconnected page or aliases. Leaf depth equality recursively guarantees balanced tree. Check configured K and source generation on every page, fail before exposing root or cursor. Checked metadata table actual capacity against prepaid bound; no recursion or unbounded stack, O(total records/pages). This is exact structural validation on sealed fixture bytes, not authentication/durability.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [page.contract.md](page.contract.md) · [cursor.contract.md](cursor.contract.md) · [tree.contract.md](tree.contract.md).

**REQ-F054B59EBEF09A209BC0-R195-01.** BT-V1 node proof MUST establish complete rooted ordered topology, equal depth, strict child ranges and unique incoming parent under original generation before any lookup.

**TEST-F054B59EBEF09A209BC0-R195-01 (NotRun; verifies REQ-F054B59EBEF09A209BC0-R195-01).** BT-02: K3, leaf0 keys1,2; leaf1 keys3,4; branch2 separators1→0,3→1. Root range1..4 depth1. Replace second separator by2, child by0 twice, child by ordinal2, or add disconnected leaf: each refuses entire root. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-btree/src/node.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): BT-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F054B59EBEF09A209BC0-R196-01.** Preserve exact approved role crates/samueldb-storage-btree/src/node.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F054B59EBEF09A209BC0-R196-01 (NotRun; verifies REQ-F054B59EBEF09A209BC0-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-btree/src/node.contract.md membership and scope BT-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-F054B59EBEF09A209BC0-R234-01.** Charged bottom-up metadata proves unique incoming parent, child-before-parent, leaf prefix, strict separators and equal depth, complete root coverage. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-F054B59EBEF09A209BC0-R234-01 (NotRun in design; verifies REQ-F054B59EBEF09A209BC0-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
