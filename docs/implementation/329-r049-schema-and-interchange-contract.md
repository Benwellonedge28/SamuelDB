---
document_id: "SDB-DOC-AB664F76916A5AF09DA2"
title: "Qualified legacy schema and mutation-interface compatibility"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/329-r049-schema-and-interchange-contract"
contract_level: 3
design_path: "docs/implementation/329-r049-schema-and-interchange-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F14","F25","F27","F54","F56","F61","F81"]
prior_document_sha256: "1dfeffa0bd6f8284f8c9ee00fba9d99cfff26e73fff2397757b4a8ad228203b8"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a877b49148ed4b5d83c22210722f31bb24965b2d59e4c852dd6c2c00b19e03a1"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Qualified legacy schema and mutation-interface compatibility

**Revision 066:** [OFF1 cutover](408-r066-offline-schema-cutover.md) qualifies separately the compatibility of new effects and visibility of prior decisions.

**Revision 049 candidate · F14/F25/F27/F54/F56/F61/F81.** Refines [schema migration](260-p060-sdl-schema-migration-dsl.md), [catalog semantics](features/F14.md), [machine output](295-p067-cli-machine-output.md), and [exact envelope decisions](310-client-stream-and-telemetry-reconciliation.md).

## Name-based and ID-based consumers

A migration approval includes a pinned compatibility obligation per qualified consumer: profile/dialect edition, namespace, exact legacy symbol bytes or stable-ID lookup mode, required target ID, field type/nullability, and ordered projection schema. Resolve obligations from one staged catalog generation before authority publication. Distinguish WireShapePreserved, ExplicitMigrationRequired and Unknown. Only the first is a compatibility claim. A registered name-based consumer must resolve to the same ID and shape, e.g. via an explicit qualified alias in the same activated generation; a spelling match against a different ID fails. A stable-ID client may continue only with its declared shape and current authorization. Prevent new ambiguity from conflicting aliases at the same catalog CAS. An unknown consumer is not automatically compatible. Fixture total→amount keeps ID 12; without alias the registered name-based reader fails, with alias to 12 passes, alias to 27 fails.

## Mutation compatibility is more than a parser test

A public machine/API profile pins commands, required and optional response members, exact codec, terminal statuses, retry meaning and negotiated dispatch point. Exact profile admission occurs before dispatch; unsupported versions do not fall back. For a retained older profile use its existing qualified encoder and status map, not the newest schema with a legacy version label. The compatibility matrix witnesses both successful reads and mutations whose acknowledgement is lost. Refuse a release from claiming parity on successful parse alone. Fixture: dual-version CLI serving v1 returns only its v1 envelope and exit 6 with scoped receipt lookup after lost reply, never retry with a new ID. v2-only request at a v1 endpoint reaches no mutation. Storage format compatibility is independently gated.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L9: literal candidate | Review context |
| Does not own | L13: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L1: Qualified legacy schema and mutation-interface compatibility | Review section |
| Interfaces | L1: Qualified legacy schema and mutation-interface compatibility | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L9: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L9: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | L13: literal candidate | Review context |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L1: Qualified legacy schema and mutation-interface compatibility | Review section |
| Observability | L13: literal candidate | Review context |
| Testing | L11: Mutation compatibility is more than a parser test | Review section |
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
