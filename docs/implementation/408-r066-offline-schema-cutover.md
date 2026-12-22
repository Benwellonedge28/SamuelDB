---
document_id: "SDB-DOC-60F56DA05C74EBFEBB76"
title: "Offline outcomes across schema cutover"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/408-r066-offline-schema-cutover"
contract_level: 3
design_path: "docs/implementation/408-r066-offline-schema-cutover.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "0d341cf62a828f220b6d77793c9d6320d984e7107bcda08c6f77b9ed395828d7"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "92c0795063192ffd84d185bd62042cd353e6afa194e8d7e3aed7d3e3e51fea04"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Offline outcomes across schema cutover

**Revision 066 · design-only refinement.** Applies to bounded OFF1 reconnect and atomic groups within one destination authority. Refines [reconnect](201-offline-bounded-reconnect.md), [historical-schema settlement](390-r058-offline-settlement-contract.md), [migration compatibility](329-r049-schema-and-interchange-contract.md) and [conflict review](226-p082-offline-conflict-resolution.md). No new durability, automatic conversion or cross-region authority is implied.

## Split receipt lookup from new effect admission

The stable lookup tuple is destination authority and tenant, enrolled device incarnation, operation/group identity and its original canonical digest. Authenticate the current session and authorize **receipt lookup and receipt projection** before returning any observation. Resolve against the current authority's qualified terminal proof and original scope; do not reparse historical values to find the receipt, recheck old write authority as a substitute, or change its identity to the latest schema. The versioned lookup envelope carries immutable identifiers and digests independent of retired field codecs. An authorized terminal receipt can be projected using existing approved receipt fields without old row values. If projection is insufficient for the client to verify local settlement, do not fake a definitive result; keep the group pending. No current access returns an opaque refusal even when a receipt exists. No evidence or an expired proof window returns Unknown within authorized scope, not proof of no effect. A distinct approved receipt lookup policy may remain in force after write permission ends; it never grants data reads or creates a write.

| Verified observation for original identity | Action on authoritative effect | Local action |
|---|---|---|
| Accepted with matching original digest and complete scoped proof | Return existing projected proof, never restage | Settle whole group and prefix atomically if proof is sufficient |
| Definitive refusal/conflict or explicit no-effect fence closing the original identity | Do not retry the terminal identity; only independent authorized successor can have effects | Record exact disposition; preserve predecessor identity |
| Open, unknown, partial, unavailable or retention expired | No successor, no inferred refusal; resolve or await authoritative decision | Keep original bytes and provisional state; no prefix advance |
| Receipt lookup denied or digest disagrees | Do not disclose outcome; digest mismatch is distinct only after scoped authorization | No settlement or successor based on denial |

An authorized new effect on the original identity is possible only when the transaction authority can reserve that exact still-open identity with complete anti-duplication coverage and exclude any in-flight or committed decision. An absent receipt is not that reservation. Never reopen a closed identity. No-effect evidence used to authorize a successor must either already be terminal or close the exact predecessor before the successor can be admitted, with no in-flight writer able to commit after the fence.

## Fence cutover and define narrow compatibility

Freeze a decision tuple for a staged original group: destination incarnation, target catalog generation and referenced field/object IDs, authoritative mapping proof ID/version, type/comparator/key/default/constraint/dependency fingerprint, current policy generation and base/dependency witnesses. Group identity and original digest remain untouched; transformed effect digest binds the historical schema, mapping and exact target tuple. Only authority-published metadata/rename moves with unchanged semantics are eligible. Read a rename by stable IDs, not spelling. A dropped field, reused name with new FieldID, changed default or constraint, changed key/collation, unavailable historical decoder or missing policy proof blocks the original new effect. Never drop an unknown field, apply the latest default to a formerly explicit value, or reinterpret its historical codec. Additions affecting an omitted value or validation fail the unchanged-meaning check.

A retired stable FieldID remains nonreusable in its identity scope; record its retirement generation in the authoritative catalog evidence. Dependency coverage includes predicates, constraints, generated/default values and not just explicitly assigned fields. Cutover need not wait for disconnected devices that were never admitted.

Cutover and write terminal decision serialize through the same authoritative commit boundary, not via independent caches. Recheck the entire tuple and original identity reservation immediately before deciding; the migration publishes new descriptors, approved mapping and new generation together. Grant or policy change yields no new effect. A stale staged effect must be discarded. A fresh admission of the still-open original requires a proved compatible mapping and clean reservation; a semantic change requires review, verified closure/no effect for original, and a new linked identity and digest subject to current schema and policy. Never transfer the predecessor's Accepted dependency to the successor. Group receipt and accepted effects are atomic. Uncertain terminal prevents any second decision until original resolution.

## Conformance and handoff

- G7 commits, acknowledgement is lost; G8 drops a field and revokes write but leaves limited receipt permission. Exact G7 resolution succeeds without invoking the retired decoder or changing G8 state. Repeat without receipt permission: opaque refusal, local projection stays pending. Retained receipt evidence and historical payload retention are separate authorities.
- Stage under G7, publish G8 before terminal; original stage is fenced. With unchanged stable IDs and approved rename, a fresh still-open admission may stage once under G8. With the same spelling and a different ID, missing effect proof, or changed defaults, no implicit retry. A reviewed successor cannot commit while the original outcome is unknown.
- Race migration, original commit, no-effect fence and successor. Admit only a history where original applies before cutover **or** the closed no-effect predecessor permits a separately authorized successor. No old/new double application, split group receipt or advanced prefix on truncated proof.
- [Offline](../../crates/samueldb-sync/src/offline.contract.md), [reconciliation](../../crates/samueldb-sync/src/reconciliation.contract.md), [schema sync](../../crates/samueldb-sync/src/schema_sync.contract.md), [migration mapping](../../crates/samueldb-migration/src/mapping_plan.contract.md), [catalog transaction](../../crates/samueldb-catalog/src/transaction.contract.md), [commit](../../crates/samueldb-transaction/src/commit.contract.md), [retry](../../crates/samueldb-transaction/src/retry.contract.md) and [reconnect fault tests](../../tests/fault/offline_reconnect_disposition.contract.md) divide these obligations. These specify acceptance, not implemented behavior.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L16: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | L20: literal candidate | Review context |
| Data model | L1: Offline outcomes across schema cutover | Review section |
| Interfaces | L26: Conformance and handoff | Review section |
| Behaviour | L20: literal candidate | Review context |
| Integration | L26: Conformance and handoff | Review section |
| Concurrency | L18: Fence cutover and define narrow compatibility | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L16: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | L29: literal candidate | Review context |
| Serialization | L20: literal candidate | Review context |
| Compatibility | L18: Fence cutover and define narrow compatibility | Review section |
| Observability | L7: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L7: literal candidate | Review context |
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
