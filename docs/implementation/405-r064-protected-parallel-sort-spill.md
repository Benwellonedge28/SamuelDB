---
document_id: "SDB-DOC-37F51DA64B0931BFBA4A"
title: "Protected scratch runs for exact native parallel sorting"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/405-r064-protected-parallel-sort-spill"
contract_level: 3
design_path: "docs/implementation/405-r064-protected-parallel-sort-spill.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-37F51DA64B0931BFBA4A-F6645F04B2"]
referenced_requirement_ids: []
prior_document_sha256: "5b349cd4d38f8f7ffc954a64c40f459556d11e73b1bfd35f238c8a3bf5b9debf"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4516be7e96125ce3378c1fbd00a8bc7e2c1cc8530104b4eeaef2f877651876bb"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-37F51DA64B0931BFBA4A-F6645F04B2"]}}
---

# Protected scratch runs for exact native parallel sorting

**Revision 064 · design-only candidate.** Refines [native workers](404-r063-native-worker-lifecycle-and-reduction.md), [deterministic concurrent query merge](403-r062-native-concurrent-writer-profile.md), [comparator parity](347-r051-query-engine-contract.md) and [scoped physical providers](330-r049-platform-qualification-contract.md). The first named SPILL-SORT1 admits one read-only query, one exact authorized input cut and a complete bounded sorted output or bounded LIMIT. This is transient scratch, not a new authoritative data store, persistence guarantee or P1R1 format.

## Plan and admit before placing any bytes

Pin query/attempt and engine incarnations, snapshot and descriptor, authorization/residency generations, comparator bundle including NULL treatment and directions, and a canonical run/part inventory. First profile reads one qualified relation with stable eligible ordered row identities, no independently fallible expressions unless exact reference failure order is separately proven. Freeze nonoverlapping input ranges and one authoritative witness of all eligible input occurrences scoped to that cut. Validate staging, each merge pass, required temporary storage and separate coordinator/control capacity under one tenant grant. Account for old runs until their actual deletion proof; no assuming file close reclaims capacity. Maintain producer/consumer coordination in native Safe Rust. Prohibit waiting for unreserved output or merge capacity while retaining the leases required to complete.

Qualified protected scratch is optional and requested independently. Before transmitting protected spill bytes, verify exact ephemeral provider binding, namespace artifact permissions, custody and key/handle evidence under current policy. If unavailable, refuse spill; use bounded memory-only sort only if explicitly eligible, before any result publication. Never fall back to plaintext, an alternate region or a general native database file. This profile assigns no new encryption format or key authority.

## Seal and verify immutable order evidence

Each run binds logical part and run ordinal, scope, exact expected row interval/occurrence coverage, canonical comparator identity, typed row representation and immutable physical member identity/digest. Chunking preserves whole canonical frames and cannot become a user-visible cursor. One candidate seal may freeze private complete and verified runs; selecting a valid suffix by skipping failed rows is prohibited. Check that input occurrences are represented once in the admitted run set, even where order keys compare equal. Require the exact authorized unique tie key for deterministic order, not disk position or completion order. Old valid run, same bytes at wrong object identity, missing run or unrelated matching byte count cannot prove scope or completeness.

Only merge runs with verified same context and complete expected coverage. Bounded fan-in plans use a frozen order of input ordinals through explicit merge passes; each replacement run must verify before old members retire. An ordinary exact LIMIT result requires proof that a missing or unread tail cannot contain lower-ranked authorized rows or a required failure. Simplest first profile completes full required run verification before any public success. Revocation or interruption before publication leaves no ordinary result; late stale output is discarded, with charged ownership until cleanup. First profile has no resume across restart and no adoption of orphaned scratch as durable data.

## Acceptance

- Force two workers to deliver runs in reverse order with equal score keys and authorized ID ties; output exactly matches reference order. Remove a valid late run and check no apparently successful top-k can pass.
- Same authorized input and predeclared finite budget, compare two spill partitionings and in-memory reference: same canonical result or explicitly scoped resource failure. Never replace a user-visible primary error with whichever worker failed first; narrow admission or use qualified serial reference.
- Revoke the required key/provider/placement evidence between stages. No new affected spill bytes or partial query output. Preserve restricted evidence and charges until qualified reclamation; record unresolved cleanup separately.
- Cancel or interrupt after a run seals and before public release. Source data and committed roots remain unchanged. After restart reconcile only trusted scoped scratch inventory; don't open plaintext or infer deletion from missing directory names. Test runs are fixture design obligations, not runtime certification.

## File-level handoff

- [Spill owner](../../crates/samueldb-query/src/execution/spill.contract.md), [sort](../../crates/samueldb-query/src/execution/sort.contract.md) and [executor](../../crates/samueldb-query/src/execution/executor.contract.md) share run lineage, total-order rules, complete publication and sealed-result paging boundaries.
- [Key custody](../../crates/samueldb-security/src/key_management.contract.md), [filesystem](../../crates/samueldb-platform/src/filesystem.contract.md), and [reservation](../../crates/samueldb-resource/src/reservation.contract.md) own separate admitted protection, exact scratch ownership and cleanup accounting. Neither G1-V nor synthetic D1C gains protected spill. An independently qualified scratch purpose may use existing custody with fresh ephemeral per-object keys and no recoverable wrapper in this first profile.
- [Protected storage faults](../../tests/fault/protected_storage.contract.md) and [resource isolation](../../tests/integration/resource_isolation.contract.md) supply concrete failure cases. Nothing reuses scratch as a committed store or portable backup.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L24: File-level handoff | Review section |
| Behaviour | L7: literal candidate | Review context |
| Integration | L24: File-level handoff | Review section |
| Concurrency | L1: Protected scratch runs for exact native parallel sorting | Review section |
| Scalability | L9: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | L15: literal candidate | Review context |
| Serialization | L9: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L11: Seal and verify immutable order evidence | Review section |
| Testing | L11: Seal and verify immutable order evidence | Review section |
| Acceptance criteria | L11: Seal and verify immutable order evidence | Review section |
| Traceability | L9: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-37F51DA64B0931BFBA4A-F6645F04B2 | 17 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L18–24, Acceptance; L20: - Force two workers to deliver runs in reverse order with equal score keys and authorized ID ties; output exactly matches reference order. Remove a valid late run and check no apparently successful top-k can pass.; existing IDs TEST-37F51DA64B0931BFBA4A-F6645F04B2 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
