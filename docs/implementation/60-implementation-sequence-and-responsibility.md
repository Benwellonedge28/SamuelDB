---
document_id: "SDB-DOC-1490088A420843CA86AE"
title: "Ordered work slices for the first SamuelDB release"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/60-implementation-sequence-and-responsibility"
contract_level: 3
design_path: "docs/implementation/60-implementation-sequence-and-responsibility.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F01","F02","F03","F04","F05","F08","F09","F10","F11","F12","F16","F17","F19","F20","F61","F64"]
prior_document_sha256: "007542a5e667104b97d8bf038a9a25f1d80f291fa92d9f1221bbfb2a0a5ffc0d"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "717cb64659104d6ac15a5751bcaad44b52cbdd1697ede791ca99c2d7838e1c7c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Ordered work slices for the first SamuelDB release

**Revision 018:** [G1-V](85-g1v-embedded-api-and-snapshots.md) narrows W1 to a synthetic typed in-process implementation; the [acceptance sequence](88-g1v-acceptance-and-release-order.md) does not qualify durable storage.

**Revision 013 follow-on:** [D1C tickets C01–C06](75-d1c-implementation-gates.md) refine the embedded typed portion of these slices and introduce no source paths or public capability promises.
**Planning only.** These tickets reuse planned Rust paths and their sibling contracts. No source scaffolding, GitHub writes or compile claims. Complete one vertical slice with negative tests before advertising its capability. Every addition or rename still requires its sibling contract and Safe Rust audit.

| Slice | Existing feature / contract starts | Smallest observable deliverable / stop condition |
|---|---|---|
| R11-W1: exact reference core | F01/F02/F03/F05–F08; [DB open](../../crates/samueldb-core/src/database.contract.md), [BigDecimal](../../crates/samueldb-numeric/src/bigdecimal.contract.md), [BigRational](../../crates/samueldb-numeric/src/bigrational.contract.md), [codec validation](../../crates/samueldb-encoding/src/validation.contract.md) | Typed volatile store, budgeted exact values and distinct required-capability refusal. Pass R11-01 and G1 numeric golden/oracle; never claim physical durability for memory. |
| R11-W2: local physical state | F09/F10/F11; [WAL records](../../crates/samueldb-wal/src/record.contract.md), [WAL validation](../../crates/samueldb-wal/src/validation.contract.md), [recovery validator](../../crates/samueldb-recovery/src/validation.contract.md) | F1 fixture implementation, qualified single-writer directory/manifest, contiguous required chain and guarded restart. Add the candidate abort feature bit only when documented readers/tests are in scope. R11-07/08/13. |
| R11-W3: authority and idempotency | F04/F11–F16; [commit](../../crates/samueldb-transaction/src/commit.contract.md), [MVCC visibility](../../crates/samueldb-mvcc/src/visibility.contract.md), [catalog](../../crates/samueldb-catalog/src/catalog.contract.md) | Exact scoped commit/apply and known vs unknown outcomes, constraints and pinned history. Snapshot and serializable distinction plus stale policy. R11-03/04/05/06/11. No responder claims outcome from transport status alone. |
| R11-W4: reference query and open flow | F17/F20; [lifecycle integration](../../tests/integration/database_lifecycle.contract.md), [numeric round trip](../../tests/integration/numeric_roundtrip.contract.md), [transaction atomicity](../../tests/integration/transaction_atomicity.contract.md) | Fresh embedded synthetic store through typed API, simple canonical relations/KV and exact read results. Build unsupported query forms fail-closed. R11-02/06/14. |
| R11-W5: recovery, checkpoint and portable exit | F12/F19 with later F61/F64 separately qualified; [checkpoint](../../crates/samueldb-checkpoint/src/checkpoint.contract.md), [backup restore](../../crates/samueldb-backup/src/restore.contract.md), [restart fixture](../../tests/integration/crash_recovery.contract.md) | Pinned checkpoint+WAL chain, isolated restore to a named point with receipts and fresh identity. Exact portable logical verification on synthetic data where AP1 features actually pass. R11-07/08/09/10. No release claim from archive integrity alone. |
| R11-W6: G2 reproducible qualification | [Safe Rust policy](52-safe-rust-and-contract-governance.md), [file pairs](RUST-CONTRACT-INDEX.md), [dossier](61-release-readiness-and-open-provider-gates.md) | Independent source/delivery profile evidence for all required phases, documented host assumptions, negative tests, qualified media proof or explicit Unsupported. G3 safety requirements independent; no Vimbai production reliance. |

## Work order and feature switches
W1 is independently usable, W2 owns provider promises and mechanical log scans; W3 consumes W2 authority without moving decision into provider. W4 consumes W1/W3, without taking responsibility for durable publish. W5 starts designing concurrently but must not qualify until W2/W3 recovery evidence exists. W6 marks enabled per tested target and mode. Any unavailable lock, exact numeric path, safe dependency or required WAL feature blocks that profile rather than encouraging bypass. Fast profile experiments should use synthetic fixture namespaces, not silently degrade requested settings. Keep optional registry features uniformly removed from advertised requirements unless a reviewed candidate qualifies.
 
## Per-slice handoff record
Trail includes ticket ID, feature/companion paths, accepted decisions and divergences, pinned fixture SHA-256, source revision, run target/profile, code review authority, result and fallback, actual compiled/qualified evidence and remaining approvals. State any design-only status plainly. No “green” claim when no test executed; documentary checks verify path/invariant trace only.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L18: literal candidate | Review context |
| Ownership | L18: literal candidate | Review context |
| Does not own | L18: literal candidate | Review context |
| Requirements | L18: literal candidate | Review context |
| Invariants | L18: literal candidate | Review context |
| Dependencies | L18: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L20: Per-slice handoff record | Review section |
| Behaviour | L1: Ordered work slices for the first SamuelDB release | Review section |
| Integration | L20: Per-slice handoff record | Review section |
| Concurrency | L18: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L6: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L18: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L18: literal candidate | Review context |
| Observability | L18: literal candidate | Review context |
| Testing | L18: literal candidate | Review context |
| Acceptance criteria | L18: literal candidate | Review context |
| Traceability | L17: Work order and feature switches | Review section |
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
