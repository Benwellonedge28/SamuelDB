---
document_id: "SDB-DOC-DD3CC81D56867CE5F7D5"
title: "Consumer parity and fenced cutover without domain leakage"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/335-r049-consumer-integration-contract"
contract_level: 3
design_path: "docs/implementation/335-r049-consumer-integration-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-DD3CC81D56867CE5F7D5-0021C35443"]
referenced_requirement_ids: ["F06","F13","F19","F23","F27","F66"]
prior_document_sha256: "7ef8677433a55c487eccc2ac37c97ad8b8a5a7226316eab1753f525f1fe26477"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6de1877b9fccd334bb04b3e7ad7065d40c7daa40f59403845131e443137c0436"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-DD3CC81D56867CE5F7D5-0021C35443"],"dependency":["TEST-DD3CC81D56867CE5F7D5-0021C35443"],"verification":["TEST-DD3CC81D56867CE5F7D5-0021C35443"]}}
---

# Consumer parity and fenced cutover without domain leakage

**Revision 049 candidate · F06/F13/F19/F23/F27/F66.** Refines [reference consumer migration](../design/14-vimbai-migration.md), [backup and migration operations](11-backup-migration-ops.md), and [durable outcomes](56-terminal-outcome-and-wal-decision-format.md). This is an adapter contract, not permission to migrate data or write either repository.

## Two independent oracles

The consumer adapter pins actual source revision, destination profile, mapping version and a canonical journal-identity mapping before sampling. For each scoped synthetic case the database oracle compares logical rows, document fields, exact value/scale metadata, constraints, committed versus aborted decision, and replay receipt equality using generic transaction semantics. The consumer oracle separately verifies ledger balance, book permissions, journal ordering and posting-specific effects. Database comparison success cannot substitute for application correctness; do not add financial types, book policies or posting workflows to SamuelDB's core to make an adapter pass. Any mismatch blocks cutover or narrows the admissible scope; preserve sanitized evidence and original records. No production inputs are needed to design or run the synthetic fixture.

## Cutover and rollback ownership

Build at a verified source cut then reconcile each later accepted source operation, including in-flight outcomes and outbox delivery receipts. One authorized scoped route authority advances its generation after the old writer fence is durable and target data, application checks and pending receipts agree. Keep the destination nonwritable until that decision commits. A crash before approval preserves the source fence state and leaves target private; uncertainty retains fences while resolving the original cutover identity. Use one authenticated route generation on every adapter write; stale processes cannot silently fall back. A post-cutover rollback is a new migration, permitted only if replay and verification cover every later committed destination effect and attempt. Routing back by pointer alone is forbidden.

## Acceptance

A signed-scale financial amount, repeated operation ID after lost acknowledgement, unauthorized cross-book probe, and a committed operation with separately unresolved external delivery must preserve their distinct states. Crash before route CAS and after CAS before acknowledgement: exactly one generation admits writes, the old generation cannot replay a posting, and an independent unrelated tenant keeps its existing provider. Neither successful SQL comparison nor a restorable backup alone marks the consumer ready.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L9: Cutover and rollback ownership | Review section |
| Does not own | L7: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L7: literal candidate | Review context |
| Concurrency | L1: Consumer parity and fenced cutover without domain leakage | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L9: Cutover and rollback ownership | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L5: Two independent oracles | Review section |
| Acceptance criteria | L13: Acceptance | Review section |
| Traceability | L7: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-DD3CC81D56867CE5F7D5-0021C35443 | 13 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L10–13, Cutover and rollback ownership; L12: Build at a verified source cut then reconcile each later accepted source operation, including in-flight outcomes and outbox delivery receipts. One authorized scoped route authority advances its generation after the old writer fence is durable and target data, application checks and pending receipts agree. Keep the destination nonwritable until that decision commits. A crash before approval preserves the source fence state and leaves target private; uncertainty retains fences while resolving the  […]; existing IDs TEST-DD3CC81D56867CE5F7D5-0021C35443 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L10–13, Cutover and rollback ownership; L12: Build at a verified source cut then reconcile each later accepted source operation, including in-flight outcomes and outbox delivery receipts. One authorized scoped route authority advances its generation after the old writer fence is durable and target data, application checks and pending receipts agree. Keep the destination nonwritable until that decision commits. A crash before approval preserves the source fence state and leaves target private; uncertainty retains fences while resolving the  […]; existing IDs TEST-DD3CC81D56867CE5F7D5-0021C35443 | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L14–18, Acceptance; L16: A signed-scale financial amount, repeated operation ID after lost acknowledgement, unauthorized cross-book probe, and a committed operation with separately unresolved external delivery must preserve their distinct states. Crash before route CAS and after CAS before acknowledgement: exactly one generation admits writes, the old generation cannot replay a posting, and an independent unrelated tenant keeps its existing provider. Neither successful SQL comparison nor a restorable backup alone marks  […]; existing IDs TEST-DD3CC81D56867CE5F7D5-0021C35443 | Review applicability and completeness |

Open evidence-location review: requirements, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
