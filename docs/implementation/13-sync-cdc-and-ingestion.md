---
document_id: "SDB-DOC-B054E06CA06B33ACBE85"
title: "CDC, offline operations, event ingestion and lineage"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/13-sync-cdc-and-ingestion"
contract_level: 3
design_path: "docs/implementation/13-sync-cdc-and-ingestion.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-B054E06CA06B33ACBE85-0021C35443"]
referenced_requirement_ids: []
prior_document_sha256: "9c49ffc7facac5324f46a668f64fed24c4accecdf754c341e82e9ff38435e1fb"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1fff2c72052bc509d8207a75f8d502de9f5829892850a3048e025723501fb22a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-B054E06CA06B33ACBE85-0021C35443"]}}
---

# CDC, offline operations, event ingestion and lineage

**Revision 058:** [Scoped design refinement](391-r058-subscription-depth-contract.md); applies only to the named candidate profiles.

**Revision 048:** [Scoped design refinement](323-r048-offline-change-contract.md); this takes precedence for its named first profiles only.
**Owners:** cdc/stream/sync/ingestion/model. **G5 profiles.** Durable commit outbox is not external exactly-once delivery.

- CDC bootstrap: permission-check projection at policy epoch; pin consistent snapshot S and required WAL suffix; enumerate snapshot in deterministic key order; finish marker returns authenticated scoped cursor immediately after S. Cursor fields include stream ID, tenant, store/writer incarnation, shard/order coordinate, schema/projection digest, policy epoch, issued/expiry and ACK frontier. Send W1 batches only from published committed intents; include transaction boundary when filtering leaves subset, never disclose hidden row count. Cursor ACK monotone, never ahead of delivered frontier; repeats allowed. Resume may repeat. If expired, filtered differently, lost pin or changed incarnation with no approved mapping, return ResnapshotRequired. Development retention defaults 24 h and configured retained-bytes grant; production contract explicit. No unbounded WAL pin.
- Offline organizer: locally generated DeviceID + DeviceIncarnation + sequence + key/digest, registered scope and expected schema/base. Stages Provisional → Submitted → Accepted(receipt)/Rejected(reason)/Conflict(reference)/Unknown. Verify signatures when profile claims authenticated disconnected work; reauthorize when reconnecting. Same operation identity returns recorded disposition. Supported first merge profile: commutative grow-only set insert for explicitly declared nonfinancial fields; otherwise compare recorded base version and stage explicit conflict on mismatch. Ledger/unique/identity conflicts never use wall-clock last writer wins. Duplicate batch does not imply duplicate external event. Device reset increments new incarnation via authorized registration; previous leases can expire. Revocation cannot promise erasure of existing offline copies.
- Ingestion: source manifest/config digest → sample/quality → stage validated chunks → approve schema/structure → commit replay-safe batches → reconcile and publish evidence. Record row identity, typed raw/source reference under authorized quarantine and transform version; no auto-delete based on inferred duplicates. Use CSV with explicit delimiter, UTF-8, canonical number handling and header schema or typed logical export; diagnose invalid precision/timestamp without implicit inference. Event streams preserve per stream/shard order and declared event vs observed time; late events produce explicit correction windows. If full job atomicity required, publish staged namespace under one transaction; streaming batch profile cannot claim it.
- Data lineage is authorized like its source; write required edges with mutation, redact object samples, preserve exact aggregate version/window and retain relationships with scoped governance. Historical log remains subject to retention—use audited event model for long-lasting history.
 
## Acceptance
Reconnect within and outside lease; bootstrap boundary duplicates; denied tenant cursor; expired schema retry; provisional vs committed receipt after lost response; commutative set replay, conflicted balance requiring resolution; staged import changed checksum and separate row quarantine. Compare accepted/rejected counts and one durable effect.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L8: literal candidate | Review context |
| Requirements | L8: literal candidate | Review context |
| Invariants | L8: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L8: literal candidate | Review context |
| Interfaces | L14: literal candidate | Review context |
| Behaviour | L1: CDC, offline operations, event ingestion and lineage | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L8: literal candidate | Review context |
| Security | L8: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L8: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L13: Acceptance | Review section |
| Acceptance criteria | L13: Acceptance | Review section |
| Traceability | L10: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-B054E06CA06B33ACBE85-0021C35443 | 13 | evidence_group |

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
| Acceptance evidence | L14–17, Acceptance; L15: Reconnect within and outside lease; bootstrap boundary duplicates; denied tenant cursor; expired schema retry; provisional vs committed receipt after lost response; commutative set replay, conflicted balance requiring resolution; staged import changed checksum and separate row quarantine. Compare accepted/rejected counts and one durable effect.; existing IDs TEST-B054E06CA06B33ACBE85-0021C35443 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
