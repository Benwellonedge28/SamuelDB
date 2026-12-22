---
document_id: "SDB-DOC-D6F04C0CE474EA043763"
title: "Implementation order, acceptance IDs and release evidence"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/18-conformance-and-implementation-order"
contract_level: 3
design_path: "docs/implementation/18-conformance-and-implementation-order.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["SEC-P1"]
prior_document_sha256: "abb88d8cef5b2c21c5a44e5309f674b93302a722c3b61c3a51b02a5bfa935258"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7d909f1b44c239d79af723d5f72985c2b8d3edb76388c376a9d75bb2db5f19af"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Implementation order, acceptance IDs and release evidence

| Gate | Completion evidence before enabling |
|---|---|
| G0 | Review examples plus requirements and contracts; settle production profile inputs via operator templates. Use the draft registries when creating throwaway tests, not asserting compatibility with nonexistent prior implementation. |
| G1 | Compile independent authorities and volatile reference; NUM-P1 exact, COD-P1 CV1, CAP-P1 unsupported fails, RES-P1 quotas, ID-P1 scope. |
| G2 | NAT-P1 file/provider, TX-P1 serial histories, TX-P2 unknown receipts, REC-P1 crash/replay, CAT-P1 atomic DDL, QRY-P1 scan parity, BAK-P1 restored frontier. Prove snapshots and numeric correctness jointly, not separate side tests. |
| G3 | SEC-P1 tenant isolation, CYR-P1 no key/nonce reuse on interruption, SDK-P1 wire/precision, MIG-P1 full rollback rehearsal, OPS-P1 observable readiness; protect actual records only when independently approved. |
| G4 | REP-P1 durable quorum, REP-P2 membership, REP-P3 strong vs stale reads, replicated backup and operator disaster drill. |
| G5 | MOV-P1 fenced relocation, DST-P1 consistent chosen frontier/decision semantics, CDC-P1 at-least-once no gaps, SYNC-P1 provisional conflicts, ING-P1 resumed exact import. |
| G6 | ADV-P1 optional provider semantic parity, ADI-P1 gated reversible changes, MOD-P1 typed cross-model samples, EXT-P1 sandbox, TOOL-P1 Studio scopes. Enable separately. |
 
Evidence record fields: feature ID/contract revision, source commit and artifact digest, effective scope and config, fixtures/seeds, OS/FS/media and runtime versions, required test IDs, exact assertions and artifacts, pass/fail/skip, unknowns and owner. Review failed schedules and minimize; replay seeded deterministic simulation and use independent numerical/history oracles. Use [FoundationDB's paper](https://www.foundationdb.org/files/fdb-paper.pdf) as reference for simulation, and [SQLite's commit documentation](https://www.sqlite.org/atomiccommit.html) for power/storage assumptions. Separate simulator support from actual physical power cut, process kill, OS reboot and backup restore evidence. Different CPU/word/endian/driver qualification test matrix per profile. Test content external to ZIP; this is design.
 
## Instructions for implementation queues
Treat feature register prerequisites as ordering for future tickets. A ticket is done only when it implements normal path, typed failure path, interruption/restart when stateful, scoped authorization, compatible export and changed docs/tests. No broad readiness status if any named acceptance is absent. For expired/pinned retention windows test both boundaries. Check differential work under maliciously shaped but synthetic inputs, resource exhaustion and denied scopes; defensive assertions are not exploits. Do not require Samuel to decide compile features, limits for test data, basic Rust structure or routine evidence. Maintenance approval gates protect external actions; examples never contain live keys.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L13: literal candidate | Review context |
| Does not own | L16: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | L16: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L13: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L16: literal candidate | Review context |
| Security | L13: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | L16: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Observability | L1: Implementation order, acceptance IDs and release evidence | Review section |
| Testing | L1: Implementation order, acceptance IDs and release evidence | Review section |
| Acceptance criteria | L1: Implementation order, acceptance IDs and release evidence | Review section |
| Traceability | L13: literal candidate | Review context |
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
| Acceptance evidence | L2–15, Implementation order, acceptance IDs and release evidence; L4: &#124; Gate &#124; Completion evidence before enabling &#124; | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
