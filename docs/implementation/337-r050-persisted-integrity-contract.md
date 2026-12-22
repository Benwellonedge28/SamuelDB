---
document_id: "SDB-DOC-DF6C53A35538BA14C91A"
title: "Scope-bound integrity, exact compression boundaries and reference reuse"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/337-r050-persisted-integrity-contract"
contract_level: 3
design_path: "docs/implementation/337-r050-persisted-integrity-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F08","F09","F22","F49","F51"]
prior_document_sha256: "cedd8536e8f7942d296156a0054f00ccd79352b0fabdab676071bd05c6fa2049"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c857116caa02c45adc59dee16dfc5a20448d1673188563efd004909de72d9a68"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Scope-bound integrity, exact compression boundaries and reference reuse

**Revision 059:** [Scoped design refinement](397-r059-adaptive-storage-contract.md); applies only to the named candidate profiles.

**Revision 052:** [Scoped design refinement](351-r052-native-physical-evidence.md); applies only to the named first profiles.

**Revision 050 candidate · F08/F09/F22/F49/F51.** Refines [format registry](20-format-and-wire-registries.md), [native storage](03-native-storage-protocol.md), [P1R1 protected frames](168-p1r1-protected-object-format.md), and [disposal fences](309-governance-publication-fence-reconciliation.md).

## Separate corruption detection from authority

Validate bounded outer framing and required profile before payload decode. Run the registered CRC32C over its existing covered bytes as a corruption screen, then verify the contextual object digest against independently admitted evidence and, for the protected profile, manifest/envelope authentication and AEAD. A no-key or no-anchor inspection may report StructuralOnly without authoritative typed output; ExactVerified and ProtectedVerified reflect separate admitted evidence. Preserve typed unsupported-required, authority-unavailable, and corruption outcomes. Never search for a convenient replacement frame. A changed payload plus recomputed CRC with an old authoritative digest fails, as does a correctly checksummed wrong-scope object. No modified F1 layout or cryptographic algorithm is implied.

## Codec consumes exactly one qualified member

An explicitly registered codec descriptor binds format epoch, codec ID/version, exact encoded and decoded lengths, dictionary scope/version/digest or explicit absence, and decoded canonical digest. Under charged decoder window/work prove one complete stream consumes exactly encoded length, produces exactly decoded length, and agrees with decoded digest. Authenticate descriptor first in applicable protected profiles. Unrecognized required codec, wrong-scope dictionary, trailing stream or incomplete output refuses before logical exposure. Identity requires equal lengths and no dictionary. No compression activation in P1R1 is implied. A valid 17-byte stream in a declared 21-byte member refuses rather than accepting only the prefix.

## Reuse depends on manifest reachability

Dedup only immutable closed objects in identical tenant, custody, key policy, residency and retention classes. A domain-separated content digest finds a candidate but equality requires exact verified canonical bytes and contextual authorization. Manifest CAS adds the owner reference; cached counts are advisory. Retirement checks current references, pins, held/backup obligations and unresolved moves under the generation-checked disposal fence. A retired identity cannot receive new attachments. Logical quota is the same even for a hit; no cross-scope probe. Fixture a colliding digest with different bytes never aliases; a concurrent new named reference for B while A is removed stops old retirement despite cached zero.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Scope-bound integrity, exact compression boundaries and reference reuse | Review section |
| Ownership | L9: Separate corruption detection from authority | Review section |
| Does not own | L9: Separate corruption detection from authority | Review section |
| Requirements | L11: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L19: literal candidate | Review context |
| Scalability | L11: literal candidate | Review context |
| Determinism | L15: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L11: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L13: Codec consumes exactly one qualified member | Review section |
| Compatibility | L11: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Testing | L19: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L11: literal candidate | Review context |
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
