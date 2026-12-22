---
document_id: "SDB-DOC-2444283FEC233B3E5DCD"
title: "G1–G2 implementation baseline and precedence"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 159
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/55-g2-implementation-baseline"
contract_level: 3
design_path: "docs/implementation/55-g2-implementation-baseline.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2444283FEC233B3E5DCD-R159-01"]
test_ids: ["TEST-2444283FEC233B3E5DCD-R159-01"]
referenced_requirement_ids: []
prior_document_sha256: "88d5a89034a91f422b0e0ec49cab77544b38b2606870ac2b033134c4aeeb91b3"
source_revision: "Rev145"
coverage_status: "R159 G2-D1/D1C scoped durable reconciliation; D4 remains held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f5833beb9f10ced94366dc0056f80ad9e463eb8337a7a342c8e7d14e63eb9887"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-2444283FEC233B3E5DCD-R159-01","test":"TEST-2444283FEC233B3E5DCD-R159-01","status":"NotRun"}]
---

# G1–G2 implementation baseline and precedence

**Revision 012:** use the [checked byte layouts and fixtures](63-g2-durable-format-profile.md) for G2-D1 synthetic work. Earlier intended terminal/recovery semantics remain controlling; no runtime or provider is qualified here.

**Revision 011 design reconciliation.** This takes the completed master audit as input. It is a bounded first-release handoff, not approval of final stable file formats, runtime qualification, a GitHub action or changes to an actual repo. The source pin is still SamuelDB main 7f3fa81720bb4f64adade9c1f4fef7de55958b6e.

## Selected vertical slice
Build a safe native, embedded, single-writer store with qualified capability reporting, scoped authorization, exact integer/decimal/rational values, one authoritative relational/KV catalog, coherent MVCC and serialized write validation, local durable WAL + checkpoint, proven outcome lookup and isolated backup/restore. G1 provides volatile reference behavior; it cannot return durable evidence. G2 development tests use synthetic data on explicitly qualified media. No production customer books or externally exposed listener are in this release blueprint. Protected at-rest P1, wire/TLS and enterprise/recovery operations remain separately gated under G3, replication under G4 and later features under their named profiles. A local synthetic profile cannot be marketed as protected or suitable for financial records merely because it survives a test.
 
## Reading and decisions
1. [Safe Rust gate](52-safe-rust-and-contract-governance.md) and [Rust companion inventory](RUST-CONTRACT-INDEX.md) have unconditional precedence. No new Rust source paths or companions are introduced by this revision.
2. Apply this revision's [WAL decisions](56-terminal-outcome-and-wal-decision-format.md), [restart and recovery](57-restart-checkpoint-and-durability-evidence.md), and [typed exactness](58-exact-values-and-exit-boundaries.md) narrowly to the first local slice. The candidate format additions must be reviewed and tested before a public on-disk promise; use synthetic fixtures for implementation first. Earlier drafts remain rationale wherever the candidate decision changes a detail, not alternative mechanisms that both ship.
3. General features and the [master design trace](MASTER-DESIGN-TRACE.md) retain all scopes and roadmap gates. Do not infer deployment support from a descriptor or unsupported option. If a requested feature requires external credentials, real hardware, tenant policy or certification, implement negative capability handling and use synthetic fixtures until independently approved/providers qualified.
 
## Candidate reconciliation decisions
| Earlier ambiguity | Controlling decision for initial embedded candidate |
|---|---|
| Direct file root vs coordinator publication | A provider publishes storage metadata, not database transaction visibility. Only the coordinator publishes receipt/data at the same logical frontier after validated barrier or replay. |
| Abort with a returned terminal retry receipt | A known terminal external retry outcome needs durable, scoped evidence. No valid commit marker is neither a proof of historical non-admission nor a safe reason to mint a new identity. |
| Missing/corrupt log vs truncated active file | Recover only verified continuous history; ignore only a demonstrably incomplete uncommitted active suffix. A damaged required or ambiguous region refuses readiness and cannot be “repaired” by dropping acknowledged work. |
| Two checksums described for same value | Exact-CV1 value identity, physical stored-object checksums, logical row digests and cryptographic receipts are separate domains with separate purpose. |
| Prior statements about safe platform choices | No unsafe/FFI exception. If media or provider guarantee can't be exercised through compliant APIs, refusal or explicit volatile **before admission**; never opening as durable and downgrading mid-flight. |
| Use of G6 SQL/model features early | Declare actual G2 subset and unsupported forms. No pretend support for prepared/window, online re-sharding, protected exports, optional function runtime or AI merely because master specs exist. |
 
Read [ordered work slices](60-implementation-sequence-and-responsibility.md), [negative and recovery test vectors](59-durable-release-fixture-matrix.md) and [release dossier](61-release-readiness-and-open-provider-gates.md). Markdown validation is not evidence any engine logic runs.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L8: literal candidate | Review context |
| Requirements | L12: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L12: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L8: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L8: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | L8: literal candidate | Review context |
| Serialization | L8: literal candidate | Review context |
| Compatibility | L8: literal candidate | Review context |
| Observability | L8: literal candidate | Review context |
| Testing | L8: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L8: literal candidate | Review context |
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


## Revision 159 — G2-D1/D1C durable candidate reconciliation

The baseline defines the goal, not an activation matrix. D1 mode 1 remains the earlier durable container candidate; initial typed mode-2 D1C follows the narrower 70/75 contracts. Provider requirements and independent evidence apply to the explicitly requested candidate, never inherited from G1-V. Backup/restore and later gates require their own nominated scope and evidence.

Controlling design references: [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](75-d1c-implementation-gates.md) · [92-d1c-provider-qualification-dossier.md](92-d1c-provider-qualification-dossier.md).

**REQ-2444283FEC233B3E5DCD-R159-01.** MUST distinguish D1 and D1C modes, their independent fixture scopes and gate status.

**TEST-2444283FEC233B3E5DCD-R159-01 (NotRun; verifies REQ-2444283FEC233B3E5DCD-R159-01).** Proposed NotRun: compare a valid mode-1 reference descriptor and mode-2 request; mode-1 evidence does not satisfy mode-2 typed admission.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.
