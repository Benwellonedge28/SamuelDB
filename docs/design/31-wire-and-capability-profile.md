---
document_id: "SDB-DOC-EFF6558343D9682C6A9F"
title: "Capability discovery, wire negotiation and error contract"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/31-wire-and-capability-profile"
contract_level: 1
design_path: "docs/design/31-wire-and-capability-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-EFF6558343D9682C6A9F-822A5B4516"]
referenced_requirement_ids: []
prior_document_sha256: "47ed1eec21c9ba85d1f6d6a53e37fcca3c66f5cd4a1734e5dc116647fb348201"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "17927d33cffc67712e08b56bc77b94836f3cc28bd6698a1f7263a76bc570dd0f"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-EFF6558343D9682C6A9F-822A5B4516"]}}
---

# Capability discovery, wire negotiation and error contract
**Status: proposed.** Native Rust API and standalone/cluster clients expose the same versioned, privacy-aware capability report without implying support from a class of hardware.
 
A capability is a stable qualified ID, revision, status, scope (database/profile/operation), and optional effective resource bounds. Profile advertises actual durability, isolation modes, supported types/codecs/auth/transport and concurrency limits. Before authentication, minimize server fingerprinting; expose tenant-specific detail only after scoped authorization. The client declares mandatory and optional IDs; intersect compatible versions on open/handshake and reject missing mandatory IDs. Explicit caller opt-in is required to choose a weaker mode. Renegotiate on new sessions or changed profile epoch; fail a pinned transaction if a required guarantee no longer holds.
 
Wire frames negotiate a version, maximum frame, compression and flow limits; frame fields and auth go through bounded trusted parsing. Profile one uses TLS over an approved transport; optional multiplexed QUIC is a separate adapter [RFC 9000](https://www.rfc-editor.org/info/rfc9000/), not assumed to supply application transaction ordering. Request IDs coordinate in-session response matching only. Distinguish them from durable idempotency identity. A stream has explicit open/data/credit/end and one terminal status; cancellation after commit never reverses it. Repeated or replayable transport messages do not become newly authorized operations without valid policy and replay identity.
 
## Error envelope
Use stable category, safe public text, bounded detail, profile/version, optional private correlation, and retry advice: never, retry new transaction, retry original key, or resolve unknown. Return proven abort only when known. Unsupported, denied, expired, budget and corruption have different client consequences; do not expose unauthorized object presence through error distinctions. Rate limiting or cancellation does not downgrade durable guarantees.
 
## Acceptance
Exercise version intersection, required-feature loss mid-session, compressed quota breaches, unknown critical features, credits/reordering, scoped trace lookups, pipeline idempotency and lost connection after durable commit.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L4: literal candidate | Review context |
| Scope | L4: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L6: literal candidate | Review context |
| Requirements | L4: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L6: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L6: literal candidate | Review context |
| Behaviour | L4: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L4: literal candidate | Review context |
| Concurrency | L4: literal candidate | Review context |
| Scalability | L6: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L6: literal candidate | Review context |
| Resource safety | L4: literal candidate | Review context |
| Security | L4: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L1: Capability discovery, wire negotiation and error contract | Review section |
| Reliability | L9: literal candidate | Review context |
| Recovery | L9: literal candidate | Review context |
| Persistence | L6: literal candidate | Review context |
| Serialization | L1: Capability discovery, wire negotiation and error contract | Review section |
| Compatibility | L4: literal candidate | Review context |
| Extensibility | L4: literal candidate | Review context |
| Configuration | L4: literal candidate | Review context |
| Observability | L12: literal candidate | Review context |
| Interoperability | L1: Capability discovery, wire negotiation and error contract | Review section |
| Compliance | L6: literal candidate | Review context |
| Testing | L11: Acceptance | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L9: literal candidate | Review context |
| References | L6: literal candidate | Review context |
| Revision history | L4: literal candidate | Review context |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-EFF6558343D9682C6A9F-822A5B4516 | 11 | evidence_group |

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
| Acceptance evidence | L12–15, Acceptance; L13: Exercise version intersection, required-feature loss mid-session, compressed quota breaches, unknown critical features, credits/reordering, scoped trace lookups, pipeline idempotency and lost connection after durable commit.; existing IDs TEST-EFF6558343D9682C6A9F-822A5B4516 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
