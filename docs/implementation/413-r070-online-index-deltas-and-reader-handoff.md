---
document_id: "SDB-DOC-18296DAFC85A8F10BE92"
title: "Commit-aligned online index catch-up and reader handoff"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 164
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/413-r070-online-index-deltas-and-reader-handoff"
contract_level: 3
design_path: "docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-18296DAFC85A8F10BE92-R164-01"]
test_ids: ["TEST-18296DAFC85A8F10BE92-0C0BA35F92","TEST-18296DAFC85A8F10BE92-R164-01"]
referenced_requirement_ids: ["P071","P080"]
prior_document_sha256: "27c3ba64f78d43414e4c51053a23363ca4b6a40b77f50a407708cf61391b6e10"
source_revision: "Rev145"
coverage_status: "R164 typed reference Query and advisory index design; Q0 scoped gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "81551faaa5d72fc807ff7e0d752c4bfc53b40201f7d657028d2a2c0219af24e1"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-18296DAFC85A8F10BE92-0C0BA35F92"],"dependency":["TEST-18296DAFC85A8F10BE92-0C0BA35F92"],"verification":["TEST-18296DAFC85A8F10BE92-0C0BA35F92"]}}
paired_requirement_tests: [{"requirement":"REQ-18296DAFC85A8F10BE92-R164-01","test":"TEST-18296DAFC85A8F10BE92-R164-01","status":"NotRun"}]
---

# Commit-aligned online index catch-up and reader handoff

**Revision 070 · design-only refinement.** First profile: one local, non-unique secondary read index in one transaction/catalog authority. Refines [P071 online qualification](208-p071-online-index-qualification.md), [key and predicate qualification](322-r048-query-index-contract.md), and [P080 recovery](263-p080-index-rebuild-and-recovery.md). This build never adds, replaces, or weakens a uniqueness/constraint path; a constraint-bearing generation is outside this first profile.

## One retained stream of authoritative state differences

Start at pinned base cut S. Establish the required retention witness **before** backfill: one complete ordered same-authority stream of committed mutations strictly after S, with provable gaps/terminal coverage. The build identity fixes tenant, relation, source ancestry, candidate generation, expected active slot, descriptor/predicate/comparator/codec, schema and applicable policy epochs. Empty commits may advance coverage if verified; an abort contributes no row effects. Do not fill missing before-images from live latest state. Reconstruct the exact before/after committed row versions from qualified pinned views if the stream does not carry complete evidence, otherwise pause or reject the build.

For each commit, coalesce final effects by immutable logical row identity using the commit's before and after states, never per-transaction private intermediates. Evaluate qualified partial predicate separately before/after; only TRUE qualifies. Validate canonical key encoding with stable row identity, exact ordering and explicit NULL eligibility in the descriptor. Match the expected old row version/entry or qualified absence in the candidate. Remove the old qualified posting and install the new qualified posting (including refreshed row-version witness when key/membership stays equal); a nonqualifying-to-nonqualifying update has no postings. If two rows share a key, changing one never deletes the other's posting. Apply all removals/additions and the exact commit progress coordinate atomically to the **private** stage. A replay of the same proven commit/digest is a no-op; a divergent replay at the same identity, or missing expected old posting, fails validation. Resume from verified durable stage generation plus its coupled progress, not a separate offset. Bound staging/work, WAL retention and lag; cancel or defer without weakening the active baseline.

## Fence the exact cutover

After backfill and catch-up, validate full scoped postings against independently projected authoritative row truth at a verified cut. Reacquire the transaction/catalog admission fence: select terminal watermark W, drain exact uncovered commits through W, and prove their coverage while no undecided writer crosses the switch using a stale maintenance obligation. The first candidate may independently compare full ordered truth under the bounded fence or use a separately qualified closed proof combining prior exact truth and all tail deltas; if neither fits the budget, release without activation. Apply storage barriers, then atomically publish the new active generation, root/descriptor, coverage through W and its post-W maintenance obligation. Existing active generation remains authoritative if qualification fails before cutover. If publication is uncertain, resolve the exact attempt while fencing dependent writes/admissions; never permit a gap or independently activate a stage from a readable file.

Every later authoritative commit updates required active index state with its source effects under the same decision boundary. An older in-flight writer must rebind and revalidate maintenance against the current obligation before it can publish, or fail before effects. No caller sees base row committed while the required exact index postings for that cut are only queued. Runtime index failure disables exact index admission; reads use a separately qualified exact baseline or fail. Do not omit required maintenance while retaining a claim that the affected generation is exact.

## Separate cached analysis from live reader pins

A cached plan is a template, not a snapshot pin. On opening the exact index iterator, bind tenant/authority, snapshot cut, exact catalog binding, slot generation and immutable root/version that represents that cut, descriptor fingerprints and applicable current security/residency. Obtain the pin and validate eligibility together against retirement admission. A plan expecting replaced generation may replan to a qualified exact index or authorized scan only before output and at the original read cut. A pre-W snapshot cannot open the replacement from a newer cut; reach qualified retained predecessor or reference scan, otherwise refuse. Never concatenate old and new iterator suffixes.

An elective replacement stops new opens via stale plans but may allow an already pinned predecessor reader to finish under unchanged proof and current policy; retain old storage until pin/backup/recovery dependencies release. An integrity quarantine or revoked privilege is different: reject further pulls/refinement on that generation and veto subsequent output under the release fence even if bytes stay pinned, and fail the current attempt or apply only an independently qualified full retry before release. If the contract permits buffered publication, any separately qualified streaming variant that already emitted rows must terminate explicitly incomplete, never continue from a different root. Pins prove lifetime, not eligibility or secrecy.

## Acceptance and ownership

- S has duplicate key K for A and B. Commit moves A to L, drops B from the partial predicate and updates another row without changing its posting key. Verify exact row identities and refreshed versions. Crash after staging records but before coupled progress is proven; no skip or double-apply on exact retry.
- A writer staged before W but commits afterward: reject stale obligation or include it in new root. A pre-W snapshot never sees post-W values. During elective switch, an old pinned iterator can finish but a cached template cannot open it as new current without qualification. Quarantine the old root mid-read; its pin does not permit later disclosure.
- [Index provider](../../crates/samueldb-index-api/src/index_provider.contract.md), [descriptor](../../crates/samueldb-index-api/src/index_descriptor.contract.md), [catalog transaction](../../crates/samueldb-catalog/src/transaction.contract.md), [commit](../../crates/samueldb-transaction/src/commit.contract.md), [index scan](../../crates/samueldb-index-api/src/index_scan.contract.md), [plan selection](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md) and [cutover faults](../../tests/fault/online_index_cutover.contract.md) specify separate obligations. No runtime test is implied.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L23: Acceptance and ownership | Review section |
| Does not own | L9: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L21: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L1: Commit-aligned online index catch-up and reader handoff | Review section |
| Behaviour | L7: literal candidate | Review context |
| Integration | L1: Commit-aligned online index catch-up and reader handoff | Review section |
| Concurrency | L11: Fence the exact cutover | Review section |
| Scalability | L13: literal candidate | Review context |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L19: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | L9: literal candidate | Review context |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L9: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L23: Acceptance and ownership | Review section |
| Acceptance criteria | L23: Acceptance and ownership | Review section |
| Traceability | L1: Commit-aligned online index catch-up and reader handoff | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-18296DAFC85A8F10BE92-0C0BA35F92 | 23 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L24–30, Acceptance and ownership; L26: - S has duplicate key K for A and B. Commit moves A to L, drops B from the partial predicate and updates another row without changing its posting key. Verify exact row identities and refreshed versions. Crash after staging records but before coupled progress is proven; no skip or double-apply on exact retry.; existing IDs TEST-18296DAFC85A8F10BE92-0C0BA35F92 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L24–30, Acceptance and ownership; L26: - S has duplicate key K for A and B. Commit moves A to L, drops B from the partial predicate and updates another row without changing its posting key. Verify exact row identities and refreshed versions. Crash after staging records but before coupled progress is proven; no skip or double-apply on exact retry.; existing IDs TEST-18296DAFC85A8F10BE92-0C0BA35F92 | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L24–30, Acceptance and ownership; L26: - S has duplicate key K for A and B. Commit moves A to L, drops B from the partial predicate and updates another row without changing its posting key. Verify exact row identities and refreshed versions. Crash after staging records but before coupled progress is proven; no skip or double-apply on exact retry.; existing IDs TEST-18296DAFC85A8F10BE92-0C0BA35F92 | Review applicability and completeness |

Open evidence-location review: requirements, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Design-only first G1-V adjunct. The reference implementation is the only selected query path; no physical provider, online activation, dependency, format, write, runtime claim or D4 promotion is implied.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md) · [index_provider.contract.md](../../crates/samueldb-index-api/src/index_provider.contract.md) · [208-p071-online-index-qualification.md](208-p071-online-index-qualification.md) · [322-r048-query-index-contract.md](322-r048-query-index-contract.md).

**REQ-18296DAFC85A8F10BE92-R164-01.** The R070 online lifecycle MUST remain deferred for first G1-V: preflight grants neither physical reader generation lease, transaction maintenance obligation, cutover authority, nor permission to retire old storage.

**TEST-18296DAFC85A8F10BE92-R164-01 (NotRun; verifies REQ-18296DAFC85A8F10BE92-R164-01).** NotRun: While an optional generation changes, pin the existing first-G1-V reference cut; no lease or current generation selection occurs and the reference cursor remains unchanged.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.
