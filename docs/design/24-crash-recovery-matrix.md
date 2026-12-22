---
document_id: "SDB-DOC-8016FE31911D5AC49945"
title: "Local crash/recovery and outcome matrix"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/24-crash-recovery-matrix"
contract_level: 1
design_path: "docs/design/24-crash-recovery-matrix.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "118b59a186015089a320f0e967c3ec6ad729ac6636c2c9fdd7c3fe8ebf1a64c1"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0794e27c99602202174a654ab6eef4904cd9fb7361500c808f32e762496d436e"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Local crash/recovery and outcome matrix
**Status: proposed qualification contract.** Scope: one durable writer, local WAL and snapshot index under [F1](23-durable-file-envelope-draft.md). Open resumes only after integrity checks and a single authoritative view. No external notification, posting or side effect is performed by replay.

## WAL batch rules
A batch has scoped transaction identity, expected schema/security epoch, starting ordinal, ordered mutation records, side-effect intent records and a commit decision binding those records via domain-separated digest. An abort can exist only before durable commit. Any acknowledged decision must be in a contiguous durable history (allow transaction IDs to have gaps; do not infer the existence of missing commits from an absent probabilistic index). A future checkpoint embeds a verified outcome index and replay frontier, so old retained client idempotency keys cannot turn into fresh operations after truncation. Record preparation, decision, publication, acknowledgement as distinct events. A transaction marked durable cannot revert to an abort to resolve client timeouts.

| Fault boundary | Allowed recovered result | Forbidden result / check |
|---|---|---|
| Before any WAL record for this transaction | No committed effects. | No new receipt. |
| During mutation frames, with no valid decision | No committed effects from incomplete uncommitted tail. | No visible subset; validate required preceding frames. |
| Complete decision written but barrier not established | Either complete commit on verified surviving bytes or no committed effects where the decision is absent; caller which lost connection resolves outcome. | No ACK was allowed. Invalid required chain fails closed, not an invented decision. |
| Barrier confirmed, no publication yet | Complete commit from durable replay. | No completed abort, no second posting via idempotent retry. |
| Publication visible, response interrupted | Complete commit and scoped outcome lookup. | No new transaction when original key/digest match. |
| Response acknowledged | Complete commit. If required acknowledged prefix cannot be verified, quarantine and escalate to approved recovery. | Never open normally at an earlier boundary and lose acknowledged work silently. |
| Checkpoint data durable, manifest not durable | Reopen prior qualified manifest plus retained WAL; newer checkpoint may be ignored if not authoritative. | No early truncation. |
| Manifest durable, old files being reclaimed | Reopen new manifest plus required WAL; old files still pinned where applicable. | No deletion of still-referenced generations. |
| Two qualified manifests but ambiguous authority pointer | Verify generation lineage and preservation of acknowledged frontier; resolve only with evidence, or fail closed. | Do not pick newest timestamps or rebuild state by guessing. |
 
## Outcome lookup and write fence
A caller supplies authenticated tenant/operation/key context and original digest. Terminal statuses: committed (with original durable receipt), definitely aborted, not accepted (only if the server can prove it), unknown (including expired lookup), or denied. An expired identity is never implicitly safe for replay. New writer incarnation must be fenced against stale handles; an explicit restore/promotion creates a new writer epoch. A unique operation identifier is retained at least through agreed retry and backpressure policy windows.

## Future tests
Inject short writes, disk-full, partial frames, sync failures before/after decision, lost response and controller crash. Inspect unsupported media behavior separately. Run process-kill, OS restart and real power-cut cases under instrumented qualified storage. Check visible state against a serial oracle, durable receipt equivalence and retention/frontier proof. Any forbidden result blocks the durability claim for that profile.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L23: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L5: literal candidate | Review context |
| Requirements | L4: WAL batch rules | Review section |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L20: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L23: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L20: literal candidate | Review context |
| State management | L23: literal candidate | Review context |
| Integration | L20: literal candidate | Review context |
| Concurrency | L19: Outcome lookup and write fence | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L5: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L23: literal candidate | Review context |
| Reliability | L20: literal candidate | Review context |
| Recovery | L1: Local crash/recovery and outcome matrix | Review section |
| Persistence | L4: WAL batch rules | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L23: literal candidate | Review context |
| Extensibility | L22: Future tests | Review section |
| Configuration | L20: literal candidate | Review context |
| Observability | L20: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L20: literal candidate | Review context |
| Testing | L22: Future tests | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L5: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | L5: literal candidate | Review context |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L23: literal candidate | Review context |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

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
