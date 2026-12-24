---
document_id: "SDB-DOC-2A0333AAE5A573BD3783"
title: "Rust contract: crates/samueldb-index-api/src/index_scan.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-index-api/src/index_scan.rs"
contract_level: 4
design_path: "crates/samueldb-index-api/src/index_scan.contract.md"
implementation_path: "crates/samueldb-index-api/src/index_scan.rs"
parent_contract: "docs/implementation/crates/index-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2A0333AAE5A573BD3783-813FFB0E44","REQ-2A0333AAE5A573BD3783-6D2BA34116","REQ-2A0333AAE5A573BD3783-R152-01","REQ-2A0333AAE5A573BD3783-R152-02","REQ-2A0333AAE5A573BD3783-R164-01","REQ-2A0333AAE5A573BD3783-R193-01","REQ-2A0333AAE5A573BD3783-R196-01","REQ-2A0333AAE5A573BD3783-R197-01","REQ-2A0333AAE5A573BD3783-R234-01"]
test_ids: ["TEST-2A0333AAE5A573BD3783-A2E94225D0","TEST-2A0333AAE5A573BD3783-1865E8E7DD","TEST-2A0333AAE5A573BD3783-7D0995E982","TEST-2A0333AAE5A573BD3783-R152-01","TEST-2A0333AAE5A573BD3783-R152-02","TEST-2A0333AAE5A573BD3783-R164-01","TEST-2A0333AAE5A573BD3783-R193-01","TEST-2A0333AAE5A573BD3783-R196-01","TEST-2A0333AAE5A573BD3783-R197-01","TEST-2A0333AAE5A573BD3783-R234-01"]
referenced_requirement_ids: ["F18","F46","P099"]
prior_document_sha256: "a8ea31b22cb02fc36ab7b131b6db8a04ad402215cda069124183d578dbc366f2"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "652df465823d7acd0762a6666ddf3bfe3c7fd6062eaa1af28f3f6316426e6d82"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-2A0333AAE5A573BD3783-813FFB0E44","REQ-2A0333AAE5A573BD3783-6D2BA34116"],"dependency":["TEST-2A0333AAE5A573BD3783-7D0995E982"],"verification":["TEST-2A0333AAE5A573BD3783-7D0995E982"]}}
paired_requirement_tests: [{"requirement":"REQ-2A0333AAE5A573BD3783-R152-01","test":"TEST-2A0333AAE5A573BD3783-R152-01","status":"NotRun"},{"requirement":"REQ-2A0333AAE5A573BD3783-R152-02","test":"TEST-2A0333AAE5A573BD3783-R152-02","status":"NotRun"},{"requirement":"REQ-2A0333AAE5A573BD3783-R164-01","test":"TEST-2A0333AAE5A573BD3783-R164-01","status":"NotRun"},{"requirement":"REQ-2A0333AAE5A573BD3783-R193-01","test":"TEST-2A0333AAE5A573BD3783-R193-01","status":"NotRun"},{"requirement":"REQ-2A0333AAE5A573BD3783-R196-01","test":"TEST-2A0333AAE5A573BD3783-R196-01","status":"NotRun"},{"requirement":"REQ-2A0333AAE5A573BD3783-R197-01","test":"TEST-2A0333AAE5A573BD3783-R197-01","status":"NotRun"},{"requirement":"REQ-2A0333AAE5A573BD3783-R234-01","test":"TEST-2A0333AAE5A573BD3783-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Provider-specific cursor/extent protocol, continuation semantics and scan proof selected profile required."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["IX-BTREE-F1: D4 scoped; runtime NotRun","IX-HASH-F1: D4 scoped; runtime NotRun","IX-INVERTED-F1: D4 scoped; runtime NotRun","IX-SPATIAL-F1: D4 scoped; runtime NotRun","IX-VECTOR-F1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-index-api/src/index_scan.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-index-api/src/index_scan.rs` · **Owner:** [index-api authority](../../../docs/implementation/crates/index-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F18](../../../docs/implementation/features/F18.md), [F46](../../../docs/implementation/features/F46.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized descriptor, compatible pinned snapshot and typed predicate bounds → scoped index candidates or ineligibility.

This file operates inside the index-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Refuse shadow/stale frontiers, reserve seek resources and require authoritative row refinement before any user-visible result.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Fallback through the planner to a qualified reference scan or typed refusal, without returning partial results as complete.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Seek from a stale comparator generation is rejected and an exact fallback returns the same eligible rows as reference evaluation.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Commit-aligned online index cutover (R070)

Atomically bind and pin the exact generation/root at the original query snapshot, subject to scope and coverage. Voluntary retirement does not revoke an already eligible lease, but corruption/quarantine or revocation vetoes further pulls and release. No cross-generation suffix splice.

## Derived index keys, candidate evidence and provider dispatch (R082)

Use owned logical bounds with explicit inclusivity and match the cursor's admitted snapshot and descriptor generation before reading a page. On expiry release pins exactly once; neither page resume nor a retry may bind to the latest generation implicitly. Explicitly test equal endpoints with mixed inclusivity as empty after authority validation rather than scanning outward.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M16-011](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m16-011), [M16-013](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m16-013), [M16-014](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m16-014), [M16-015](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m16-015).

Specialized candidates bind source family, scope, field/coordinate roles, one cut, comparator and covered extents. Graph hints cannot omit denied endpoint refinement; temporal hints apply [start,end) at recorded cut; column/scientific summaries with a missing or mismatched stripe/axis are not exclusion proofs. This optional G6 rule does not qualify a particular on-disk structure.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ArmedReadPin, KeyBounds and QualifiedDerivedCursor; output typed complete bounded page only after matching object, cut, comparator and cover. If an optional index is ineligible, use a separately qualified same-cut reference or refuse; no mandatory secondary index in G1-V/D1C. Close owned derived/replacement cursors on failure. Fixture: lower=upper returns empty; reversed range rejects without walking a candidate page.

## Paired interface R089 · Q06

[Integration rule Q06](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q06) · [Counterpart](../../../crates/samueldb-index-api/src/index_provider.contract.md).

Q06 · Consumer of index_provider. Verify leased evidence matches descriptor, comparator, bounds and pinned cut up front and on terminal; apply authoritative refinement and keep result private until eligible. Retire cursor on mismatch before selecting any separately qualified same-cut fallback. Fixture: verified empty complete span can close; candidate exhaustion without proof cannot suppress authoritative rows.

## Implementation acceptance R095-QUERY-09

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B09 old range lease. Admit a complete candidate span under pinned generation g1 and cut 10, with verified empty range [a,a), then retire g1 from new admissions. Existing allowed exact-cut reads can finish only under their retained lease; request the same range with newly acquired g2 unable to cover cut 10 and refuse or choose independently qualified reference. Record cover witness and verify old resources persist until exact owner release.

## End-to-end schedule R098-Q08-2

[Implementation schedule Q08](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q08) · [Step 1](../../../crates/samueldb-index-api/src/index_descriptor.contract.md#end-to-end-schedule-r098-q08-1) · [Step 3](../../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#end-to-end-schedule-r098-q08-3). Documentary acceptance only; not executed.

Q08/2 retained old cut. Existing authorized g1 reader at W−1 retains pinned lease if version remains qualified while g2 has activation at W. Record successful g2 eligible seek at W only under verified evidence and keep g1 pin separate. Control attempt to transfer g1 read to g2 without same-cut coverage: refuse before row publication, close tentative g2 cursor, don't steal g1 pin.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Record retained reader lease identity, g1/g2 owner generations, exact original-cut proof, matched bounds and charge release. Independent reference scans at W−1 and W determine expected difference through activation. Correct bytes from g2 without W−1 cover cannot certify that old read, and closing a tentative g2 cursor may not release pinned g1; either error blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Take qualified descriptor, exact typed bounds and already-authorized original read pin, then reserve only provider-side cursor/work budget. Return candidate extent plus independent coverage evidence for same cut to query's refinement boundary. Stale descriptor, unsupported comparator or missing terminal closes scan and yields typed ineligibility. Same-cut reference selection remains with query and cannot use this refusal to broaden access or choose latest cut.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

A verified same-cut extent with zero eligible occurrences can return certified empty candidate cover to query's refinement owner. An expired descriptor lease or incomplete mandatory page returns ineligible/incomplete, not ordinary empty even when candidate list is empty. Close exact tentative lease; query may choose only separately qualified reference at original cut or refusal, never reuse stale scope or clear another reader's retained resources.

## Master clause reconciliation R120 M16-012

[Pinned master clause M16-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L888-L888) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m16-012). Reviewed-partial; design only, runtime NotRun.

An optional composite access descriptor binds ordered typed component roles, comparator versions, prefix/range rules and exact snapshot. A request restricting a later component alone does not automatically constrain the earlier composite prefix or establish full cover. Seek must emit proof matching the qualified prefix and scanned extent; missing or ambiguous component semantics uses qualified authoritative refinement or refusal rather than inventing prefix keys.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified derived exact index seek, no first G1-V requirement for candidate/secondary index. Require original exact cut and authorized family, verified complete range evidence with correct bound/comparator, refinement parity and retained-reader lease behavior at cutover. If absent, baseline typed reference scans only under approved budget or refusal; index cursor exhaustion is not proof nor does current index qualify older pin.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Receive exact scoped cut and qualified descriptor/bounds from query owner via typed ports; provider implementation supplies private cursor and completion proof, not arbitrary read authority. Do not link concrete storage, replication or planner within API to fill uncovered spans. Ineligible/proof-missing cursor retires by actual writer/lease owner and returns refusal to independently authorized reference path.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

In later independently admitted optional derived-index slice, hold a g1 reader through g2 activation and compare its result to same-cut typed reference, including a half-open empty range. Same result from g2 without verified g1 cut coverage is not equivalent leased proof. Capture both generation leases, source-role completion and actual owned cleanup, while attesting that G1-V reference typed Scan never needed this optional path.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-008

**Typed text order not integer conversion.**

- **Input and exact expected result:** Separately qualified ordered Text candidate index uses UTF-8 payload order: keys "100000000000000000000", "2", "20" occur in that order; [ "2", "20" ) includes exactly "2". Numeric magnitude order is deliberately different. First G1-V reference scan follows same typed comparator without requiring this provider
- **Scope, failure and reviewer evidence:** Changed comparator or incomplete candidate cover cannot suppress rows or mark exact empty. Auditor compares against independently sorted authoritative Text payloads at same cut and actual lease disposal on refusal.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-index-api/src/index_scan.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R085 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L45: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R123 | Review section |
| Observability | L31: Derived index keys, candidate evidence and provider dispatch (R082) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-index-api/src/index_scan.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2A0333AAE5A573BD3783-813FFB0E44 | 12 | requirement_group |
| REQ-2A0333AAE5A573BD3783-6D2BA34116 | 17 | requirement_group |
| TEST-2A0333AAE5A573BD3783-A2E94225D0 | 22 | evidence_group |
| TEST-2A0333AAE5A573BD3783-1865E8E7DD | 65 | evidence_group |
| TEST-2A0333AAE5A573BD3783-7D0995E982 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/index-api.md](../../../docs/implementation/crates/index-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R085; L46: Input ArmedReadPin, KeyBounds and QualifiedDerivedCursor; output typed complete bounded page only after matching object, cut, comparator and cover. If an optional index is ineligible, use a separately qualified same-cut reference or refuse; no mandatory secondary index in G1-V/D1C. Close owned derived/replacement cursors on failure. Fixture: lower=upper returns empty; reversed range rejects without walking a candidate page. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Refuse shadow/stale frontiers, reserve seek resources and require authoritative row refinement before any user-visible result.; existing IDs REQ-2A0333AAE5A573BD3783-813FFB0E44, REQ-2A0333AAE5A573BD3783-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R127; L100: Receive exact scoped cut and qualified descriptor/bounds from query owner via typed ports; provider implementation supplies private cursor and completion proof, not arbitrary read authority. Do not link concrete storage, replication or planner within API to fill uncovered spans. Ineligible/proof-missing cursor retires by actual writer/lease owner and returns refusal to independently authorized reference path.; existing IDs TEST-2A0333AAE5A573BD3783-7D0995E982 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R112; L82: A verified same-cut extent with zero eligible occurrences can return certified empty candidate cover to query's refinement owner. An expired descriptor lease or incomplete mandatory page returns ineligible/incomplete, not ordinary empty even when candidate list is empty. Close exact tentative lease; query may choose only separately qualified reference at original cut or refusal, never reuse stale scope or clear another reader's retained resources. | Review applicability and completeness |
| Acceptance evidence | L102–107, Implementation evidence packet R131; L106: In later independently admitted optional derived-index slice, hold a g1 reader through g2 activation and compare its result to same-cut typed reference, including a half-open empty range. Same result from g2 without verified g1 cut coverage is not equivalent leased proof. Capture both generation leases, source-role completion and actual owned cleanup, while attesting that G1-V reference typed Scan never needed this optional path.; existing IDs TEST-2A0333AAE5A573BD3783-7D0995E982 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-2A0333AAE5A573BD3783-813FFB0E44, REQ-2A0333AAE5A573BD3783-6D2BA34116 and existing verification identifiers TEST-2A0333AAE5A573BD3783-7D0995E982 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Index scan admits descriptor, comparator, bounds and the original authorized snapshot with qualified generation/root; a page exposes scoped candidates and verification/continuation evidence, not the final row set. Planner owns fallback qualification and authoritative row refinement owns acceptance.

Related controlling paths: [index_provider.contract.md](index_provider.contract.md) · [index_descriptor.contract.md](index_descriptor.contract.md) · [index-api.md](../../../docs/implementation/crates/index-api.md).


**REQ-2A0333AAE5A573BD3783-R152-01.** MUST distinguish withdrawal of eligibility after a delivered page from an initial scan refusal; no implicit switch to a newer generation or replacement suffix, even when that generation covers the same typed bounds. A reference fallback may only be independently qualified by the planner under the exact requested cut and continuation guarantees; otherwise refuse.

**TEST-2A0333AAE5A573BD3783-R152-01 (NotRun; verifies REQ-2A0333AAE5A573BD3783-R152-01).** At cut c20 generation g4 returns key 10 from eligible keys [10,20,30]; quarantine g4, publish g5 at c21 with [10,25,30]. Refuse further g4 pulls and never return 25 as a g4 continuation. An independently admitted c20 reference execution must not splice unverified suffixes; compare whole-result evidence to [10,20,30] and confirm release of the g4 borrower exactly once (NotRun).

**REQ-2A0333AAE5A573BD3783-R152-02.** MUST treat candidate-key bounds and row qualification as separate checks; an index candidate that passes its key comparison does not establish authoritative eligibility if the pinned row fails the full predicate or cannot be verified.

**TEST-2A0333AAE5A573BD3783-R152-02 (NotRun; verifies REQ-2A0333AAE5A573BD3783-R152-02).** Within typed bounds [1,5], let an admitted index return keys 2,3,4 and require an authoritative Boolean filter whose c20 values are TRUE,FALSE,TRUE. Refined rows are 2 and 4 only; replace the row evidence for key 4 with c21 evidence and ensure the operator cannot submit a complete result from that mixed cut (NotRun).

**Applicability:** Optional qualified secondary index execution only; no index requirement for G1-V/D1C reference scan. This contract adds no cursor ABI or mandatory resumable fallback capability.

**Open before D4:** Exact provider capability, planner fallback evidence, candidate/refinement error mapping and resource-drain tests remain unexecuted. D4 not granted.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Design-only first G1-V adjunct. The reference implementation is the only selected query path; no physical provider, online activation, dependency, format, write, runtime claim or D4 promotion is implied.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [index_error.contract.md](index_error.contract.md) · [index_provider.contract.md](index_provider.contract.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md).

**REQ-2A0333AAE5A573BD3783-R164-01.** First G1-V MUST always retain reference scan output. For later separately qualified candidate execution, planner may authorize a wholly fresh reference attempt only before any public row/page/continuation and after private staged candidate state is dropped and leases closed, at the same authorized snapshot, schema, predicate, overlay and original cursor/page contract with an independently available grant. Once output is visible, close/refuse on interruption, never stitch or silently restart.

**TEST-2A0333AAE5A573BD3783-R164-01 (NotRun; verifies REQ-2A0333AAE5A573BD3783-R164-01).** NotRun: Candidate yields private rows then blocks: discard them and compare exact original reference pages; repeat after page one was returned and verify typed interruption, no replayed prefix, no mixed continuation.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 193 — Remaining source-companion contract reconciliation

Consume bounded ordered fragments from one original pinned descriptor. Track expected extent and continuation as private cursor state; require no skipped/overlapping fragment within declared traversal, preserving row multiplicity according to provider contract. On budget exhaustion or cancellation dispose cursor or retain unresolved cleanup state; never expose a prefix as a closed exact predicate result.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md).

**REQ-2A0333AAE5A573BD3783-R193-01.** A scan MUST bind continuation and terminal completeness to the same descriptor, range and read cut.

**TEST-2A0333AAE5A573BD3783-R193-01 (NotRun; verifies REQ-2A0333AAE5A573BD3783-R193-01).** Fragments represent [10,20) then [21,30), leaving key 20 uncovered; terminal marker claims complete. Reject proof even if seen candidates match a reference prefix. A continuation from another cut similarly cannot close.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Provider-specific cursor/extent protocol, continuation semantics and scan proof selected profile required..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Consume exact family query against immutable fixture stage. Validate query binding/cut and charged work; family emits private buffered list in exact deterministic order (Btree key then row, Hash row, Inverted row then position, Spatial row, Vector distance then row). No public continuation. Validate complete enumeration witness and candidate identity in origin, uniqueness per displayed candidate (Inverted occurrence row+position), matching predicate/cut. No cross-generation suffix or public prefix.

IX-*-F1 synthetic immutable candidate profiles: actual typed candidate index construction/retrieval on complete admitted in-memory original fixture source; no live provider, persistence, transaction maintenance, catalog activation, public query release or policy implementation. Each family independently selected. Scope=(source identity,tenant,relation,catalog/descriptor epoch,policy scope,original cut,generation), each identity exact owner-supplied fixture witness. Row identity nonzero private 16-byte identity separate from logical key. Expected complete row ID inventory separately supplied before family stage, exact comparison of independently supplied identities against complete observed records; reject duplicates/missing/additions after charged original enumeration, never infer empty from incomplete. Private IndexStage retains exact descriptor/generation and origin source borrow tied to lifetime; no new live lease. Current fixture policy/scope checked at admission and final candidate transfer; no live authority claim. Candidate result = complete private ordered list of row IDs, optionally positions/scores as named family plus exact origin/descriptor/cut witness. Candidate completeness only relative to declared fixture predicate; not public result, public row truth or actual database coverage. No fallback, automatic provider installation or cursor migration.

Use existing RequestGrant, immutable borrowed inputs and measured retained tickets/charged backing. Exact same-domain Types comparators when admitted; Rational math only through a selected permitted Numeric edge. Checked extent/work, fallible measured capacity, no unchecked code or infallible allocating Clone. Validate scope/selector/cut/generation/descriptor and current stop before payload. Invalid semantic evidence only after charged complete observation; unsupported operation distinct from incomplete/corrupt proof; uninspected data gives only actual scoped refusal. Stage all private row IDs/keys/scores/positions separately charged; final whole result after origin proof and current grant; no partial prefix. Dispose each backing before refund, retain unresolved custody on uncertain cleanup. Stable exact comparisons, no fixed logical limit or host float. No live provider/cutover qualification.

Graph: existing x86_64-unknown-linux-gnu edition2021 lib targets, default-off independent family selector ix-btree-f1/ix-hash-f1/ix-inverted-f1/ix-spatial-f1/ix-vector-f1 selects index-api local-fixture selector and existing g1-v default-off dependencies. Index API exact seven roles index,index_descriptor,index_error,index_key,index_provider,index_scan,lib; API→Types,Core,Resource,Error. Family one existing lib.rs; family→API,Types,Resource,Error; additional Encoding for B-tree/Hash and Numeric for Spatial/Vector only. Inherited closure Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. If Encoding selected Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource. Existing G1-V roles Types9, Numeric13, Core11, Registry7, Resource8, Error7; B-tree/Hash add Encoding10,Platform6. API+family+55 dependencies=63, B-tree/Hash add16=79. No other role, source, dependency, proc-macro/dev/build/external edge or target. Private fixtures inside existing lib; no actual manifest or source, no build or runtime evidence.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md) · [type_descriptor.contract.md](../../samueldb-types/src/type_descriptor.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-2A0333AAE5A573BD3783-R196-01.** Scan completion MUST bind full original fixture and query predicate; no prefix presented as complete.

**TEST-2A0333AAE5A573BD3783-R196-01 (NotRun; verifies REQ-2A0333AAE5A573BD3783-R196-01).** IXS01 two matching rows A/B, stopped after A gives no result; complete A/B returns both; other-cut end witness refuses. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-index-api/src/index_scan.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): IX-BTREE-F1; IX-HASH-F1; IX-INVERTED-F1; IX-SPATIAL-F1; IX-VECTOR-F1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-2A0333AAE5A573BD3783-R197-01.** Preserve exact approved role crates/samueldb-index-api/src/index_scan.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-2A0333AAE5A573BD3783-R197-01 (NotRun; verifies REQ-2A0333AAE5A573BD3783-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-index-api/src/index_scan.contract.md membership and scope IX-BTREE-F1; IX-HASH-F1; IX-INVERTED-F1; IX-SPATIAL-F1; IX-VECTOR-F1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 selected immutable fixture source candidate

REQ-2A0333AAE5A573BD3783-R234-01: Check same original descriptor, charged candidate membership and duplicate row/occurrence absence before private whole candidate returns; concrete family independently proves complete predicate traversal.

TEST-2A0333AAE5A573BD3783-R234-01: Actual whole family results, stale scope/stop refusal, duplicate occurrence distinction and checked cleanup. Local independently selected build evidence is separate. No live provider, public query result, new external dependency, workspace activation, persistence or cutover claim.
