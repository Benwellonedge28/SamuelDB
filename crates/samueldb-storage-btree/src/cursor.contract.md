---
document_id: "SDB-DOC-39F351CFFF4833A65A9D"
title: "Rust contract: crates/samueldb-storage-btree/src/cursor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-btree/src/cursor.rs"
contract_level: 4
design_path: "crates/samueldb-storage-btree/src/cursor.contract.md"
implementation_path: "crates/samueldb-storage-btree/src/cursor.rs"
parent_contract: "docs/implementation/crates/storage-btree.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-39F351CFFF4833A65A9D-813FFB0E44","REQ-39F351CFFF4833A65A9D-6D2BA34116","REQ-39F351CFFF4833A65A9D-R153-01","REQ-39F351CFFF4833A65A9D-R153-02","REQ-39F351CFFF4833A65A9D-R193-01","REQ-39F351CFFF4833A65A9D-R195-01","REQ-39F351CFFF4833A65A9D-R196-01"]
test_ids: ["TEST-39F351CFFF4833A65A9D-A2E94225D0","TEST-39F351CFFF4833A65A9D-8B424E012D","TEST-39F351CFFF4833A65A9D-462CB555EF","TEST-39F351CFFF4833A65A9D-R153-01","TEST-39F351CFFF4833A65A9D-R153-02","TEST-39F351CFFF4833A65A9D-R193-01","TEST-39F351CFFF4833A65A9D-R195-01","TEST-39F351CFFF4833A65A9D-R196-01"]
referenced_requirement_ids: ["F48","P099"]
prior_document_sha256: "b9908fd87953626cf9920d45dc9c725b1c0a5340390740b03bb89679acdfa92c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3c2922703269f977c710b2c94a5f4472a0d96fbe2678e1e947c1bfc6e52be933"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-39F351CFFF4833A65A9D-813FFB0E44","REQ-39F351CFFF4833A65A9D-6D2BA34116"],"dependency":["TEST-39F351CFFF4833A65A9D-462CB555EF"],"verification":["TEST-39F351CFFF4833A65A9D-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-39F351CFFF4833A65A9D-R153-01","test":"TEST-39F351CFFF4833A65A9D-R153-01","status":"NotRun"},{"requirement":"REQ-39F351CFFF4833A65A9D-R153-02","test":"TEST-39F351CFFF4833A65A9D-R153-02","status":"NotRun"},{"requirement":"REQ-39F351CFFF4833A65A9D-R193-01","test":"TEST-39F351CFFF4833A65A9D-R193-01","status":"NotRun"},{"requirement":"REQ-39F351CFFF4833A65A9D-R195-01","test":"TEST-39F351CFFF4833A65A9D-R195-01","status":"NotRun"},{"requirement":"REQ-39F351CFFF4833A65A9D-R196-01","test":"TEST-39F351CFFF4833A65A9D-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate B-tree provider profile requires exact comparator/layout/codec, source and dependency selection, and owner publication/visibility authority; no baseline activation."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["BT-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-btree/src/cursor.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-btree/src/cursor.rs` · **Owner:** [storage-btree authority](../../../docs/implementation/crates/storage-btree.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F48](../../../docs/implementation/features/F48.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Pinned immutable tree root, qualified comparator, direction and exact typed range → bounded ordered traversal or refusal.

This file operates inside the storage-btree boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check scope, root/comparator, direction, bounds and exact last delivered key/occurrence position at every resume.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject stale, incompatible or out-of-scope cursor; never rebind to a successor tree implicitly.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** An older counted root retains its route through a concurrent split; a reused cursor cannot move to uncounted successor pages.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Generation-bound storage and immutable B-tree publication (R080)

Traverse under a pinned comparator and root; an optional leaf-link hint must agree with ancestry under that root. A split under a later root cannot change paused reader continuation.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M12-041](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-041), [M12-037](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-037).

Keep B-tree cursor page reads, fallback/base visits and verified index results distinct in optional usage observations; count successful delivered scan work under its pinned root and record cancelled traversals separately. A planner choosing an index with stale membership cannot supply a successful index use sample by reading an alternate base. Advice may not discard required roots or change index compatibility.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

RangeCursor returns ordered keys against one admitted pinned PageRoot. Verify position and edge traversal under the same comparator and reference root, enforce bounds on every delivered page, and hold the pin until all page work drains. Fixture bounded reverse traversal returns the same keys in reverse relative to forward oracle; a sibling edge from a new root cannot complete that cursor after a concurrent split.

## Paired interface R090 · B05

[Integration rule B05](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b05) · [Counterpart](../../../crates/samueldb-storage-btree/src/tree.contract.md).

B05 consumer of storage-btree/src/tree: qualify pinned root, typed bounds/direction and exact last delivered total-order position; follow only references valid under that root and drain page work before releasing counted pin. Stale/incompatible cursor fails rather than jumping onto successor tree. Fixture paused reverse traversal across concurrent split resumes same old ordered sequence.

## Implementation acceptance R095-STORAGE-10

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate TWO-DIRECTION-BOUNDARY: under one pinned root and half-open typed interval, traverse forward and reverse over shared prefix keys, pausing exactly before each leaf transition. Results must reverse each other with no duplicates or omitted eligible peers. Inject stale sibling reference at one transition: reject affected next chunk and preserve exact last delivery position rather than consulting newer tree; drain page borrowers.

## End-to-end schedule R099-S04-3

[Implementation schedule S04](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s04) · [Step 1](../../../crates/samueldb-storage-btree/src/page.contract.md#end-to-end-schedule-r099-s04-1) · [Step 2](../../../crates/samueldb-storage-btree/src/node.contract.md#end-to-end-schedule-r099-s04-2). Documentary acceptance only; not executed.

S04 observed traversal, phase 3: an old cursor is pinned before topology candidate verification. Continue old ordered range after candidate refusal; exact control cursor on separately published matching root sees well-formed new order. No traversal follows rejected page link, no update of last delivered cursor on failed chunk. Reverse control range must be reverse of forward result within same root and typed half-open bounds. Cancel after second chunk and prove only its pin eventually released.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: at named B-tree cursor scope record exact bound, direction, continuation and ancestry witness while crossing a shared-prefix leaf boundary. Independent ordered oracle exercises inclusive lower/exclusive upper and reverse equivalent range. Replace sibling hint with qualified-layout page from different root; no emitted wrong-root key or terminal success may precede failure. Cursor-owned pin accounting drains exactly once without retiring siblings' roots.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: require exact scoped PageRoot lease and admitted typed comparator/range from provider engine and node topology validated under same root. Resolve bounds, reserve bounded work and advance on proved ordered delivery to existing ReadRange consumer. Release borrowed traversal state before final root pin. Stale token or changed root cannot become scan continuation; do not follow unqualified sibling hints or switch providers during traversal.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: verified delivered keys advance the cursor only under its original pinned root and typed interval. A malformed descendant or stale root refuses that chunk without successful EOF or skipping past undisclosed keys. Drain owned page readers before yielding root pin; resume with exact last delivered position and still-qualified pin, or separately authorize new read, never silently substitute a newer root.

## Master clause reconciliation R119 M12-037

[Pinned master clause M12-037](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L658-L658) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m12-037). Reviewed-partial; design only, runtime NotRun.

For workload locality advice, separate reuse in ordered logical key intervals from movement between physical pages under a pinned comparator/root. Reset or stratify the cohort on reorganization so identical keys relocated to new objects are not treated as loss of logical locality. Only serve/redact authorized scoped aggregate evidence; sample cannot qualify a stale continuation or trigger cursor migration to another root.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: the later optional B-tree range cursor must prove exact pinned published root, typed comparator, qualified direction/range and same-root ancestry before delivering ranges. Stale successor hint or lost pin stops traversal and protects original charged borrower until drained; cannot use readable new root. Requalify exact rooted continuation or authorize a separately named new read before release.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: optional B-tree traversal consumes qualified storage-api pin/context with encoding comparator and resource bounds. It may not import query or catalog to re-resolve an expired cursor, nor use native concrete page internals to bypass root admission. Refuse wrong comparator/root or unavailable complete range; preserve exact pinned position rather than resuming into current tree.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet BTREE-REVERSE-AT-SPLIT, NotRun: optional provider fixture pins two leaf pages with repeated key prefixes under exact typed comparator, then publishes qualified split while a reverse cursor is between old leaves. Independent sorted-key oracle expects old root complete interval in reverse without duplicates or missing keys; wrong-root borrowed continuation must refuse. Reviewer retains typed bounds, last delivered coordinates, exact root scope and final counted release trace.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-015

**Optional btree key comparator.**

- **Input and exact expected result:** Later qualified B-tree typed Integer range over [-256,-2^128,0,2^128] has independent ascending [-2^128,-256,0,2^128], and reverse exact opposite if separately admitted optional cursor supports it. Raw CV1 frame byte order cannot establish tree ordering.
- **Scope, failure and reviewer evidence:** Check qualified root/comparator and boundary continuation. Wrong-root sibling evidence or unqualified comparator fails before complete result; optional B-tree is not the synthetic D1C ascending reference scan.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L111: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L95: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-39F351CFFF4833A65A9D-813FFB0E44 | 12 | requirement_group |
| REQ-39F351CFFF4833A65A9D-6D2BA34116 | 17 | requirement_group |
| TEST-39F351CFFF4833A65A9D-A2E94225D0 | 22 | evidence_group |
| TEST-39F351CFFF4833A65A9D-8B424E012D | 61 | evidence_group |
| TEST-39F351CFFF4833A65A9D-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-btree.md](../../../docs/implementation/crates/storage-btree.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: RangeCursor returns ordered keys against one admitted pinned PageRoot. Verify position and edge traversal under the same comparator and reference root, enforce bounds on every delivered page, and hold the pin until all page work drains. Fixture bounded reverse traversal returns the same keys in reverse relative to forward oracle; a sibling edge from a new root cannot complete that cursor after a concurrent split. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check scope, root/comparator, direction, bounds and exact last delivered key/occurrence position at every resume.; existing IDs REQ-39F351CFFF4833A65A9D-813FFB0E44, REQ-39F351CFFF4833A65A9D-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R128; L96: Dependency check: optional B-tree traversal consumes qualified storage-api pin/context with encoding comparator and resource bounds. It may not import query or catalog to re-resolve an expired cursor, nor use native concrete page internals to bypass root admission. Refuse wrong comparator/root or unavailable complete range; preserve exact pinned position rather than resuming into current tree.; existing IDs TEST-39F351CFFF4833A65A9D-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: Failure decision: verified delivered keys advance the cursor only under its original pinned root and typed interval. A malformed descendant or stale root refuses that chunk without successful EOF or skipping past undisclosed keys. Drain owned page readers before yielding root pin; resume with exact last delivered position and still-qualified pin, or separately authorize new read, never silently substitute a newer root. | Review applicability and completeness |
| Acceptance evidence | L98–103, Implementation evidence packet R134; L102: Worksheet BTREE-REVERSE-AT-SPLIT, NotRun: optional provider fixture pins two leaf pages with repeated key prefixes under exact typed comparator, then publishes qualified split while a reverse cursor is between old leaves. Independent sorted-key oracle expects old root complete interval in reverse without duplicates or missing keys; wrong-root borrowed continuation must refuse. Reviewer retains typed bounds, last delivered coordinates, exact root scope and final counted release trace.; existing IDs TEST-39F351CFFF4833A65A9D-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-39F351CFFF4833A65A9D-813FFB0E44, REQ-39F351CFFF4833A65A9D-6D2BA34116 and existing verification identifiers TEST-39F351CFFF4833A65A9D-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Pinned immutable root, comparator and direction to bounded ordered physical traversal.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [tree.contract.md](tree.contract.md) · [node.contract.md](node.contract.md).

### Normative behaviour and paired acceptance

**REQ-39F351CFFF4833A65A9D-R153-01.** Cursor MUST preserve admitted root across page resume.

**TEST-39F351CFFF4833A65A9D-R153-01 (NotRun; verifies REQ-39F351CFFF4833A65A9D-R153-01).** NotRun — Pause after key 9 at root R1; install R2 with new key 10, then resume; R1 only or typed refusal.

**REQ-39F351CFFF4833A65A9D-R153-02.** Cursor MUST release its own lease after expiration without silently replacing root.

**TEST-39F351CFFF4833A65A9D-R153-02 (NotRun; verifies REQ-39F351CFFF4833A65A9D-R153-02).** NotRun — Expire reverse scan of [2,8) mid-page and verify borrower drain before root lease release.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use a private cursor bound to one immutable root, exact typed range and comparator, with current page lease and last emitted logical coordinate. Resume opens only a qualified next child from the original root traversal, never a newer root or a bytewise key comparator. Emit each eligible logical coordinate at most once; if lease/budget expires, distinguish incomplete traversal from original-root EOF.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [node.contract.md](node.contract.md) · [tree.contract.md](tree.contract.md).

**REQ-39F351CFFF4833A65A9D-R193-01.** Cursor MUST preserve exact original root and range semantics when advancing across page boundaries, or return explicit noncompletion.

**TEST-39F351CFFF4833A65A9D-R193-01 (NotRun; verifies REQ-39F351CFFF4833A65A9D-R193-01).** Range [2,8), original root R1 contains keys 2,5,7 across two leaves and R2 later includes 6. Expire R1 lease after 5; no 6 or 7 from R2 and no EOF success. With intact R1 resume exactly to 7 then original EOF.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate B-tree provider profile requires exact comparator/layout/codec, source and dependency selection, and owner publication/visibility authority; no baseline activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### BT-V1 exact page-tree traversal
Consume only fully verified immutable tree/pin; cursor owns charged position and borrowed root lease. Query exact u64 half-open [lower,upper) or unbounded endpoint explicitly selected; lower>upper invalid, equal gives verified empty, do not use max-key+1 sentinel. Point lookup K use branch separators to find greatest first-key≤K by bounded binary search (or empty if below first); follow checked child ordinal, leaf binary search equality; map absence only after verified node/root. Range scan uses verified leaf prefix and bound seek in first qualifying leaf; private state current leaf ordinal and slot; skip ordered keys below lower then emit in order until first ≥upper or original leaf end. A descending mode, arbitrary comparator or duplicate keys is not selected. For range output, count exact selected records and reserve measured fixed Vec capacity, fill second identical pinned scan preserving order; no streaming partial success in this profile. Denied grant/refused comparison or expired original pin discards partial output, no graft newer generation or synthesized EOF. Checked visits/work and actual backing released outside terminal move. Caller output records are owned copied scalar values, not page borrows; original cursor/root must drain when returning.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [tree.contract.md](tree.contract.md) · [node.contract.md](node.contract.md).

**REQ-39F351CFFF4833A65A9D-R195-01.** BT-V1 cursor MUST preserve exact immutable original range/point semantics, including proved absence and all-or-none bounded copied range result.

**TEST-39F351CFFF4833A65A9D-R195-01 (NotRun; verifies REQ-39F351CFFF4833A65A9D-R195-01).** BT-04: old root keys1,3,5 and rebuilt root1,2,5,6; range [2,6) on old returns3,5, on new2,5, max-u64 query point uses equality without upper overflow. Pin loss after first old output staging: no returned partial vector; old unchanged. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-btree/src/cursor.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): BT-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-btree.md](../../../docs/implementation/crates/storage-btree.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-39F351CFFF4833A65A9D-R196-01.** Preserve exact approved role crates/samueldb-storage-btree/src/cursor.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-39F351CFFF4833A65A9D-R196-01 (NotRun; verifies REQ-39F351CFFF4833A65A9D-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-btree/src/cursor.contract.md membership and scope BT-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-39F351CFFF4833A65A9D-R234-01.** Binary descent for exact point or bounded seek, original ascending leaf traversal and complete copied output, explicit unbounded endpoints and original liveness checks. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-39F351CFFF4833A65A9D-R234-01 (NotRun in design; verifies REQ-39F351CFFF4833A65A9D-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
