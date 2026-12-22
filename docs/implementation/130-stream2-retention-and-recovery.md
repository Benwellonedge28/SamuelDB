---
document_id: "SDB-DOC-A1AF9A06CDDF9E0FA969"
title: "STREAM2 retention, continuity and restart state machine"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/130-stream2-retention-and-recovery"
contract_level: 3
design_path: "docs/implementation/130-stream2-retention-and-recovery.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "051d04068f6b44de12005e8146e4a4b0e247fd0cdd8087bea04d3a587102cd67"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "68757d191cce6a7b740e1ccb414db15082e0bae0f9ebf882c3e33622ae3fa520"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# STREAM2 retention, continuity and restart state machine

**Revision 058:** [Scoped design refinement](393-r058-feed-governance-contract.md); applies only to the named candidate profiles.

**Design only.** C1 protects acknowledgement metadata; H1 protects coverage evidence. Neither is a proof of external consumer side effects. For STREAM2 there is no automatic loss recovery by selecting another source, starting from latest or opening an H1 view as a database.

## Required retention

- The published checkpoint pins its exact B1 and H1 artifact (base-only at enrollment) so its batch boundary can be re-derived or verified. The previous parity checkpoint and any outstanding accepted candidate retain their anchors until explicitly superseded under barriers. The provider must reload durable pin references before authorized reclamation after startup.
- The active enrollment additionally preserves the source’s continuous replay history from approved B1 through the newest offered/verified committed extent, including original row evidence needed for membership from the base forward. H1 v1 extents are cumulative; do not assume an ACK at progress P permits deleting the base or earlier frames needed to reconstruct old row state. Checkpoint metadata does not substitute for exact typed preimages. A rebased subscription after a newer base is a separate enrollment/transition, not covered here.
- New H1 for delivery must preserve exact approved B1, preceding member byte digests, scope and lineage. It may include complete later files, never a fork or silent omission of abort-only files. Exact old extents named by a C1 slot remain readable; approval of a larger extent does not retroactively rebind a stored hash to a different file. No synthetic successor file chosen by order of filenames or newest clock.
- Budget quota applies to immutable archives, metadata generations/slots, buffered delivery and staging pins. On pressure stop new work and report approved observed lag/gap. Durable retirement can release pins after explicit scope/authority and safe closed generation proof. Environments unable to provide persistent pin authority across process restart may offer STREAM1 only. They may not pretend no gap, silently shrink pin coverage or claim restart ability based on process-local references.

## Restart states

| State | Proof needed | Result/next state |
|---|---|---|
| Acquire | Reacquire exclusive checkpoint authority and ensure old delivery lease cannot advance progress or publish stale data. | Busy/unavailable if not proved. |
| Load | Validate stable store/subscription/tenant/definition, C1 slots, independent acknowledged generation where available. | Active selected or explicit closed/unknown/conflict. |
| CheckCoverage | Verify B1 anchor, exact extent digest, sealed matching Commit/BatchID, full replay span and retained reference evidence. | Gap, corruption or StaleScope prevents ordinary delivery. |
| Reauthorize | Current principal and policy still permit original definition and fields/images. | No stale policy grants; definition change must open new subscription. |
| Replay | Compute same eligible ordered batch sequence after verified acknowledgement. | Replay unacknowledged data with same logical BatchID and newly scoped receipt. Drop stale credit/session receipts, not verified progress. |
| Publish | Normal bounded whole-batch delivery and verified durable ACK. | On transition uncertainty repeat ResolveProgress under checkpoint fence; do not execute consumer effects. |

A consumer with durable side effects should use batch identity and its own transactional deduplication/checkpoint subject to its external system’s guarantees. That arrangement is outside SamuelDB’s producer responsibility; no blanket “exactly once.” A fully verified upstream data Commit with missing consumer acknowledgement remains eligible for redelivery, not safe-to-skip. A fully verified consumer acknowledgement with no durable consumer side effect may still advance the checkpoint: its semantics are the acknowledged contract, not execution of an external action.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Ownership | L12: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L10: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L5: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L12: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L5: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L5: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L5: literal candidate | Review context |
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
