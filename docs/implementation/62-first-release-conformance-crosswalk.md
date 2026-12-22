---
document_id: "SDB-DOC-8924C9DC9CB6B23969BB"
title: "First durable release crosswalk and review checklist"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/62-first-release-conformance-crosswalk"
contract_level: 3
design_path: "docs/implementation/62-first-release-conformance-crosswalk.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8924C9DC9CB6B23969BB-R166-01"]
test_ids: ["TEST-8924C9DC9CB6B23969BB-R166-01"]
referenced_requirement_ids: ["F04","F05","F08","F09","F11","F19","F61","F64"]
prior_document_sha256: "f9c2d4cad14185c5a8e43c818d6cd49cc06bcb47a63960c9d2b8c463a79ec9cc"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "10f248f792511d03f41fbf54d1ee2e42d306beb62683bdc3412a9133984e64bc"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-8924C9DC9CB6B23969BB-R166-01","test":"TEST-8924C9DC9CB6B23969BB-R166-01","status":"NotRun"}]
---

# First durable release crosswalk and review checklist
**Design reconciliation for Revision 011.** Original master clauses stay mapped in [the 57-section audit](MASTER-DESIGN-TRACE.md); feature and file companion counts remain unchanged. The controlling decisions here narrow the first release without deleting or weakening other documented future profiles.

| Review seam | Source owners / candidate closure | Acceptance evidence |
|---|---|---|
| Local commit versus request admission | [F04](features/F04.md), [F11](features/F11.md), [M14 abort evidence](master-subdesigns/M14-durable-abort-evidence.md) → [Rev011 terminal registry](56-terminal-outcome-and-wal-decision-format.md) | R11-03/04/05: exact receipts and unknown vs proven result are distinguishable. |
| Format capability and WAL interpretation | [F1 store](03-native-storage-protocol.md), [legacy format registry](20-format-and-wire-registries.md) → [Rev011 candidate WAL flag](56-terminal-outcome-and-wal-decision-format.md) | R11-08/13: wrong required version refuses before writing and never ignores ambiguous bytes. |
| Checkpoint durability and owner/ready | [F09](features/F09.md), [F11](features/F11.md), [F19](features/F19.md) → [readiness and recovery state](57-restart-checkpoint-and-durability-evidence.md) | R11-01/07/08/09/10: qualify host, verified continuity and bounded pins, no silent rollback. |
| Exact data semantic closure | [F05–F08 index](features/README.md), [F61](features/F61.md), [F64](features/F64.md) → [end-to-end exactness](58-exact-values-and-exit-boundaries.md) | R11-02/14: values/types/specified scale and scoped receipt coverage survive or return typed failure. |
| Candidate host/profile vs protected deployment | [Safe Rust](52-safe-rust-and-contract-governance.md), [security](09-security-and-crypto-profile.md) → [R11 release dossier](61-release-readiness-and-open-provider-gates.md) | R11-01/11/12: refuse if unqualified; no production claim from synthetic results. |
| Ticket sequencing | [R11 slices and companion references](60-implementation-sequence-and-responsibility.md) | Treat prerequisites as gates; no placeholders for unsupported modes. |
 
Review first: [controlling baseline](55-g2-implementation-baseline.md), then candidate byte/decision rules, then [fixture matrix](59-durable-release-fixture-matrix.md). Explicitly check whether every qualified artifact records candidate format version, comparability and scope, whether every typed failure has safe retry guidance, whether cancellation reports unknown rather than fabricated abort, and whether backup/restore preserves covered receipts without bypassing current permissions. If any is missing in future code, block the corresponding release claim. Resolution for an install/provider failure is qualified input or honor Unsupported, not a default that reduces guarantees.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L13: literal candidate | Review context |
| Interfaces | L13: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L13: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | L13: literal candidate | Review context |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L13: literal candidate | Review context |
| Observability | L2: literal candidate | Review context |
| Testing | L13: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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

Documentary clarification only; no new target, dependency, format or qualification. Preserve historical release crosswalk and separately chart current cells: G1-V typed/volatile, D1C-ID1 durable candidate with allocation continuity, archive-id1 exact read-only B/H. Later protected and remote cells remain held. An absent target or fixture does not shift requirements to a neighbor; distinguish design-only, independent golden and actually observed provider gates.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md) · [75-d1c-implementation-gates.md](75-d1c-implementation-gates.md) · [95-d1c-h1-exact-target-restore.md](95-d1c-h1-exact-target-restore.md) · [92-d1c-provider-qualification-dossier.md](92-d1c-provider-qualification-dossier.md).

**REQ-8924C9DC9CB6B23969BB-R166-01.** MUST bind crosswalk claims to exact intended profile/target and evidence type; no inherited qualification from a different candidate.

**TEST-8924C9DC9CB6B23969BB-R166-01 (NotRun; verifies REQ-8924C9DC9CB6B23969BB-R166-01).** Proposed NotRun: reference mode2 conformance vector passes and archive-id1 exact witness lacks allocation history; mode3 archive remains blocked.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
