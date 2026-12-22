---
document_id: "SDB-DOC-D03F68B632F36A3FDD55"
title: "Contract: tests/integration/kv_cas_and_pinned_range.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 159
status: "draft"
implementation_status: "not-started"
component: "tests/integration/kv_cas_and_pinned_range.rs"
contract_level: 5
design_path: "tests/integration/kv_cas_and_pinned_range.contract.md"
implementation_path: "tests/integration/kv_cas_and_pinned_range.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D03F68B632F36A3FDD55-R154-01","REQ-D03F68B632F36A3FDD55-R154-02","REQ-D03F68B632F36A3FDD55-R159-01"]
test_ids: ["TEST-D03F68B632F36A3FDD55-C0E03918EF","TEST-D03F68B632F36A3FDD55-C0A1699B44","TEST-D03F68B632F36A3FDD55-88B49A6CAB","TEST-D03F68B632F36A3FDD55-R154-01","TEST-D03F68B632F36A3FDD55-R154-02","TEST-D03F68B632F36A3FDD55-R159-01"]
referenced_requirement_ids: []
prior_document_sha256: "d704551758c9662cb8164d9d017fccf571df38c809d1831cf365961e1d422d68"
source_revision: "Rev145"
coverage_status: "R159 G2-D1/D1C scoped durable reconciliation; D4 remains held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "24666071d68c0438b69a2019546821b280d3221939a0140217cafa5aa0c4359d"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-D03F68B632F36A3FDD55-88B49A6CAB"],"verification":["TEST-D03F68B632F36A3FDD55-88B49A6CAB"]}}
paired_requirement_tests: [{"requirement":"REQ-D03F68B632F36A3FDD55-R154-01","test":"TEST-D03F68B632F36A3FDD55-R154-01","status":"NotRun"},{"requirement":"REQ-D03F68B632F36A3FDD55-R154-02","test":"TEST-D03F68B632F36A3FDD55-R154-02","status":"NotRun"},{"requirement":"REQ-D03F68B632F36A3FDD55-R159-01","test":"TEST-D03F68B632F36A3FDD55-R159-01","status":"NotRun"}]
---

# Contract: tests/integration/kv_cas_and_pinned_range.rs

**Proposed Safe Rust test source; not implemented.** Owner: testkit. [Design one](../../docs/implementation/194-typed-kv-compare-and-swap.md) · [Design two](../../docs/implementation/195-kv-exact-snapshot-iteration.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required independent fixtures
Verify Missing versus Null, compare-and-swap ABA handling, exact cutoff, scoped continuation and revocation. Preserve explicit differences between modeled golden outcomes, fault evidence and provider qualification. No production traffic, credentials or implementation assumed.

## Independent boundary fixtures (R080)

At cut C read one row of [b,d) from b=NULL, c=1. Replace c and insert bb later; the old continuation returns only c=1. Delete/reinsert b=NULL defeats its old revision-conditioned CAS even though the visible payload is equal.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Before optional KV-CAS/KV-RANGE1 enablement verify G1-V request explicitly refuses instead of substituting a clear/remove or raw core cursor. Under separately qualified scope, [b,d) over b=Null,c=1 at cut C returns b then c; change c after first page and insert bb. Original authorized continuation returns c=1 and no bb. Log profile outcomes and cut/cursor binding, without exposing raw cursor material.

## Paired interface R091 · L04

[Integration rule L04](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l04) · [Counterpart](../../tests/integration/isolation.contract.md).

L04 continuation half: [b,d) page 1 at C returns b=1. After replacement/deletion outside C, exact continuation returns c=2. Swap request direction separately and expire pin separately, both refuse without live fallback. Emit stable cut, scope-bound token outcome and authorized whole-page payload.

## Implementation acceptance R094-TESTS-18

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A18 condition: qualified KV-RANGE1 [b,d) at C yields b=Null,c=7. Interrupt after first page internal staging but before authorized whole-page+token release and revoke scope. No page/token or next-key progression may escape; drain stage and pin according to cancellation fence. Stable authorized control resumes from b and yields c=7 despite changes outside C. Emit page/cursor and pin evidence separately.

## End-to-end schedule R099-V03-1

[Implementation schedule V03](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v03) · [Step 2](../../tests/fault/online_index_cutover.contract.md#end-to-end-schedule-r099-v03-2) · [Step 3](../../tests/integration/storage_reorganization_and_repair.contract.md#end-to-end-schedule-r099-v03-3). Documentary acceptance only; not executed.

V03 setup: qualified source range [b,d) at C1 contains b=1,c=2, named exact comparator and old reader pin. Independent C2 replacement changes c→3 at same typed key, preserving range membership. Prepare expected visible versions and cursor continuation; no use of index as authoritative fixture generator.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R099-V03-1 record exact comparator, namespace and C1 pin for b=1,c=2; independent C2 changes c to 3. Compare continuation's qualified C1 value with fresh C2 read and incomplete/stale route controls, never treat index inventory as source oracle. Missing token/cut attribution or already-released pin observer makes Incomplete rather than reopening at latest.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require named CAS and KV-RANGE1 capability separate from G1-V; use owner samueldb-core/src/database.rs only via qualified model/provider operation, and samueldb-mvcc/src/snapshot.rs for exact cut/retention. Bind CAS expected revision and opaque continuation fixtures independently before adoption/paging. Model qualification consumes exact old/new state and scoped cursor verdict; absent route/pin/receipt evidence blocks the relevant claim, no key-label fallback.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R099-V03-1: exact C1 continuation returns c=2 while C2 fresh read returns c=3; if C1 proof/pin unavailable refusal is expected instead of resuming latest. Reached changed-cut result or narrowed typed key is Fail. Missing cursor cutoff/pin observer is Incomplete. Retain opaque fixture reference only, close invalid cursors via owning scope, then rerun same admitted range and typed comparator from fresh pinned cuts.

## Master clause reconciliation R120 M41-003

[Pinned master clause M41-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2825-L2825) · [Reconciliation register](../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m41-003). Reviewed-partial; design only, runtime NotRun.

Qualified KV profile concurrent access fixture holds a reader cut over b,c while a separately authorized writer deletes c and inserts bb. A live original continuation still returns c at its old revision when retained, while fresh reader at new cut may see bb and not c. Capture typed comparator, scope, exact continuation/pin ownership and verified named interleaving; absent proof refuses rather than transitioning the cursor to latest.

## Release qualification relevance R123

[Named release boundaries](../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later explicit typed KV-CAS and KV-RANGE1 claims are separate from G1-V exact point writes and its local scoped scan. Optional claims need authoritative compare/version outcome and precise range/cut/authorization continuation proof; absent either, refuse that capability rather than emulate CAS client-side or resume from latest. Maintain clean separation between core scan evidence and this optional matrix.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Observe typed namespace via samueldb-model/src/key_value/namespace.rs, exact CAS publication from samueldb-transaction/src/commit.rs and counted pin from samueldb-mvcc/src/snapshot.rs. No synthetic CAS by reading then writing directly; no converting old token to new scope while comparing payload equality. Missing exact version/authority stops effect or page and leaves affected fixture unqualified.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP23 reverse continuation worksheet: b=Null, c=1 at C; [b,d) reverse first page c then b. Insert bb and replace b after first page; remaining at pinned C is exactly b=Null, no bb. Reuse with changed direction or expired pin refuses without new-cut substitution. Retain comparator/continuation profile, typed value/absence distinctions and pin release observations. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L16: literal candidate | Review context |
| Ownership | L66: Dependency and authority boundary R129 | Review section |
| Does not own | L8: Independent boundary fixtures (R080) | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L40: literal candidate | Review context |
| Dependencies | L42: Build prerequisites and handoff R111 | Review section |
| Data model | L3: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R085 | Review section |
| Behaviour | L22: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/kv_cas_and_pinned_range.rs | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L22: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R115 | Review section |
| Recovery | L48: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L60: Release qualification relevance R123 | Review section |
| Observability | L36: Implementation sign-off evidence R106 | Review section |
| Testing | L1: Contract: tests/integration/kv_cas_and_pinned_range.rs | Review section |
| Acceptance criteria | L24: Implementation acceptance R094-TESTS-18 | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-D03F68B632F36A3FDD55-C0E03918EF | 5 | evidence_group |
| TEST-D03F68B632F36A3FDD55-C0A1699B44 | 36 | evidence_group |
| TEST-D03F68B632F36A3FDD55-88B49A6CAB | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–18, Implementation handoff R085; L17: Before optional KV-CAS/KV-RANGE1 enablement verify G1-V request explicitly refuses instead of substituting a clear/remove or raw core cursor. Under separately qualified scope, [b,d) over b=Null,c=1 at cut C returns b then c; change c after first page and insert bb. Original authorized continuation returns c=1 and no bb. Log profile outcomes and cut/cursor binding, without exposing raw cursor material. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L67–72, Dependency and authority boundary R129; L71: Observe typed namespace via samueldb-model/src/key_value/namespace.rs, exact CAS publication from samueldb-transaction/src/commit.rs and counted pin from samueldb-mvcc/src/snapshot.rs. No synthetic CAS by reading then writing directly; no converting old token to new scope while comparing payload equality. Missing exact version/authority stops effect or page and leaves affected fixture unqualified.; existing IDs TEST-D03F68B632F36A3FDD55-88B49A6CAB | Review applicability and completeness |
| Failure/recovery | L49–54, Failure decisions R115; L53: R099-V03-1: exact C1 continuation returns c=2 while C2 fresh read returns c=3; if C1 proof/pin unavailable refusal is expected instead of resuming latest. Reached changed-cut result or narrowed typed key is Fail. Missing cursor cutoff/pin observer is Incomplete. Retain opaque fixture reference only, close invalid cursors via owning scope, then rerun same admitted range and typed comparator from fresh pinned cuts. | Review applicability and completeness |
| Acceptance evidence | L73–79, Implementation evidence packet R133; L77: VP23 reverse continuation worksheet: b=Null, c=1 at C; [b,d) reverse first page c then b. Insert bb and replace b after first page; remaining at pinned C is exactly b=Null, no bb. Reuse with changed direction or expired pin refuses without new-cut substitution. Retain comparator/continuation profile, typed value/absence distinctions and pin release observations. NotRun.; existing IDs TEST-D03F68B632F36A3FDD55-88B49A6CAB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed KV CAS/range harness receives synthetic exact revision and snapshot cut, executes owner contracts and checks Missing/Null and retained cursor semantics.

Controlling and related design paths: [194-typed-kv-compare-and-swap.md](../../docs/implementation/194-typed-kv-compare-and-swap.md) · [195-kv-exact-snapshot-iteration.md](../../docs/implementation/195-kv-exact-snapshot-iteration.md).

### Normative behaviour and paired acceptance

**REQ-D03F68B632F36A3FDD55-R154-01.** Pinned range continuation MUST retain original cut, excluding later insert and replacement.

**TEST-D03F68B632F36A3FDD55-R154-01 (NotRun; verifies REQ-D03F68B632F36A3FDD55-R154-01).** NotRun: At cut C range [b,d) with b=NULL,c=1 consume first entry, later replace c=2 and add bb; resume old cursor and assert only c=1.

**REQ-D03F68B632F36A3FDD55-R154-02.** Revision-conditioned CAS MUST reject ABA even when typed value returns to original Null.

**TEST-D03F68B632F36A3FDD55-R154-02 (NotRun; verifies REQ-D03F68B632F36A3FDD55-R154-02).** NotRun: Observe b=NULL at revision R, delete then recreate b=NULL at newer revision. Attempt original CAS; assert conflict and no new value or revision.

### Applicability and remaining decisions

Original snapshot authorization and explicit continuation remain mandatory.

**Open before D4:** Actual storage CAS, snapshot retention and revocation execution remain unverified.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Scope: synthetic G2-D1C mode 2 only. Preserve all G1-V semantics and the assigned on-disk encoding. This design adds no authority, source dependency, format ID or runtime evidence.

Controlling design references: [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [72-d1c-transaction-execution.md](../../docs/implementation/72-d1c-transaction-execution.md) · [73-d1c-rows-keys-and-reads.md](../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-D03F68B632F36A3FDD55-R159-01.** MUST qualify CAS/ABA tests under the explicitly admitted fixture branch and leave the original generic tests intact. Do not treat an inherited CAS fixture with standalone Null or continuation history after restart as mode 2 qualified; any existing prior-version precondition uses the profile owner’s supported path without widening the public API.

**TEST-D03F68B632F36A3FDD55-R159-01 (NotRun; verifies REQ-D03F68B632F36A3FDD55-R159-01).** NotRun: try legacy standalone Null fixture under D1C and record Unsupported/validation refusal as applicable, not successful CAS. In the separately admitted pinned read case, insert a later value while a page is pinned; page retains the old cut, but restart does not confer that pin.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.
