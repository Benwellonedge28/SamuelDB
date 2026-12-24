---
document_id: "SDB-DOC-B31BDA00EF1AC3BDC445"
title: "Rust contract: crates/samueldb-storage-btree/src/tree.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-btree/src/tree.rs"
contract_level: 4
design_path: "crates/samueldb-storage-btree/src/tree.contract.md"
implementation_path: "crates/samueldb-storage-btree/src/tree.rs"
parent_contract: "docs/implementation/crates/storage-btree.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B31BDA00EF1AC3BDC445-813FFB0E44","REQ-B31BDA00EF1AC3BDC445-6D2BA34116","REQ-B31BDA00EF1AC3BDC445-R153-01","REQ-B31BDA00EF1AC3BDC445-R153-02","REQ-B31BDA00EF1AC3BDC445-R193-01","REQ-B31BDA00EF1AC3BDC445-R195-01","REQ-B31BDA00EF1AC3BDC445-R196-01"]
test_ids: ["TEST-B31BDA00EF1AC3BDC445-A2E94225D0","TEST-B31BDA00EF1AC3BDC445-FEAEA5B23F","TEST-B31BDA00EF1AC3BDC445-83E15902D6","TEST-B31BDA00EF1AC3BDC445-R153-01","TEST-B31BDA00EF1AC3BDC445-R153-02","TEST-B31BDA00EF1AC3BDC445-R193-01","TEST-B31BDA00EF1AC3BDC445-R195-01","TEST-B31BDA00EF1AC3BDC445-R196-01"]
referenced_requirement_ids: ["F48"]
prior_document_sha256: "dbf0684a34da6ec8674c9a72d4784f23ed270384e2e6c25f2a3837903aeb8d0c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1c29b25f17f7e36022a790eed2a612bc44774585328832a7c753a22ac855675e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-B31BDA00EF1AC3BDC445-813FFB0E44","REQ-B31BDA00EF1AC3BDC445-6D2BA34116"],"dependency":["TEST-B31BDA00EF1AC3BDC445-83E15902D6"],"verification":["TEST-B31BDA00EF1AC3BDC445-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-B31BDA00EF1AC3BDC445-R153-01","test":"TEST-B31BDA00EF1AC3BDC445-R153-01","status":"NotRun"},{"requirement":"REQ-B31BDA00EF1AC3BDC445-R153-02","test":"TEST-B31BDA00EF1AC3BDC445-R153-02","status":"NotRun"},{"requirement":"REQ-B31BDA00EF1AC3BDC445-R193-01","test":"TEST-B31BDA00EF1AC3BDC445-R193-01","status":"NotRun"},{"requirement":"REQ-B31BDA00EF1AC3BDC445-R195-01","test":"TEST-B31BDA00EF1AC3BDC445-R195-01","status":"NotRun"},{"requirement":"REQ-B31BDA00EF1AC3BDC445-R196-01","test":"TEST-B31BDA00EF1AC3BDC445-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate B-tree provider profile requires exact comparator/layout/codec, source and dependency selection, and owner publication/visibility authority; no baseline activation."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["BT-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-btree/src/tree.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-btree/src/tree.rs` · **Owner:** [storage-btree authority](../../../docs/implementation/crates/storage-btree.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F48](../../../docs/implementation/features/F48.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Pinned root and typed point/range edits produce a candidate copy-on-write root.

This file operates inside the storage-btree boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify separator order, split/merge reachability and generation isolation before publication.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
CorruptTopology refuses a candidate with missing child or invalid bounds.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Crash before split root publish and confirm complete previous ordered traversal.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Generation-bound storage and immutable B-tree publication (R080)

Privately construct a replacement tree; every routing edge verifies its new or explicitly shared descendant. Conditional publication compares predecessor and writer fence. Failed split leaves old tree intact, and successful split preserves old pinned roots until retirement.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

A tree mutation consumes expected PageRoot, writer fence and exact changed-key edits; build a private copy-on-write path, check separators and descendants, then conditionally publish once all required durability facts qualify. Losing compare releases only never-adopted pages; old reader root remains pinned. Fixture failed compare after successful split construction leaves old traversal complete and does not mount the candidate.

## Paired interface R090 · B05

[Integration rule B05](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b05) · [Counterpart](../../../crates/samueldb-storage-btree/src/cursor.contract.md).

B05 producer to storage-btree/src/cursor: provide a counted root and exact comparator/interval basis chosen from an eligible published tree, not a copy-on-write candidate. Hand off counted root dependency before allowing retirement checks; failed candidate publication never changes roots behind existing cursors. Fixture split after cursor admission leaves old cursor's traversal unchanged while the old pin is retained.

## Implementation acceptance R095-STORAGE-09

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate SPLIT-AND-MERGE-PROOF: use a bounded fixture whose insert splits one leaf and next delete merges a sibling. Interrupt replacement after child validation but before expected-root CAS; old qualified traversal remains intact. Only complete installed root permits fresh readers. Compare old and new ordered key oracle using pinned identities, then verify prior node reclaimed only when last protected reader releases witness.

## End-to-end schedule R100-S04-1

[Implementation schedule S04](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s04) · [Step 2](../../../crates/samueldb-storage-btree/src/engine.contract.md#end-to-end-schedule-r100-s04-2) · [Step 3](../../../crates/samueldb-storage-btree/src/lib.contract.md#end-to-end-schedule-r100-s04-3). Documentary acceptance only; not executed.

S04 private root candidate, phase 1: in the optional qualified B-tree candidate profile, build a copy-on-write root R2 from pinned R1 ordered edits. Control proves intervals and required shared immutable children against exact predecessor; fault changes writer/root at conditional compare just after R2 verification. Built R2 stays private/unselected and no forced overwrite; retain R1 pins for admitted readers and clean R2 only after proof never adopted.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: optional qualified B-tree fixture observes exact old root identity, retained child references, private replacement closure and conditional compare result during split followed by stale publication. Independently enumerate ordered keys under old root and matching successful control root; equal visible key counts are insufficient. Exposing uninstalled R2, losing R1 readers or reclaiming old pages before eligibility proof is no-go.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: optional tree builder composes qualified page/node validation, existing provider stage operation and pinned root/fence from storage authority. Construct complete copy-on-write candidate privately; compare original authoritative root and named required physical proof before owner switch. Do not couple to transaction implementation. Lost compare acks retain original candidate dependencies; do not replace stale root with latest and pretend same mutation succeeded.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: complete private copy-on-write root and current qualified fence permit conditional publication, not early visibility. Failed compare keeps old selected tree and permits retirement only of proved unreachable private candidate; lost compare reply retains both scopes for owner Resolve. No rebasing an old affected write as automatic fresh request or freeing protected old reader root early.

## Master clause reconciliation R118 M12-019

[Pinned master clause M12-019](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L634-L634) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m12-019). Reviewed-partial; design only, runtime NotRun.

A qualified immutable tree replacement may reuse children only via explicit validated references through the new root and comparator interval, never by shared page address or matching key count. A merge that moves a separator must prove affected boundary keys are reachable exactly once under both the replacement and already pinned prior root semantics. Candidate proof precedes publication and preserves old readers until drain.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: optional immutable B-tree replacement requires exact old root and fence, full reachable candidate layout and scoped required publication proofs. Without authorized compare or with uncertain install, keep original eligible readers protected and staged replacement nonauthoritative. Requalify original install attempt through owner plus actual current selected root before new readers or retirement; page completeness alone cannot promote.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Dependency boundary: optional copy-on-write tree consumes encoding-qualified comparator, storage-api/platform physical guarantees and resource checks; transaction/catalog logic is supplied as scoped context from owners, never direct imports for separators, application decisions or table authority. Missing expected root or interval coverage leaves candidate unpublished. Shared immutable children must be explicitly proven under current root before owner adoption.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet BTREE-STALE-SPLIT-INSTALL, NotRun: seed old pinned root and a valid private split/replacement view, then change expected authority before compare. Independent key oracle confirms old snapshot exact order remains, and stale candidate cannot appear in new current tree. Reviewer records predecessor compare, all verified member identities and old reader pins until drain; temporary verified pages do not qualify publication or early reclamation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L89: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-B31BDA00EF1AC3BDC445-813FFB0E44 | 12 | requirement_group |
| REQ-B31BDA00EF1AC3BDC445-6D2BA34116 | 17 | requirement_group |
| TEST-B31BDA00EF1AC3BDC445-A2E94225D0 | 22 | evidence_group |
| TEST-B31BDA00EF1AC3BDC445-FEAEA5B23F | 55 | evidence_group |
| TEST-B31BDA00EF1AC3BDC445-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-btree.md](../../../docs/implementation/crates/storage-btree.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: A tree mutation consumes expected PageRoot, writer fence and exact changed-key edits; build a private copy-on-write path, check separators and descendants, then conditionally publish once all required durability facts qualify. Losing compare releases only never-adopted pages; old reader root remains pinned. Fixture failed compare after successful split construction leaves old traversal complete and does not mount the candidate. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Verify separator order, split/merge reachability and generation isolation before publication.; existing IDs REQ-B31BDA00EF1AC3BDC445-813FFB0E44, REQ-B31BDA00EF1AC3BDC445-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R126; L90: Dependency boundary: optional copy-on-write tree consumes encoding-qualified comparator, storage-api/platform physical guarantees and resource checks; transaction/catalog logic is supplied as scoped context from owners, never direct imports for separators, application decisions or table authority. Missing expected root or interval coverage leaves candidate unpublished. Shared immutable children must be explicitly proven under current root before owner adoption.; existing IDs TEST-B31BDA00EF1AC3BDC445-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: Failure decision: complete private copy-on-write root and current qualified fence permit conditional publication, not early visibility. Failed compare keeps old selected tree and permits retirement only of proved unreachable private candidate; lost compare reply retains both scopes for owner Resolve. No rebasing an old affected write as automatic fresh request or freeing protected old reader root early. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Worksheet BTREE-STALE-SPLIT-INSTALL, NotRun: seed old pinned root and a valid private split/replacement view, then change expected authority before compare. Independent key oracle confirms old snapshot exact order remains, and stale candidate cannot appear in new current tree. Reviewer records predecessor compare, all verified member identities and old reader pins until drain; temporary verified pages do not qualify publication or early reclamation.; existing IDs TEST-B31BDA00EF1AC3BDC445-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-B31BDA00EF1AC3BDC445-813FFB0E44, REQ-B31BDA00EF1AC3BDC445-6D2BA34116 and existing verification identifiers TEST-B31BDA00EF1AC3BDC445-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Verified copy-on-write successor and predecessor fence to conditional publication attempt.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [node.contract.md](node.contract.md) · [engine.contract.md](engine.contract.md).

### Normative behaviour and paired acceptance

**REQ-B31BDA00EF1AC3BDC445-R153-01.** Tree MUST NOT publish candidate before complete root proof and owner comparison.

**TEST-B31BDA00EF1AC3BDC445-R153-01 (NotRun; verifies REQ-B31BDA00EF1AC3BDC445-R153-01).** NotRun — Build root R10 from R9 and lose comparison to R11; R10 remains private.

**REQ-B31BDA00EF1AC3BDC445-R153-02.** Unknown publication MUST retain candidate and predecessor protections pending owner resolution.

**TEST-B31BDA00EF1AC3BDC445-R153-02 (NotRun; verifies REQ-B31BDA00EF1AC3BDC445-R153-02).** NotRun — Lose R12 publication response with reader pinned R11; neither root reclaimed until resolve and pins permit.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Construct copy-on-write candidate privately from exact pinned predecessor and owner-supplied edits. Require complete validated candidate root/node proofs and current predecessor comparison for publication. Before cleanup of losing candidate, distinguish definite refusal from unknown selection: unknown retains both old and proposed root protections. Read visibility stays at its original pinned root.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [node.contract.md](node.contract.md) · [cursor.contract.md](cursor.contract.md) · [free_space.contract.md](../../samueldb-storage-native/src/free_space.contract.md).

**REQ-B31BDA00EF1AC3BDC445-R193-01.** Tree MUST retain predecessor/candidate protection and resolve original publication attempt before either retry or reclaim after lost selection reply.

**TEST-B31BDA00EF1AC3BDC445-R193-01 (NotRun; verifies REQ-B31BDA00EF1AC3BDC445-R193-01).** Build candidate R2 from R1, lose root-selection reply. Restart and try to reclaim R1 or submit R3; block until exact R2 outcome resolves. Old pinned cursor remains at R1; no double selection.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate B-tree provider profile requires exact comparator/layout/codec, source and dependency selection, and owner publication/visibility authority; no baseline activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### BT-V1 immutable edit/reference build
Input is validated old tree or explicit empty candidate source, original live scope-bound owner, independent next generation identity from fixture caller and one finite batch of strictly increasing unique key edits (Put(key,value) or Delete(key)); generation must be newer than predecessor and already admitted under caller fixture, no autonomous durable ID issue. Delete absent key is deterministic no-op; put replaces equal key; no duplicate edit keys; empty edit may rebuild private equivalent candidate at fresh generation, no durable publication. Read old verified leaf prefix in ascending key order; merge old row and edit cursors: old smaller retain/advance, edit smaller emit Put or ignore Delete/advance, equal emit Put or omit/advance both; drain remainder. Exact distinct output cardinality T counted by checked pass, second pass identical immutable inputs fills private admitted vector of T records (actual capacity paid, no growth). Hold old tree/pins and edit backing throughout. New tree owns all pages separately; full COW rebuild is first deterministic equivalent of split/merge, not in-place partial update, no sharing between generations. For T=0 one empty leaf. Otherwise partition T rows into g=ceil(T/K) = T//K + indicator(T%K≠0); group sizes q=T//g, first rem=T%g groups q+1, rest q. No zero group, ≤K; append leaves left-to-right, ordinal from 0. For any current level N>1 partition ordered child list by same rule g=ceil(N/K), each group contains at least two (K≥3 and N≥2) and ≤K. Emit parents left-to-right with first key and child ordinal; repeat while >1, strictly decreasing level count. Root last. Precompute checked level counts, page counts and exact frame-byte totals by group counts before allocation; all preheld capacity measured actual. Validate candidate via node proof. Budget stop leaves no usable candidate; release only candidate-specific backing, predecessor remains unchanged. No partial root selection, private candidate result doesn't confer logical mutation or commit. Time O(T+edits+old entries+pages) including fixed two-pass count/fill and build, checked resource work per observation/record/page. Mutable staging only within owner and never appears to cursor.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [node.contract.md](node.contract.md) · [page.contract.md](page.contract.md) · [cursor.contract.md](cursor.contract.md).

**REQ-B31BDA00EF1AC3BDC445-R195-01.** BT-V1 tree MUST deterministically create a separate complete validated generation from original authorized rows and unique sorted edits, with balanced grouping and no partial predecessor mutation.

**TEST-B31BDA00EF1AC3BDC445-R195-01 (NotRun; verifies REQ-B31BDA00EF1AC3BDC445-R195-01).** BT-03: K3 original (1,10),(3,30),(5,50); edits Put2=20,Delete3,Put5=55,Put6=60. New rows (1,10),(2,20),(5,55),(6,60), leaves2+2 and root count2 at ordinal2. Old range unchanged. Deny when second leaf backing not admitted, no candidate. Empty output one empty root. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-btree/src/tree.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): BT-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-B31BDA00EF1AC3BDC445-R196-01.** Preserve exact approved role crates/samueldb-storage-btree/src/tree.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-B31BDA00EF1AC3BDC445-R196-01 (NotRun; verifies REQ-B31BDA00EF1AC3BDC445-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-btree/src/tree.contract.md membership and scope BT-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-B31BDA00EF1AC3BDC445-R234-01.** Full immutable deterministic balanced rebuild, checked exact page count and per-frame measured backing, two-pass merge sorted distinct edits, old root untouched. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-B31BDA00EF1AC3BDC445-R234-01 (NotRun in design; verifies REQ-B31BDA00EF1AC3BDC445-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
