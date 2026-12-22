---
document_id: "SDB-DOC-AB1BCDE09C628CAD5223"
title: "Rust contract: crates/samueldb-index-btree/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 164
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-index-btree/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-index-btree/src/lib.contract.md"
implementation_path: "crates/samueldb-index-btree/src/lib.rs"
parent_contract: "docs/implementation/crates/index-btree.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AB1BCDE09C628CAD5223-813FFB0E44","REQ-AB1BCDE09C628CAD5223-6D2BA34116","REQ-AB1BCDE09C628CAD5223-R153-01","REQ-AB1BCDE09C628CAD5223-R153-02","REQ-AB1BCDE09C628CAD5223-R164-01"]
test_ids: ["TEST-AB1BCDE09C628CAD5223-A2E94225D0","TEST-AB1BCDE09C628CAD5223-054E306228","TEST-AB1BCDE09C628CAD5223-65BCA1FC25","TEST-AB1BCDE09C628CAD5223-R153-01","TEST-AB1BCDE09C628CAD5223-R153-02","TEST-AB1BCDE09C628CAD5223-R164-01"]
referenced_requirement_ids: ["F18","P099"]
prior_document_sha256: "3dcdf8b1a36f7879c64932ce9eda596e73f199b2e25edbc5eea524bed7b1bae1"
source_revision: "Rev145"
coverage_status: "R164 typed reference Query and advisory index design; Q0 scoped gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c154790cd5e4e876814edc0a3842e37580bd37af763ffa77ccfb3767755c47ad"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-AB1BCDE09C628CAD5223-813FFB0E44","REQ-AB1BCDE09C628CAD5223-6D2BA34116"],"dependency":["TEST-AB1BCDE09C628CAD5223-65BCA1FC25"],"verification":["TEST-AB1BCDE09C628CAD5223-65BCA1FC25"]}}
paired_requirement_tests: [{"requirement":"REQ-AB1BCDE09C628CAD5223-R153-01","test":"TEST-AB1BCDE09C628CAD5223-R153-01","status":"NotRun"},{"requirement":"REQ-AB1BCDE09C628CAD5223-R153-02","test":"TEST-AB1BCDE09C628CAD5223-R153-02","status":"NotRun"},{"requirement":"REQ-AB1BCDE09C628CAD5223-R164-01","test":"TEST-AB1BCDE09C628CAD5223-R164-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-index-btree/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-index-btree/src/lib.rs` · **Owner:** [index-btree authority](../../../docs/implementation/crates/index-btree.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F18](../../../docs/implementation/features/F18.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified descriptor and half-open typed key bounds → stable candidate run with row-ID multiplicity.

This file operates inside the index-btree boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use the named comparator for key placement, retain duplicate rows and update visible generation only with authority approval.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Comparator mismatch, incomplete shadow or unqualified snapshot returns ineligibility and planner-controlled fallback.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Range [-2,2) returns -2,0,1 and both duplicate key-1 rows, never key 2, after a concurrent catch-up mutation.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Derived index keys, candidate evidence and provider dispatch (R082)

For [lo,hi) choose the first physical entry whose logical key compares at or above lo and stop before the first key comparing at or above hi; break ties by stable row ID only after comparing logical key. In keys (1,A),(1,B),(2,C), range [1,2) yields both A and B and excludes C across a page split.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M39-143](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-143).

For a qualified exact ordered index seek, key comparator/order identity, endpoint inclusivity, source generation and coverage must match the bound query. A stale page summary under old collation cannot close a new comparator's range even when bytes are identical; independent authoritative reference or refusal is required, not swapping bounds implicitly.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ScopedRange, active generation and comparator witness; output verified candidate spans under same cut. Validate exact range endpoint roles and snapshot before seek; enumerate complete qualified path and reuse only if proof/lease still matches. Corruption closes cursor and yields ineligible reference choice or refusal. Fixture: [1,3) with keys 1,2,3 yields 1,2; seek under old comparator cannot certify even an apparently valid empty range.

## Paired interface R092 · Q09

[Integration rule Q09](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q09) · [Counterpart](../../../crates/samueldb-index-api/src/index.contract.md).

Q09 producer for index-api/index. Bind full typed bound comparison, query lease/generation and coverage before enumerating, then seal range/cut evidence for exact refinement. Close speculative cursor on mismatch. Fixture: seek [2,4) contains 2 and 3 but not 4; stale comparator under identical key bytes refuses authority to suppress rows.

## Implementation acceptance R094-QUERY-08

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A08 ordered bound and old pin. Use qualified keys 1,2,3 and compare [1,3) at admitted comparator generation c1 with same typed range presented to a c2 index lacking the old cut. First candidate stream proves 1,2 and exclusion of 3; second must go to independently authorized same-cut reference or refuse. Never release an empty c2 cursor as success or retire a pinned c1 solely because it lost new admissions.

## End-to-end schedule R100-Q04-2

[Implementation schedule Q04](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q04) · [Step 1](../../../crates/samueldb-index-api/src/index_key.contract.md#end-to-end-schedule-r100-q04-1) · [Step 3](../../../crates/samueldb-index-api/src/index_error.contract.md#end-to-end-schedule-r100-q04-3). Documentary acceptance only; not executed.

Q04 role 2. Enumerate all candidate occurrences under exact same type/cut/descriptor, including aa but excluding z, while retaining proof of bounded cover. If qualified provider reports incomplete suffix, do not turn valid-looking partial range into EOF. Close cursor under owning lease, output no completeness proof on control.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For independently qualified ordered access, gather actual cut, comparator, range-end flags, candidate occurrence sequence and cursor ownership. Independent typed Text comparison over [aa,z) retains aa and excludes z, regardless of CV1 length ordering. A stale comparator accepted, late missing index page reported as ordinary EOF, or returned cursor retaining untracked ownership blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build optional ordered candidates using admitted index-api descriptor and generation-bound comparator, exact typed bounds and qualified storage/provider port already supplied by owner. Verify coverage and guarded seek, return private candidate extent to query for written semantics and policy refinement. Incompatible comparator or unavailable page cover closes owned cursor, never authorizes stale read or lexicographic complete-frame ordering as fallback.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Under qualified original cut and comparator, ordered range [aa,z) may send covered candidates including aa excluding z to refinement. If last page is unavailable or comparator witness belongs to different generation, provider closes provisional range cursor without reporting EOF. Retry only through a fresh qualified lease at the same cut or query-owned reference; do not seek using complete-frame byte order to force closure.

## Master clause reconciliation R118 M16-004

[Pinned master clause M16-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L878-L878) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m16-004). Reviewed-partial; design only, runtime NotRun.

Represent seek coverage in the admitted typed comparator domain and retain both original inclusive-lower and exclusive-upper roles even when one endpoint is absent. A physical page boundary cannot replace the last verified logical key or satisfy an adjacent gap by raw key bytes. Verify that each continuation advances under the same scoped descriptor without skipping a proved interval; an invalid boundary invalidates the candidate path, not base data.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified ordered derived B-tree over same typed comparator; G1-V LV6 proves only reference half-open scan, not this index family. Need exact typed range/order parity at pinned cut, stale-generation and cover-gap negatives plus lease drain. Until individually measured refuse B-tree selection or use same-cut admitted reference; sorted physical bytes alone cannot certify logical order.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use permitted index-api/types/encoding/resource/error along the qualified ordered provider seam with lease/cut supplied by owner. Produce typed cover and candidate roles, not catalog state or query publication; no direct catalog, query or physical-engine dependency. Unsupported comparator or missing page evidence returns ineligible/incomplete and closes owned seek without pretending foregone candidates are absent.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Under independently qualified exact B-tree seek over Text aa,bb,z, verify candidates for [aa,z) through independent declared payload comparator: aa,bb only. Corrupt expected continuation page or substitute comparator generation while retaining raw bytes, requiring no certified range/empty result. Reviewer retains logical bound roles, pinned cut/generation proof, exact independently refined result and closed cursor under any fallback.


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
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L59: literal candidate | Review context |
| Determinism | L65: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L95: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L27: Derived index keys, candidate evidence and provider dispatch (R082) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-index-btree/src/lib.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-AB1BCDE09C628CAD5223-813FFB0E44 | 12 | requirement_group |
| REQ-AB1BCDE09C628CAD5223-6D2BA34116 | 17 | requirement_group |
| TEST-AB1BCDE09C628CAD5223-A2E94225D0 | 22 | evidence_group |
| TEST-AB1BCDE09C628CAD5223-054E306228 | 61 | evidence_group |
| TEST-AB1BCDE09C628CAD5223-65BCA1FC25 | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/index-btree.md](../../../docs/implementation/crates/index-btree.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R086; L42: Input ScopedRange, active generation and comparator witness; output verified candidate spans under same cut. Validate exact range endpoint roles and snapshot before seek; enumerate complete qualified path and reuse only if proof/lease still matches. Corruption closes cursor and yields ineligible reference choice or refusal. Fixture: [1,3) with keys 1,2,3 yields 1,2; seek under old comparator cannot certify even an apparently valid empty range. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Use the named comparator for key placement, retain duplicate rows and update visible generation only with authority approval.; existing IDs REQ-AB1BCDE09C628CAD5223-813FFB0E44, REQ-AB1BCDE09C628CAD5223-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: Use permitted index-api/types/encoding/resource/error along the qualified ordered provider seam with lease/cut supplied by owner. Produce typed cover and candidate roles, not catalog state or query publication; no direct catalog, query or physical-engine dependency. Unsupported comparator or missing page evidence returns ineligible/incomplete and closes owned seek without pretending foregone candidates are absent.; existing IDs TEST-AB1BCDE09C628CAD5223-65BCA1FC25 | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: Under qualified original cut and comparator, ordered range [aa,z) may send covered candidates including aa excluding z to refinement. If last page is unavailable or comparator witness belongs to different generation, provider closes provisional range cursor without reporting EOF. Retry only through a fresh qualified lease at the same cut or query-owned reference; do not seek using complete-frame byte order to force closure. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R132; L102: Under independently qualified exact B-tree seek over Text aa,bb,z, verify candidates for [aa,z) through independent declared payload comparator: aa,bb only. Corrupt expected continuation page or substitute comparator generation while retaining raw bytes, requiring no certified range/empty result. Reviewer retains logical bound roles, pinned cut/generation proof, exact independently refined result and closed cursor under any fallback.; existing IDs TEST-AB1BCDE09C628CAD5223-65BCA1FC25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-AB1BCDE09C628CAD5223-813FFB0E44, REQ-AB1BCDE09C628CAD5223-6D2BA34116 and existing verification identifiers TEST-AB1BCDE09C628CAD5223-65BCA1FC25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed half-open bounds and pinned descriptor to ordered candidate run.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [index-btree.md](../../../docs/implementation/crates/index-btree.md).

### Normative behaviour and paired acceptance

**REQ-AB1BCDE09C628CAD5223-R153-01.** Ordered provider MUST preserve duplicates under qualified comparator and stable row identity.

**TEST-AB1BCDE09C628CAD5223-R153-01 (NotRun; verifies REQ-AB1BCDE09C628CAD5223-R153-01).** NotRun — Seek [4,8) with two row IDs at key 5 and key 8; receive both 5 entries, never 8.

**REQ-AB1BCDE09C628CAD5223-R153-02.** Missing final extent MUST refuse complete range instead of treating a prefix as final.

**TEST-AB1BCDE09C628CAD5223-R153-02 (NotRun; verifies REQ-AB1BCDE09C628CAD5223-R153-02).** NotRun — Disconnect final page of [10,15) after 11; no complete cover witness.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Design-only first G1-V adjunct. The reference implementation is the only selected query path; no physical provider, online activation, dependency, format, write, runtime claim or D4 promotion is implied.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [index_descriptor.contract.md](../../samueldb-index-api/src/index_descriptor.contract.md) · [index_provider.contract.md](../../samueldb-index-api/src/index_provider.contract.md) · [index_scan.contract.md](../../samueldb-index-api/src/index_scan.contract.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md).

**REQ-AB1BCDE09C628CAD5223-R164-01.** B-tree candidate MUST remain unavailable to first G1-V execution. A future scoped qualification must prove exact typed endpoints, comparator ordering and complete immutable snapshot coverage independently of the physical page layout, with exact authoritative row refinement and canonical pagination.

**TEST-AB1BCDE09C628CAD5223-R164-01 (NotRun; verifies REQ-AB1BCDE09C628CAD5223-R164-01).** NotRun: A stale page summary reports a complete range while omitting its true upper-bound-adjacent key; optional qualification refuses, and first G1-V returns only its exact reference page.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.
