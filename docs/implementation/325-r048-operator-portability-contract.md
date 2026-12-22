---
document_id: "SDB-DOC-B734A832CDE111E149B1"
title: "Reproducible documentation, codec retirement and spike-event interchange"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/325-r048-operator-portability-contract"
contract_level: 3
design_path: "docs/implementation/325-r048-operator-portability-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F53","F56","F57","F61","F81"]
prior_document_sha256: "a8cc79f95caf0a96de604816a80fd8d34bd4ed9b9ff7866f5d6466b33fb10a36"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "68f54855a41622ea33ae2a6799cac9650b2922037715dd10af2511f3f38ad778"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Reproducible documentation, codec retirement and spike-event interchange

**Revision 048 candidate · F53/F56/F57/F61/F81.** Refines [documentation generation](46-developer-contracts-and-doc-generation.md), [extension lifecycle](16-extensions-foreign-interfaces.md), [portable C process boundary](294-p066-c-compatible-process-protocol.md), and [future computing data](../design/38-future-computing-profiles.md).

## Deterministic documentation export

DOCGEN1 consumes one approved immutable record binding release, manifest and renderer digests plus entries keyed by stable document IDs; each entry binds public schema digest, exact capability state, sample fixture identity and approved output name. Reject duplicate IDs, unknown required manifest versions, unsupported advertised capability and fixtures without publication rights. Only write relative names from the document registry, rejecting traversal, collisions and absolute output. Sort artifact entries by UTF-8 bytes of registered names; encode prose in UTF-8 with LF and exactly one terminal LF; never inject build clock, path or host data. Seal exact per-file SHA-256 digests in a separate manifest that does not include its own digest; then atomically publish the complete generation. Cancel preserves the old generation. Reversed entry input and changed locale produce identical bytes; unauthorized fixtures fail before exposure. C documentation publishes the process protocol only, not Rust ABI allocation/free routines.

## Persisted codec retirement

Fence new binds using exact (logical type identity, version, semantic fingerprint, activation generation) before starting retirement census. Pending queries and cached plans must prove enrollment under a prior authorized lease and cannot start anew after fencing. Account separately for live values, retained snapshots/archives, active typed reader leases, and unresolved lineage. The same catalog/registry generation guards census and terminal retirement CAS. Any unknown or remaining dependency prevents decoder removal. An old decoder stays available only to authorized obligations; do not use its presence to reopen writes. Removal permits lossless opaque interchange only if explicitly agreed in that artifact manifest. Fixture: migrating all live rows still cannot retire a codec referenced by an unexpired backup; a stale cached plan cannot introduce new work while it drains.

## Spike event data

SPIKE1 is an inert measurement profile. Each event key is (dataset, source, clock epoch, channel, sequence), with unsigned tick, exact rational tick period, immutable origin reference and payload fingerprint. Within one channel/epoch require increasing sequence and nondecreasing ticks. Wrap or reset requires an explicit new epoch record with provenance; chronology across epochs is not inferred. Track verified half-open coverage and missing intervals separately. Stage a chunk and its manifest-bound coverage, then atomically publish with same-key/same-digest replay and same-key/different-digest refusal. A failed chunk cannot imply silence. Fixture: ticks 65534,65535,0 in one epoch refuse; new epoch accepts 0 without backdating. An empty complete interval differs from an uncovered interval.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | L11: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L5: Deterministic documentation export | Review section |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L11: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L1: Reproducible documentation, codec retirement and spike-event interchange | Review section |
| Resource safety | L7: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | L7: literal candidate | Review context |
| Serialization | L1: Reproducible documentation, codec retirement and spike-event interchange | Review section |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L15: literal candidate | Review context |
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
