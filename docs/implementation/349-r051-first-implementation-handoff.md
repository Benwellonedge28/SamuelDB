---
document_id: "SDB-DOC-B7ED5212E4E02DBAA025"
title: "First implementation handoff: one G1-V vertical slice"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/349-r051-first-implementation-handoff"
contract_level: 3
design_path: "docs/implementation/349-r051-first-implementation-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F01","F08","F12","F14","F56"]
prior_document_sha256: "4ba1e6af33ca23f26e7efb4c228214f85481cddd18264681d6b28849079fb9ef"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "477885c149fd901ea95996cc5f2c67fd15a04c0b5ab399298ddf5f82dc49f7f8"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# First implementation handoff: one G1-V vertical slice

**Revision 052:** [Scoped design refinement](355-r052-durable-implementation-handoff.md); applies only to the named first profiles.

**Revision 051 candidate · F01–F08/F12/F14/F56.** This makes the first slice assignable without opening later scope. [G1-V API](85-g1v-embedded-api-and-snapshots.md), [errors and reservations](87-g1v-resources-errors-and-cv1.md), and [acceptance](88-g1v-acceptance-and-release-order.md) remain normative for wire/encoding and operation names. No Rust source or workspace manifest accompanies this handoff.

| Order | Existing source seams | Demonstrable output before integrating |
|---|---|---|
| Foundation | [error code](../../crates/samueldb-error/src/error_code.contract.md) and [context](../../crates/samueldb-error/src/error_context.contract.md); [budget](../../crates/samueldb-resource/src/budget.contract.md) and [accounting](../../crates/samueldb-resource/src/accounting.contract.md) | Stable typed refusal independent of diagnostic text. Parent+child reservation charges both atomically; refund is idempotent and cannot refund retained roots before final pin release. |
| Capability entry | [database ID](../../crates/samueldb-core/src/database_id.contract.md), [capability](../../crates/samueldb-core/src/capability.contract.md), [provider](../../crates/samueldb-registry/src/provider.contract.md), [registry](../../crates/samueldb-registry/src/registry.contract.md) | Exact in-process profile negotiation; selected provider never mints Ready or durability; stale incarnation token cannot bind. |
| Value and encoding | [type ID](../../crates/samueldb-types/src/type_id.contract.md), [descriptor](../../crates/samueldb-types/src/type_descriptor.contract.md), [value](../../crates/samueldb-types/src/value.contract.md), [numeric](86-g1v-exact-numeric-kernels.md), [codec](../../crates/samueldb-encoding/src/canonical.contract.md) | First scalar-only/descriptor-bound row set, exact div/rem, normalized decimal/rational, canonical golden bytes, typed decoding failures. Neither full composites nor arbitrary type registration are claimed. |
| Engine integration | [core database](../../crates/samueldb-core/src/database.contract.md), [memory provider](../../crates/samueldb-storage-memory/src/engine.contract.md), [transaction state](../../crates/samueldb-transaction/src/state.contract.md), [MVCC visibility](../../crates/samueldb-mvcc/src/visibility.contract.md) | One writer, coherent root/cut, immutable reader pins, visible effects only after root publication and deterministic scoped cursors. |

## R060: controlling file contracts for the first slice

The amended companions specify the interfaces and fixtures for the first G1-V candidate directly. Where older generic wording mixes durable and volatile operation, the revised narrowly scoped G1-V companion controls; D1C and network paths are unaffected and remain separate. Implement only the required vertical slice. No package count or depth-audit status was changed to imply feature closure.

- Entry and transaction: [core/src/database](../../crates/samueldb-core/src/database.contract.md) · [transaction/src/transaction](../../crates/samueldb-transaction/src/transaction.contract.md) · [transaction/src/state](../../crates/samueldb-transaction/src/state.contract.md) · [transaction/src/commit](../../crates/samueldb-transaction/src/commit.contract.md)
- Memory and grants: [storage-memory/src/engine](../../crates/samueldb-storage-memory/src/engine.contract.md) · [storage-memory/src/store](../../crates/samueldb-storage-memory/src/store.contract.md) · [storage-memory/src/snapshot](../../crates/samueldb-storage-memory/src/snapshot.contract.md) · [resource/src/admission](../../crates/samueldb-resource/src/admission.contract.md) · [resource/src/reservation](../../crates/samueldb-resource/src/reservation.contract.md)
- Exact values and decode: [types/src/value](../../crates/samueldb-types/src/value.contract.md) · [types/src/record](../../crates/samueldb-types/src/record.contract.md) · [numeric/src/bigint](../../crates/samueldb-numeric/src/bigint.contract.md) · [numeric/src/bigdecimal](../../crates/samueldb-numeric/src/bigdecimal.contract.md) · [numeric/src/bigrational](../../crates/samueldb-numeric/src/bigrational.contract.md) · [numeric/src/conversion](../../crates/samueldb-numeric/src/conversion.contract.md) · [encoding/src/numeric_encoding](../../crates/samueldb-encoding/src/numeric_encoding.contract.md) · [encoding/src/decoder](../../crates/samueldb-encoding/src/decoder.contract.md)
- Explicitly out of profile: [network client](../../crates/samueldb-client/src/client.contract.md), SQL/SDL and durable operation. Planned independent integration paths: [lifecycle](../../tests/integration/database_lifecycle.contract.md), [atomicity](../../tests/integration/transaction_atomicity.contract.md).

## Required handoff envelope

One test scenario binds admission policy, expected incarnation/phase, exact input/expected observations, and injected failure boundary. Proposed port implementations must translate error, charge and publication evidence at every boundary, not just return an untyped false. Reserve all next-root memory and metadata before entering the publication step. A reader acquires root+catalog+frontier together, and an old pin continues charging retained memory even after a new root is published. Failed root staging cannot mutate visible state or advance counters. A lost volatile process discards results and never issues a historical retry guarantee.

## Stop condition

A first integration must demonstrate explicit volatile opening, durable-open refusal without selecting memory fallback, independent codec/golden parity for wide integers and exact decimal/rational, scope-safe cursor failure, cancel-before/after-publication distinctions, and clean last-pin release. Store test fixtures under existing sibling contracts; do not scaffold empty files beyond needed activations. Unlocking D1/D1C requires separate persistence and crash-evidence reviews; G1-V neither tests nor clears them. The broader master Phase 0/1 inventory remains a plan rather than a release claim.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L29: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L25: literal candidate | Review context |
| Requirements | L16: literal candidate | Review context |
| Invariants | L25: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L20: literal candidate | Review context |
| Interfaces | L1: First implementation handoff: one G1-V vertical slice | Review section |
| Behaviour | L25: literal candidate | Review context |
| Integration | L1: First implementation handoff: one G1-V vertical slice | Review section |
| Concurrency | L19: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: literal candidate | Review context |
| Security | L29: literal candidate | Review context |
| Errors | L25: literal candidate | Review context |
| Recovery | L25: literal candidate | Review context |
| Serialization | L20: literal candidate | Review context |
| Compatibility | L21: literal candidate | Review context |
| Observability | L25: literal candidate | Review context |
| Testing | L25: literal candidate | Review context |
| Acceptance criteria | L25: literal candidate | Review context |
| Traceability | L25: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–14, First implementation handoff: one G1-V vertical slice; L8: &#124; Order &#124; Existing source seams &#124; Demonstrable output before integrating &#124; | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
