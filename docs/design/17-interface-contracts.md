---
document_id: "SDB-DOC-7BBED93225A2A2C68AD0"
title: "Boundary interfaces and state machines"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/17-interface-contracts"
contract_level: 1
design_path: "docs/design/17-interface-contracts.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "3aadc796de1af088bcb004214aef9fb6448ea846ab11e792a796d29e3e3bdff7"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b6623dc5f61b3a69cf849821b0381dbe1b785fb2de32e55420c8938216c22f1a"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Boundary interfaces and state machines
**Status: draft API contract.** The signatures below are design notation, not Rust source or a stable ABI.

| Authority | Intended operations | Returned evidence / failure |
|---|---|---|
| Core | open(profile, options, required_capabilities), describe(), close(deadline) | actual capabilities, store/incarnation; unsupported or unsafe media |
| Resources | reserve(scope, unit, amount), charge(reservation, actual), release | auditable reservation; exhausted before allocation |
| Types / numeric | evaluate(op, typed_operands, context), compare(left, right, comparator) | value/flags; inexact, invalid, unsupported or exhausted |
| Codec | encode(version, value, budget), decode(version, item, budget) | canonical bytes/value; malformed vs unknown required tag |
| Catalog | bind(snapshot, object_ref), propose_change(expected_epoch, delta) | immutable description or staged delta; absent is permission-aware |
| Storage | read_at(object, range), stage(objects), durable_sync(batch), publish(expected_generation, candidate) | bytes/generation; corruption, I/O or unknown persistence |
| Transaction | begin(scope, isolation), read(predicate), stage(delta), savepoint(), commit(key, digest), resolve(receipt) | snapshot/outcome; conflict, denied or unknown |
| Query | bind(ast, snapshot, access), plan(ir, budgets), next(stream, credit) | typed plan/batches; authorization epoch checked |
| Security | authenticate(credential, context), authorize(principal, operation, resource, epoch) | scoped allow or deny; mutable evidence is explicit |
| Recovery | verify(root), replay(from, to), publish(recovered_generation) | new published epoch or fail-closed integrity error |
| Backup | capture(frontier), verify(manifest), restore(isolated_target, bound) | recoverable-set/result evidence only after verification |
| Distributed | propose(group, expected_epoch, mutation), read_at(frontier), describe_membership() | durable group position or explicitly unavailable |
| CDC/offline | subscribe(scoped_position), apply(scoped_operation_batch) | at-least-once position or per-operation disposition |

## Local commit timeline
1. **Open:** capture coherent snapshot and authorization/schema epochs. Reads include own staged writes. A durable commit is not possible before validation.
2. **Validating:** coordinate against read predicates and current committed versions. Validate tenant, policy, constraints and staged evidence. A failure returns definite abort.
3. **Recording:** append staged effects and marker. If sync outcome cannot be established, the caller can resolve it after recovery; do not claim abort.
4. **Durable:** marker and referenced records satisfy provider barrier. At this boundary the commit is irrevocable; callers need not be connected to finish it.
5. **Published:** change commit visibility and make outcome, audit and CDC discoverable. Recovery can redo publication from durable records exactly once in visible effect.
6. **Acknowledged:** network client receives receipt; this step never controls whether data committed.

Receipt includes scoped transaction ID, digest, durable frontier and profile; replay lookup must authenticate. Error payloads distinguish cancellation before/after decision, timeout, conflict and a missing/expired receipt. Unknown cannot be collapsed into a retry with a new identity.

## Draft on-disk registry plan
Reserve distinct magic for values vs segment/manifest/WAL/export frame types, a header version and required-vs-optional feature registry. Maintain canonical primitive tag assignments, maximum wire chunk per profile, byte order, unsigned minimal integer/length representation and authenticated framing as checked design vectors before format freeze. Reserve extension tag IDs; unknown required tags reject. Preserve file incarnations and independent logical IDs. Canonical equality bytes do not automatically define index key ordering. Unfixed magic/tag byte assignments and crypto-suite IDs are G0 work, and no draft file written against them should be considered store-compatible.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L21: literal candidate | Review context |
| Scope | L1: Boundary interfaces and state machines | Review section |
| Ownership | L21: literal candidate | Review context |
| Does not own | L1: Boundary interfaces and state machines | Review section |
| Requirements | L28: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L26: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L21: literal candidate | Review context |
| Interfaces | L1: Boundary interfaces and state machines | Review section |
| Behaviour | L22: literal candidate | Review context |
| Algorithms | L28: literal candidate | Review context |
| State management | L1: Boundary interfaces and state machines | Review section |
| Integration | L23: literal candidate | Review context |
| Concurrency | L21: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L31: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L21: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L28: literal candidate | Review context |
| Reliability | L22: literal candidate | Review context |
| Recovery | L23: literal candidate | Review context |
| Persistence | L21: literal candidate | Review context |
| Serialization | L31: literal candidate | Review context |
| Compatibility | L28: literal candidate | Review context |
| Extensibility | L24: literal candidate | Review context |
| Configuration | L22: literal candidate | Review context |
| Observability | L22: literal candidate | Review context |
| Interoperability | L1: Boundary interfaces and state machines | Review section |
| Compliance | L22: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L22: literal candidate | Review context |
| Design decisions | L28: literal candidate | Review context |
| Risks | L22: literal candidate | Review context |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–20, Boundary interfaces and state machines; L5: &#124; Authority &#124; Intended operations &#124; Returned evidence / failure &#124; | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
