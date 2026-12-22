---
document_id: "SDB-DOC-B33E4D151AF1F90F5AF9"
title: "Exact native parallel INNER and LEFT equijoins"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/406-r065-native-parallel-equijoin"
contract_level: 3
design_path: "docs/implementation/406-r065-native-parallel-equijoin.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "ef57e31377ebc49eba538e9076cb99eb7ed6008a08c35e1d46f3caad3f02d0d4"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "186c2203e20ad5769424ad464ddff16324aa9b2809db0b3ebf1eb357b448bae4"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Exact native parallel INNER and LEFT equijoins

**Revision 065 · design-only candidate.** JPAR1 is an explicitly negotiated finite read-only SQL-J1 physical profile. It neither replaces the [nested-loop reference](102-sqlj1-join-execution-and-order.md) nor enables SQL-J1, scratch, streaming, distributed joins or new privileges. It uses [equality projection](322-r048-query-index-contract.md), [native TaskScope](404-r063-native-worker-lifecycle-and-reduction.md), and, only when independently eligible, [protected scratch](405-r064-protected-parallel-sort-spill.md).

## Admit, validate and partition

Pin both role handles and authorized, distinct occurrence identities to the **same** cut, comparator, catalog and policy; two roles of a self-join still have distinct namespaces. Ranges cover each role exactly once. Bind and authorize every referenced column, including ON and WHERE. Reference LIMIT 0 skips scans after full binding and authorization. If the left source reaches verified EOF without rows, do not open right data. Otherwise the first profile requires complete verified EOF for both inputs. Explicitly negotiate that validation envelope: an unread-tail fault may fail JPAR1 where an early-stopping nested loop would not see it. Never auto-substitute JPAR1 for a query whose reference error reachability or typed-error precedence differs. Required source validation follows an admitted serial role order (LEFT then RIGHT, primary-key order) before dispatch; first-profile operators, residual, WHERE and projection must be pure, deterministic and total over validated values including synthesized NULL. If source failure order or expression totality cannot be established, use the unchanged reference if it is qualified and allowed before workers start, otherwise refuse. Do not restart on corruption.

Freeze projection identity, partition count, partition hash identifier and attempt-local seed; use the same unsigned hash reduction for both roles. Identical equality projection must route together for every comparator-equal non-NULL pair, including cross-width values and normalized decimals. Count each occurrence with its authoritative primary-key ordering token. Keep LEFT NULL keys on an unmatched lane; RIGHT NULL keys are validated and counted at source but excluded from matching. Partition ownership is exclusive by logical ordinal, irrespective of which worker runs it. Recheck equality on every candidate from a bucket; never deduplicate duplicate key values or equal projections. Data errors from serial validation precede execution; if independently fallible worker faults could race, aggregate them only through the profile's documented logical failure order, never by waking thread. Revocation still vetoes release without exposing protected diagnostics.

## Match, order and seal

For each left occurrence, count ON=TRUE after equality and ON residual, **before** WHERE. WHERE=TRUE alone emits the projected pair. Record a match even if WHERE rejects it. LEFT synthesizes exactly one right NULL only after all possible right candidates for that left occurrence are covered and none passed ON; then evaluate WHERE once. INNER never synthesizes. Track readiness by occurrence, not key or projected value. Stage output privately by (left primary-key order, right primary-key order); the synthetic marker is distinct from any stored right row and occurs only for an unmatched left. Use R064 for ordered output runs if separately eligible, without changing source or result authority. Only after all partition and NULL-lane closures verify may LIMIT cut the globally ordered prefix; success is atomic and no cursor escapes beforehand. An empty bucket, short read, worker exit or late output cannot substitute for a verified closure.

## Handle skew and spill without splitting correctness

Reserve snapshot pins, per-worker hash/scan memory, candidate work, pair-order output, manifest capacity and coordinator margin before ownership transfer; charge actual bucket comparisons, residuals and output. Bound per-partition memory via protected immutable ordered pages, **not by repeatedly repartitioning hot equal keys**. Seal full left/right partition inventories before processing. In the overflow path visit sealed left pages by ordinal; keep bounded per-page match state, read every sealed right page by ordinal against that left page, verify each physical/logical member and first/last occurrence, and keep one owner across the whole right-page scan (no cross-worker match bitmap merge). Reclaim that page's match state only after its null-extension obligations are staged. Track completed left-page/right-page visits, including zero candidate pages, with monotonic scan ordinals; a complete manifest is not proof the reader processed all members. Tenant grant measures repeated right reads, pair visits, page metadata, manifests, output runs, and peak overlap; use checked charges and reject on exhaustion, never cap multiplicity. Do not hold a left page while waiting for capacity needed to reopen the right stream; reserve that capacity before starting the tile. Choose spill only in an admitted placement/custody scope and never silently downgrade to plaintext or unrelated storage. Pin result-release eligibility until the coordinator validates closure through current authority. After cancellation discard stale generation outputs; no budget credit until verified cleanup.

## Handoff and conformance

- [Plan selection](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md) owns eligibility; [join](../../crates/samueldb-query/src/execution/join.contract.md) owns occurrence matches and synthetic rows. [Pipeline](../../crates/samueldb-query/src/execution/pipeline.contract.md) supplies role/range coverage; [executor](../../crates/samueldb-query/src/execution/executor.contract.md) alone publishes.
- [Spill](../../crates/samueldb-query/src/execution/spill.contract.md) and [reservation](../../crates/samueldb-resource/src/reservation.contract.md) own exact scoped member custody and checked peak charges.
- [Integration contract](../../tests/integration/model_interoperability.contract.md) checks duplicate and NULL behavior, comparator recheck, reversed completions, right-page loss, cancellation and withholding LIMIT success. These are design acceptance obligations, not runtime certification.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: literal candidate | Review context |
| Ownership | L13: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L19: Handoff and conformance | Review section |
| Behaviour | L17: literal candidate | Review context |
| Integration | L19: Handoff and conformance | Review section |
| Concurrency | L1: Exact native parallel INNER and LEFT equijoins | Review section |
| Scalability | L9: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L7: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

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
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
