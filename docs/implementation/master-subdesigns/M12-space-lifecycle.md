---
document_id: "SDB-DOC-7BC586354986168736DE"
title: "M12/M13: Physical allocation, expansion and verified defragmentation"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M12-space-lifecycle"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M12-space-lifecycle.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F09","F12","F48"]
prior_document_sha256: "7dc6da4080519c41ecdf4f2e14737f8c8de6004304f0294d9cffeabba359560b"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1a1cb741ef40f4602c44d4292f739881b2758b466d2dc6adc0031924b26bfd73"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# M12/M13: Physical allocation, expansion and verified defragmentation

**Revision 047:** [Scoped design refinement](../314-r047-storage-recovery-authority.md); this takes precedence for its named first profiles only.

**Candidate subdesign, not implemented.** Extends the [native F1 provider](../features/F09.md), [pinned versions](../features/F12.md), and [qualified alternate providers](../features/F48.md). Retain existing storage-native allocation/free-space owners and storage-btree for optional page formats; transaction remains the only authority over logical visibility. Safe Rust, owned buffers and qualified buffered/positional I/O only. No memory mapping, raw device access, native shim, unauthorized external storage call or new code path is implied.

## Inputs and output
SpaceSnapshot identifies store, writer fence, verified manifest generation/root, observed capacity, verified reusable extents, and pending or pinned bytes. Allocate receives object/page class, checked size and alignment, operating quota, expected generation and authorized scope. Its scoped Reservation names generated target IDs, admitted byte count and state; no output is a row locator visible to queries merely because space was reserved. Checkpoint and replication/backup owners supply current qualified reachability and pins; I/O diagnostics do not prove liveness. DefragPlan identifies immutable source objects, proposed replacements, mapping, expected root, revalidation checks and physical space floor required to retain old and new copies temporarily.

## Ordered behavior and invariants
1. Build free-space evidence from an authoritative verified manifest and qualified pin/retention reports, not directory names, file age, OS “free” counts, or stale counters. Capacity, reclaimed space pending verification, externally pinned bytes and staged reservations are distinct amounts. In the first append-only provider, allocate freshly generated immutable object locations; treat whole unreachable objects as reclaimable only after verification. Optional page format may reuse eligible extents through its versioned map under qualified page/file semantics.
2. Check size, alignments and arithmetic against scope and budget before reserving; use checked addition/multiplication including metadata and temporary copy. Expanding storage means admitted additional generation-owned space or approved provider allocation, never changing logical key or record-size semantics. Reconcile requested versus actual capacity on the qualified host. A failed or short write consumes only appropriately recorded physical work and cannot publish a partially bound object.
3. Defragment through Reserve → Stage → Verify → Publish → Retire. Use copy-on-write replacement, verify lengths and checksums plus qualified exact logical records and owning reference graph, then revalidate writer/generation before durable fenced manifest replacement. Do not move authoritative data in-place. Old physical records stay available to eligible pins. Only then propose reclaim; checkpoint metadata records operation and proof kind. Discard unreachable stages only under evidence, not name heuristics.
4. If interrupted prepublication, keep previous authority and clean stage when proved unreachable. If publication may have succeeded, reconcile verified roots and fence further ambiguous authority. Interruption after durable publication may leave both generations reachable until retirement; keep both conservatively and re-evaluate pins. Reclamation never alters logical state and must not preempt recovery/replication or auditable erasure controls.

## Failures and acceptance
- Reserve 12 units plus 3 temporary units with only 14 admissible; refuse without extension/publication, even when OS reports more free.
- Competing allocators present the same stale generation; their physical locations cannot alias or publish overlapping authority.
- Interrupt a fragmented-generation rewrite before/after manifest replacement; old/new exact authorized reads stay consistent and a pinned old-generation iterator survives.
- Reuse of optional page extent requires evidence all owners are retired; missing or incomparable pin/backup report refuses, including under NoSpace pressure.
- Corrupt a replacement or force a short write; verified source remains authoritative and diagnostics identify the phase without unsafe erasure claims.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Scope | L5: literal candidate | Review context |
| Ownership | L5: literal candidate | Review context |
| Does not own | L12: literal candidate | Review context |
| Requirements | L10: Ordered behavior and invariants | Review section |
| Definitions | L12: literal candidate | Review context |
| Design principles | L5: literal candidate | Review context |
| Invariants | L10: Ordered behavior and invariants | Review section |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L12: literal candidate | Review context |
| Interfaces | L8: literal candidate | Review context |
| Behaviour | L10: Ordered behavior and invariants | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L8: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L5: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L16: Failures and acceptance | Review section |
| Reliability | L16: Failures and acceptance | Review section |
| Recovery | L14: literal candidate | Review context |
| Persistence | L5: literal candidate | Review context |
| Serialization | L11: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L5: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L11: literal candidate | Review context |
| Interoperability | L5: literal candidate | Review context |
| Compliance | L5: literal candidate | Review context |
| Testing | L16: Failures and acceptance | Review section |
| Implementation plan | L11: literal candidate | Review context |
| Acceptance criteria | L16: Failures and acceptance | Review section |
| Traceability | L8: literal candidate | Review context |
| Design decisions | L12: literal candidate | Review context |
| Risks | L16: Failures and acceptance | Review section |
| Open issues | L8: literal candidate | Review context |
| References | L5: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L11–16, Ordered behavior and invariants; L12: 1. Build free-space evidence from an authoritative verified manifest and qualified pin/retention reports, not directory names, file age, OS “free” counts, or stale counters. Capacity, reclaimed space pending verification, externally pinned bytes and staged reservations are distinct amounts. In the first append-only provider, allocate freshly generated immutable object locations; treat whole unreachable objects as reclaimable only after verification. Optional page format may reuse eligible extent […] | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | L17–24, Failures and acceptance; L18: - Reserve 12 units plus 3 temporary units with only 14 admissible; refuse without extension/publication, even when OS reports more free. | Review applicability and completeness |
| Acceptance evidence | L17–24, Failures and acceptance; L18: - Reserve 12 units plus 3 temporary units with only 14 admissible; refuse without extension/publication, even when OS reports more free. | Review applicability and completeness |

Open evidence-location review: interface, dependency. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
