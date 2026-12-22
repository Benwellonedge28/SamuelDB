---
document_id: "SDB-DOC-ADB78508FEEF71DC95EC"
title: "P085: recoverable outbox retention and watermarks"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/245-p085-outbox-recovery-retention"
contract_level: 3
design_path: "docs/implementation/245-p085-outbox-recovery-retention.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-ADB78508FEEF71DC95EC-R166-01"]
test_ids: ["TEST-ADB78508FEEF71DC95EC-R166-01"]
referenced_requirement_ids: ["F34","F35","P085"]
prior_document_sha256: "4e8900b491ed3bdc457c0169ceea2c60d03a9d1cfe0121fe72bf6fa2aa2141c3"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "89e7b7549535c730eca741829c4ab140e2552fe2a81d28e923962695e6c21fe9"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-ADB78508FEEF71DC95EC-R166-01","test":"TEST-ADB78508FEEF71DC95EC-R166-01","status":"NotRun"}]
---

# P085: recoverable outbox retention and watermarks

**Revision 058:** [Scoped design refinement](393-r058-feed-governance-contract.md); applies only to the named candidate profiles.

**F34/F35 candidate.** Distinguish local provisional origination evidence from authoritative destination event publication. Local OFF1 envelopes and charges durably pin exact origin identity/digest and pending state; don't remove unknown or merely uploaded records. An authoritative sender's outbox event and resulting logical mutation publish in one transaction. Event identity binds tenant/store/stream, authoritative commit coordinate and within-commit ordinal with schema/profile/payload digest. No dispatch of provisional facts as committed events.

Each independently authorized consumer owns one scoped contiguous durable acknowledgement watermark. Recover committed records after verified watermark, preserving event IDs. Transport/send completion is not consumer acknowledgement; delivery is at-least-once, not remote exactly-once. GC requires watermark and all replay/backup/holds and unresolved origin references; durably publish conservative independent retention floor before reclaim. Expired cursor returns ResumeExpired with explicit authorized reseed, not empty success. Corrupt entry or unavailable prefix stops or quarantines affected scope, never skips.

Fixtures: crash commit/send, send/ACK and ACK publication boundaries; no duplicate effect claimed, no skipped event; other consumer ACK refuses; active hold retains exact pending and replay dependencies; expired cursor cannot silently switch latest.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Dependencies | L9: literal candidate | Review context |
| Data model | L5: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L7: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L5: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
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


## Revision 166 — Architecture and owner boundary reconciliation

Scoped cross-owner design clarification only. Original revision text and byte assignments remain intact. No source, format, provider, graph or profile activation; applicable acceptance remains NotRun.

Controlling design references: [130-stream2-retention-and-recovery.md](130-stream2-retention-and-recovery.md).

**REQ-ADB78508FEEF71DC95EC-R166-01.** Outbox MUST protect committed records under each applicable scoped retention/acknowledgement dependency; acknowledgement from consumer C1 cannot establish C2 delivery, remote effect, or permission to reclaim C2-required history.

**TEST-ADB78508FEEF71DC95EC-R166-01 (NotRun; verifies REQ-ADB78508FEEF71DC95EC-R166-01).** NotRun: C1 acknowledges through A10, C2 is unread at A8; reserve-only movement and retrying C1 ACK neither advance C2 nor release A9–A10 needed by C2.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
