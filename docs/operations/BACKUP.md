---
document_id: "SDB-DOC-F51716BA01B4A2973A81"
title: "Backup"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 162
status: "draft"
implementation_status: "not-assessed"
component: "docs/operations/BACKUP"
contract_level: 1
design_path: "docs/operations/BACKUP.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F51716BA01B4A2973A81-4421DB0FF9","REQ-F51716BA01B4A2973A81-CC14086A9F","REQ-F51716BA01B4A2973A81-R162-01"]
test_ids: ["TEST-F51716BA01B4A2973A81-3E27B86423","TEST-F51716BA01B4A2973A81-R162-01"]
referenced_requirement_ids: []
prior_document_sha256: "f7ebed9fcc97bd54edd737c7f76f0f0b15bb68ad237b98d1e512c9237aae1c56"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "74925e32ae29952d819673df68a9d2bf4f57cbd7c5f878481ccb069e43090ce7"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F51716BA01B4A2973A81-4421DB0FF9","REQ-F51716BA01B4A2973A81-CC14086A9F"],"verification":["TEST-F51716BA01B4A2973A81-3E27B86423"]}}
paired_requirement_tests: [{"requirement":"REQ-F51716BA01B4A2973A81-R162-01","test":"TEST-F51716BA01B4A2973A81-R162-01","status":"NotRun"}]
---

# Backup

**Status:** proposed design.

## Design decision
Produce a qualified base+WAL chain and a digest-checked manifest with scope, version and required keys.

## Operational contract
Pin a coherent snapshot and retained log positions. Publish completion after remote/object verification not after enqueueing upload.

## Acceptance evidence
Interrupt backup, corrupt a referenced object, exercise incremental gap/restore and report actual usable recovery point.

[Parent subsystem contract](../design/11-backup-operations.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Scope | L6: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L6: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: Design decision | Review section |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | L14: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L8: Operational contract | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L6: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L12: literal candidate | Review context |
| Persistence | L6: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L6: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L11: Acceptance evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L11: Acceptance evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | L5: Design decision | Review section |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L14: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F51716BA01B4A2973A81-4421DB0FF9 | 5 | requirement_group |
| REQ-F51716BA01B4A2973A81-CC14086A9F | 8 | requirement_group |
| TEST-F51716BA01B4A2973A81-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L6–8, Design decision; L7: Produce a qualified base+WAL chain and a digest-checked manifest with scope, version and required keys.; existing IDs REQ-F51716BA01B4A2973A81-4421DB0FF9, REQ-F51716BA01B4A2973A81-CC14086A9F | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–17, Acceptance evidence; L13: Interrupt backup, corrupt a referenced object, exercise incremental gap/restore and report actual usable recovery point.; existing IDs TEST-F51716BA01B4A2973A81-3E27B86423 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F51716BA01B4A2973A81-4421DB0FF9, REQ-F51716BA01B4A2973A81-CC14086A9F and existing verification identifiers TEST-F51716BA01B4A2973A81-3E27B86423 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Synthetic B1-ID1/H1-ID1 archive candidate only; not a runtime qualification or format freeze. The previous 1.0 mode 2 and other protected paths are unchanged.

Controlling design references: [77-d1c-b1-archive-byte-format.md](../implementation/77-d1c-b1-archive-byte-format.md) · [94-d1c-h1-binary-extent.md](../implementation/94-d1c-h1-binary-extent.md).

**REQ-F51716BA01B4A2973A81-R162-01.** MUST identify trusted expected exact current checkpoint cut and qualified mode3 coverage separately from archive integrity, and retain one exact complete ledger including reservation-only history. Archive publication is private staging plus existing qualified durability evidence, not source-store mutation.

**TEST-F51716BA01B4A2973A81-R162-01 (NotRun; verifies REQ-F51716BA01B4A2973A81-R162-01).** NotRun: A complete position-0 checkpoint retaining reserve ...02 and valid OutcomeRef is non-genesis. Strip OutcomeRef while preserving F=0: refuse publication, source untouched.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
