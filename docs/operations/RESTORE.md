---
document_id: "SDB-DOC-13E510E4552A2F57ABEF"
title: "Restore"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/operations/RESTORE"
contract_level: 1
design_path: "docs/operations/RESTORE.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-13E510E4552A2F57ABEF-4421DB0FF9","REQ-13E510E4552A2F57ABEF-CC14086A9F","REQ-13E510E4552A2F57ABEF-R162-01","REQ-13E510E4552A2F57ABEF-R166-01"]
test_ids: ["TEST-13E510E4552A2F57ABEF-3E27B86423","TEST-13E510E4552A2F57ABEF-R162-01","TEST-13E510E4552A2F57ABEF-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "a298d70204eb950a248f6eb855e3740d03244e158cd423a197340bbc7e87fb7c"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "22cc24c782a162dbffb5febb0b65794d248abe3d297a4db70bbf8afe159a8e04"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-13E510E4552A2F57ABEF-4421DB0FF9","REQ-13E510E4552A2F57ABEF-CC14086A9F"],"verification":["TEST-13E510E4552A2F57ABEF-3E27B86423"]}}
paired_requirement_tests: [{"requirement":"REQ-13E510E4552A2F57ABEF-R162-01","test":"TEST-13E510E4552A2F57ABEF-R162-01","status":"NotRun"},{"requirement":"REQ-13E510E4552A2F57ABEF-R166-01","test":"TEST-13E510E4552A2F57ABEF-R166-01","status":"NotRun"}]
---

# Restore

**Status:** proposed design.

## Design decision
Restore into a separately fenced directory/incarnation, verify bytes and keys, replay to target and check application invariants.

## Operational contract
Promotion is explicit after verification; never mutate the source. Record missing log or identity mismatch as a failed readiness state.

## Acceptance evidence
Recover to known points before/after mutations; validate new writer cannot collide and source remains untouched.

[Parent subsystem contract](../design/11-backup-operations.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L9: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: Design decision | Review section |
| Invariants | L9: literal candidate | Review context |
| Architecture | L14: literal candidate | Review context |
| File structure | L6: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L8: Operational contract | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L9: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L12: literal candidate | Review context |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L11: Acceptance evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L11: Acceptance evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: Acceptance evidence | Review section |
| Traceability | L9: literal candidate | Review context |
| Design decisions | L5: Design decision | Review section |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L14: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-13E510E4552A2F57ABEF-4421DB0FF9 | 5 | requirement_group |
| REQ-13E510E4552A2F57ABEF-CC14086A9F | 8 | requirement_group |
| TEST-13E510E4552A2F57ABEF-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L6–8, Design decision; L7: Restore into a separately fenced directory/incarnation, verify bytes and keys, replay to target and check application invariants.; existing IDs REQ-13E510E4552A2F57ABEF-4421DB0FF9, REQ-13E510E4552A2F57ABEF-CC14086A9F | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–17, Acceptance evidence; L13: Recover to known points before/after mutations; validate new writer cannot collide and source remains untouched.; existing IDs TEST-13E510E4552A2F57ABEF-3E27B86423 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-13E510E4552A2F57ABEF-4421DB0FF9, REQ-13E510E4552A2F57ABEF-CC14086A9F and existing verification identifiers TEST-13E510E4552A2F57ABEF-3E27B86423 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Synthetic B1-ID1/H1-ID1 archive candidate only; not a runtime qualification or format freeze. The previous 1.0 mode 2 and other protected paths are unchanged.

Controlling design references: [77-d1c-b1-archive-byte-format.md](../implementation/77-d1c-b1-archive-byte-format.md) · [94-d1c-h1-binary-extent.md](../implementation/94-d1c-h1-binary-extent.md) · [95-d1c-h1-exact-target-restore.md](../implementation/95-d1c-h1-exact-target-restore.md).

**REQ-13E510E4552A2F57ABEF-R162-01.** MUST distinguish structurally inspected from externally cut-qualified and current-authorized read-only output; no live same-store relocation, writable historical open or nearest target fallback from a failed exact selection.

**TEST-13E510E4552A2F57ABEF-R162-01 (NotRun; verifies REQ-13E510E4552A2F57ABEF-R162-01).** NotRun: Give a valid archive without authoritative expected cut and separately supply cursor with wrong extent footer. Neither is qualified for restore; no destination writer becomes active.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 166 — Architecture and owner boundary reconciliation

Reconciliation only. Preserve existing identifiers, the MSDS schema, selected profiles, source boundaries, proven facts and graph. No design grade, artifact publication, format assignment or runtime qualification follows.

Controlling design references: [76-d1c-backup-cut-and-publication.md](../implementation/76-d1c-backup-cut-and-publication.md) · [78-d1c-backup-state-and-receipts.md](../implementation/78-d1c-backup-state-and-receipts.md) · [92-d1c-provider-qualification-dossier.md](../implementation/92-d1c-provider-qualification-dossier.md).

**REQ-13E510E4552A2F57ABEF-R166-01.** A candidate archive inspection MUST distinguish missing trusted expected cut from verification failure, and an authorized historical result MUST remain read-only. No ordinary live reopen, reactivation or provider qualification follows from either.

**TEST-13E510E4552A2F57ABEF-R166-01 (NotRun; verifies REQ-13E510E4552A2F57ABEF-R166-01).** NotRun: Compare a detached well-formed archive and one with matching expected authorized historical cut; first is structural-only, second read-only, neither enables a writer.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
