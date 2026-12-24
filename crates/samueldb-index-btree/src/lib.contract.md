---
document_id: "SDB-DOC-AB1BCDE09C628CAD5223"
title: "Rust contract: crates/samueldb-index-btree/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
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
requirement_ids: ["REQ-AB1BCDE09C628CAD5223-813FFB0E44","REQ-AB1BCDE09C628CAD5223-6D2BA34116","REQ-AB1BCDE09C628CAD5223-R153-01","REQ-AB1BCDE09C628CAD5223-R153-02","REQ-AB1BCDE09C628CAD5223-R164-01","REQ-AB1BCDE09C628CAD5223-R193-01","REQ-AB1BCDE09C628CAD5223-R196-01","REQ-AB1BCDE09C628CAD5223-R197-01","REQ-AB1BCDE09C628CAD5223-R197-02","REQ-AB1BCDE09C628CAD5223-R234-01"]
test_ids: ["TEST-AB1BCDE09C628CAD5223-A2E94225D0","TEST-AB1BCDE09C628CAD5223-054E306228","TEST-AB1BCDE09C628CAD5223-65BCA1FC25","TEST-AB1BCDE09C628CAD5223-R153-01","TEST-AB1BCDE09C628CAD5223-R153-02","TEST-AB1BCDE09C628CAD5223-R164-01","TEST-AB1BCDE09C628CAD5223-R193-01","TEST-AB1BCDE09C628CAD5223-R196-01","TEST-AB1BCDE09C628CAD5223-R197-01","TEST-AB1BCDE09C628CAD5223-R197-02","TEST-AB1BCDE09C628CAD5223-R234-01"]
referenced_requirement_ids: ["F18","P099"]
prior_document_sha256: "3dcdf8b1a36f7879c64932ce9eda596e73f199b2e25edbc5eea524bed7b1bae1"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "11999f9bb7924e37fde3571694cbbd7b4723244bfcc0a678c37239758b304b13"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-AB1BCDE09C628CAD5223-813FFB0E44","REQ-AB1BCDE09C628CAD5223-6D2BA34116"],"dependency":["TEST-AB1BCDE09C628CAD5223-65BCA1FC25"],"verification":["TEST-AB1BCDE09C628CAD5223-65BCA1FC25"]}}
paired_requirement_tests: [{"requirement":"REQ-AB1BCDE09C628CAD5223-R153-01","test":"TEST-AB1BCDE09C628CAD5223-R153-01","status":"NotRun"},{"requirement":"REQ-AB1BCDE09C628CAD5223-R153-02","test":"TEST-AB1BCDE09C628CAD5223-R153-02","status":"NotRun"},{"requirement":"REQ-AB1BCDE09C628CAD5223-R164-01","test":"TEST-AB1BCDE09C628CAD5223-R164-01","status":"NotRun"},{"requirement":"REQ-AB1BCDE09C628CAD5223-R193-01","test":"TEST-AB1BCDE09C628CAD5223-R193-01","status":"NotRun"},{"requirement":"REQ-AB1BCDE09C628CAD5223-R196-01","test":"TEST-AB1BCDE09C628CAD5223-R196-01","status":"NotRun"},{"requirement":"REQ-AB1BCDE09C628CAD5223-R197-01","test":"TEST-AB1BCDE09C628CAD5223-R197-01","status":"NotRun"},{"requirement":"REQ-AB1BCDE09C628CAD5223-R197-02","test":"TEST-AB1BCDE09C628CAD5223-R197-02","status":"NotRun"},{"requirement":"REQ-AB1BCDE09C628CAD5223-R234-01","test":"TEST-AB1BCDE09C628CAD5223-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Select node/page split and immutable-generation format with exact comparator and complete scan witness."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"Owner approval exact private test attachment to approved IX-BTREE-F1. Real commit-aligned P071 capture, physical page update/CAS, root authority, generation pins and quarantine remain independently held. Rust NotRun."}
approved_design_scopes: ["IX-BTREE-F1: D4 scoped; runtime NotRun"]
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


## Revision 193 — Remaining source-companion contract reconciliation

Use the pinned descriptor comparator for seek and page boundaries, with stable row discriminator for equal logical keys. Neither canonical-byte order nor physical sibling adjacency alone is proof of coverage; verify monotonic range traversal and original generation. An interrupted split/refresh must not change an existing reader generation. Exact predicates and policy remain query-owner work.

Controlling design references: [index-btree.md](../../../docs/implementation/crates/index-btree.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md).

**REQ-AB1BCDE09C628CAD5223-R193-01.** B-tree range enumeration MUST preserve every row in an equal-key run spanning leaf boundaries.

**TEST-AB1BCDE09C628CAD5223-R193-01 (NotRun; verifies REQ-AB1BCDE09C628CAD5223-R193-01).** Two consecutive leaves contain (Int7,rowA), (Int7,rowB), (Int8,rowC). An admitted [7,8) range includes A and B exactly once; if second leaf original-generation evidence unavailable, incomplete rather than one row.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Select node/page split and immutable-generation format with exact comparator and complete scan witness..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Immutable bulk-built Text B-tree: sort qualified rows by exact raw UTF8 comparator then row ID via charged stable insertion. Canonical CV1 Text bytes obtained from Encoding only for qualified key evidence, not physical order. Select admitted page slot capacity B≥2 (staging config, not semantic row limit). Partition sorted entries into contiguous leaves of ≤B, then group ≤B child references into branches repeatedly until one root; empty explicit empty root. Branch min/max logical keys from descendant contents; verify root full sorted inventory. Charged explicit traversal stack, no recursive host stack assumption. Equality and half-open [lo,hi) traverse every child whose closed logical min/max may intersect, including duplicate key across leaves; test each exact key. Output in key/row order, no dedupe equal keys, no live page update or disk format. Reversed bounds InvalidValue, equal range empty after full proof. Cursor buffered only.

IX-*-F1 synthetic immutable candidate profiles: actual typed candidate index construction/retrieval on complete admitted in-memory original fixture source; no live provider, persistence, transaction maintenance, catalog activation, public query release or policy implementation. Each family independently selected. Scope=(source identity,tenant,relation,catalog/descriptor epoch,policy scope,original cut,generation), each identity exact owner-supplied fixture witness. Row identity nonzero private 16-byte identity separate from logical key. Expected complete row ID inventory separately supplied before family stage, exact comparison of independently supplied identities against complete observed records; reject duplicates/missing/additions after charged original enumeration, never infer empty from incomplete. Private IndexStage retains exact descriptor/generation and origin source borrow tied to lifetime; no new live lease. Current fixture policy/scope checked at admission and final candidate transfer; no live authority claim. Candidate result = complete private ordered list of row IDs, optionally positions/scores as named family plus exact origin/descriptor/cut witness. Candidate completeness only relative to declared fixture predicate; not public result, public row truth or actual database coverage. No fallback, automatic provider installation or cursor migration.

Use existing RequestGrant, immutable borrowed inputs and measured retained tickets/charged backing. Exact same-domain Types comparators when admitted; Rational math only through a selected permitted Numeric edge. Checked extent/work, fallible measured capacity, no unchecked code or infallible allocating Clone. Validate scope/selector/cut/generation/descriptor and current stop before payload. Invalid semantic evidence only after charged complete observation; unsupported operation distinct from incomplete/corrupt proof; uninspected data gives only actual scoped refusal. Stage all private row IDs/keys/scores/positions separately charged; final whole result after origin proof and current grant; no partial prefix. Dispose each backing before refund, retain unresolved custody on uncertain cleanup. Stable exact comparisons, no fixed logical limit or host float. No live provider/cutover qualification.

Graph: existing x86_64-unknown-linux-gnu edition2021 lib targets, default-off independent family selector ix-btree-f1/ix-hash-f1/ix-inverted-f1/ix-spatial-f1/ix-vector-f1 selects index-api local-fixture selector and existing g1-v default-off dependencies. Index API exact seven roles index,index_descriptor,index_error,index_key,index_provider,index_scan,lib; API→Types,Core,Resource,Error. Family one existing lib.rs; family→API,Types,Resource,Error; additional Encoding for B-tree/Hash and Numeric for Spatial/Vector only. Inherited closure Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. If Encoding selected Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource. Existing G1-V roles Types9, Numeric13, Core11, Registry7, Resource8, Error7; B-tree/Hash add Encoding10,Platform6. API+family+55 dependencies=63, B-tree/Hash add16=79. No other role, source, dependency, proc-macro/dev/build/external edge or target. Private fixtures inside existing lib; no actual manifest or source, no build or runtime evidence.

Controlling design references: [index-btree.md](../../../docs/implementation/crates/index-btree.md) · [index-api.md](../../../docs/implementation/crates/index-api.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md) · [type_descriptor.contract.md](../../samueldb-types/src/type_descriptor.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [index.contract.md](../../samueldb-index-api/src/index.contract.md).

**REQ-AB1BCDE09C628CAD5223-R196-01.** IX-BTREE-F1 MUST build and retrieve actual complete original-fixture candidates under its named exact algorithm, no live effect.

**TEST-AB1BCDE09C628CAD5223-R196-01 (NotRun; verifies REQ-AB1BCDE09C628CAD5223-R196-01).** IB01 B=2 leaves (a,A),(b,B) and (b,C),(c,D); equality b and [b,c) both B,C; [b,b) empty; incomplete stage refuses. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-index-btree/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): IX-BTREE-F1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [index-btree.md](../../../docs/implementation/crates/index-btree.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-AB1BCDE09C628CAD5223-R197-01.** Preserve exact approved role crates/samueldb-index-btree/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-AB1BCDE09C628CAD5223-R197-01 (NotRun; verifies REQ-AB1BCDE09C628CAD5223-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-index-btree/src/lib.contract.md membership and scope IX-BTREE-F1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

One private cfg(test)-only child of crates/samueldb-index-btree/src/lib.rs under exact default-off ix-btree-f1 selected native library/unit invocation, relative path ../../../tests/fault/online_index_cutover.rs resolves to original tests/fault/online_index_cutover.rs. Preserve inline fixtures. No separate Cargo target, dependency or source relocation; no ordinary module or public reexport; verify future compiler unit graph and exact private path. Only same selected semantic role allowed, not feature-union; actual compile and Rust test NotRun. Source-local test obligations: Invoke selected immutable stage build/seek through private child, compare independent W4/W6 candidate identities and preserve source stage generation.

Controlling design references: [index-btree.md](../../../docs/implementation/crates/index-btree.md) · [online_index_cutover.contract.md](../../../tests/fault/online_index_cutover.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-AB1BCDE09C628CAD5223-R197-02.** IX-BTREE-F1 source leaf MUST bind its private child to the exact scoped semantic operation and expose no live effect.

**TEST-AB1BCDE09C628CAD5223-R197-02 (NotRun; verifies REQ-AB1BCDE09C628CAD5223-R197-02).** OI-SOURCE01: Invoke selected immutable stage build/seek through private child, compare independent W4/W6 candidate identities and preserve source stage generation. Actual source-local Rust invocation NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** Owner approval exact private test attachment to approved IX-BTREE-F1. Real commit-aligned P071 capture, physical page update/CAS, root authority, generation pins and quarantine remain independently held. Rust NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 selected immutable fixture source candidate

REQ-AB1BCDE09C628CAD5223-R234-01: Immutable typed Text tree using actual Encoding CV1 key evidence and Types logical comparator; charged stable insertion, configurable page slots≥2, bounded contiguous leaf/branch tree and explicit stack traversal across duplicate boundaries.

TEST-AB1BCDE09C628CAD5223-R234-01: IB01 actual host-linked CV1, duplicate b in adjacent leaves, [b,c), equal/reversed range, incomplete/stale cut and independently supplied W4/W6 snapshots. External test host only; source-local online-cutover fixture remains held pending exact host construction seam. Local independently selected build evidence is separate. No live provider, public query result, new external dependency, workspace activation, persistence or cutover claim.


## Revision 237 — Owner-approved actual Btree fixture verification

Exact private cfg(test) child tests/fault/online_index_cutover.rs selected only by verify-online-index-fixture-cuts. Actual unchanged public fixture build and seek consume real typed charged values and authorized local bound encoder; no live P071 activation or new owner edge outside explicit verification selector.
