---
document_id: "SDB-DOC-C9A1817C759A8F89745B"
title: "Compatibility and conformance job handoffs"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/CONFORMANCE-HANDOFFS"
contract_level: 1
design_path: "docs/ci-cd/CONFORMANCE-HANDOFFS.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "f945d109bdcd87cb19a810bcf27033691ebdfdb3027db5e60854fa82b84e7ce5"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a3e18c4cc4a9d5c603efd09b04f1e05fc6c9118c8765aa6197a808897570080b"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Compatibility and conformance job handoffs

**Revision 138 · design only · NotRun.** Logical responsibilities, not installed job identifiers. See the [job graph and separation rules](JOB-GRAPH.md) before assigning jobs or reusable workflows.

## HANDOFF-CFM-001

[Control CFM-001](CONFORMANCE.md#cfm-001) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-001). **NotRun.**

- **Logical owner:** `compatibility-plan`.
- **Authoritative input:** Release owner supplies immutable baseline/candidate admission records and their promised direction matrix.
- **Decision and output:** Verify each profile, target and codec generation before selecting a directional fixture; emit scoped comparison plan keyed to exact admission references.
- **Stop and custody:** Rows with absent baseline authority remain Unqualified; do not substitute candidate artifacts or allocate a run for that cell.

## HANDOFF-CFM-002

[Control CFM-002](CONFORMANCE.md#cfm-002) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-002). **NotRun.**

- **Logical owner:** `case-review`.
- **Authoritative input:** Fixture owner supplies pre-observation expected artifact, digest and separately identified oracle provenance.
- **Decision and output:** Verify expected digest and independence first; register immutable oracle references for comparison jobs only after both checks.
- **Stop and custody:** Quarantine unproven expectation from downstream comparison; fixture custodian retains original and records rejected replacement.

## HANDOFF-CFM-003

[Control CFM-003](CONFORMANCE.md#cfm-003) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-003). **NotRun.**

- **Logical owner:** `compatibility-check`.
- **Authoritative input:** Accepted first-scalar plan and immutable exact-value golden come from compatibility-plan and fixture owner.
- **Decision and output:** Confirm scalar role, capture raw result and typed/EOF observations separately, then attach independent expected-vs-observed comparison.
- **Stop and custody:** A byte or tagged identity mismatch stops only that claimed cell; candidate output stays evidence, not a new golden.

## HANDOFF-CFM-004

[Control CFM-004](CONFORMANCE.md#cfm-004) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-004). **NotRun.**

- **Logical owner:** `compatibility-check`.
- **Authoritative input:** Fixture curator supplies independently changed canonicality control and owner supplies admitted inspection scope.
- **Decision and output:** Verify scope before inspecting artifact; compare refusal and zero retained typed output, emitting sanitized ordinal and digest references.
- **Stop and custody:** Stop on absent scope or missing typed refusal; restricted input remains with authorized custodian and is not copied to general logs.

## HANDOFF-CFM-005

[Control CFM-005](CONFORMANCE.md#cfm-005) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-005). **NotRun.**

- **Logical owner:** `compatibility-check`.
- **Authoritative input:** Format fixture owner provides structural oracle; separate protected authority provides profile-specific evidence when claimed.
- **Decision and output:** Report structural judgment independently, then require protected-owner provenance before posting any protected claim.
- **Stop and custody:** CRC alone never opens an authenticated path; protected evidence stays under its owner's custody.

## HANDOFF-CFM-006

[Control CFM-006](CONFORMANCE.md#cfm-006) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-006). **NotRun.**

- **Logical owner:** `compatibility-check`.
- **Authoritative input:** Bootstrap owner supplies immutable Store.meta fixture and binding to qualified store, mode and cut.
- **Decision and output:** Check bootstrap evidence before confirming decoder selection and record whether the object remained structural-only.
- **Stop and custody:** No typed decode, alternate mode dispatch or recovery authority on missing/detached proof; bootstrap custodian retains inputs.

## HANDOFF-CFM-007

[Control CFM-007](CONFORMANCE.md#cfm-007) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-007). **NotRun.**

- **Logical owner:** `migration-review`.
- **Authoritative input:** Schema owner supplies old consumer obligations, stable field IDs, scoped alias evidence and pinned generations.
- **Decision and output:** Compare bindings and ordered projections at preflight, then report qualified obligation separately from any observed commit.
- **Stop and custody:** Unknown or mismatched alias remains unqualified; no descriptor or catalog publish by the job.

## HANDOFF-CFM-008

[Control CFM-008](CONFORMANCE.md#cfm-008) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-008). **NotRun.**

- **Logical owner:** `compatibility-check`.
- **Authoritative input:** Old profile owner supplies baseline-specific envelope and mutation custodian provides scoped terminal identity/evidence.
- **Decision and output:** Validate older edition and scope before examining request dispatch and compare original outcome identity with retained effect counts.
- **Stop and custody:** Unsupported edition or missing original receipt stops parity; custodian keeps receipt material and emits sanitized references only.

## HANDOFF-CFM-009

[Control CFM-009](CONFORMANCE.md#cfm-009) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-009). **NotRun.**

- **Logical owner:** `compatibility-check`.
- **Authoritative input:** Format owner supplies producer/consumer edition commitments and explicit opaque-carriage scope, if any.
- **Decision and output:** Classify direction before comparing semantic handling or original opaque preservation; emit independent verdicts for each.
- **Stop and custody:** Unknown required scope refuses semantic read; do not treat opaque copy as an interpretation, and restrict original-byte custody.

## HANDOFF-CFM-010

[Control CFM-010](CONFORMANCE.md#cfm-010) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-010). **NotRun.**

- **Logical owner:** `compatibility-check`.
- **Authoritative input:** Provider/codec owners supply admitted carrier identities and fixture owner supplies independent exact typed oracle.
- **Decision and output:** Normalize only according to declared role, compare tag, exact value and status, and compare carrier bytes only where promised.
- **Stop and custody:** Do not auto-coerce or round to convert a mismatch to pass; preserve separate provenance and byte evidence.

## HANDOFF-CFM-011

[Control CFM-011](CONFORMANCE.md#cfm-011) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-011). **NotRun.**

- **Logical owner:** `compatibility-check`.
- **Authoritative input:** Scope owner supplies admitted/denied envelopes and comparison fixture curator supplies protected validation controls.
- **Decision and output:** Inspect only after relevant scope/grant, observe resource/validation order, then bind sanitized refusal and protected-work counter evidence.
- **Stop and custody:** Stop if scope proof or observation is missing; raw protected bytes and existence hints stay outside CI artifacts.

## HANDOFF-CFM-012

[Control CFM-012](CONFORMANCE.md#cfm-012) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-012). **NotRun.**

- **Logical owner:** `migration-review`.
- **Authoritative input:** Migration owner supplies staged target identity, source cut, typed mappings and expected fenced generation.
- **Decision and output:** Verify shadow and retained terminal evidence, then report owner cutover eligibility and any separately observed CAS result.
- **Stop and custody:** Absent or stale proof blocks activation claim; shadow remains owner's non-authoritative resource and this job cannot publish.

## HANDOFF-CFM-013

[Control CFM-013](CONFORMANCE.md#cfm-013) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-013). **NotRun.**

- **Logical owner:** `migration-review`.
- **Authoritative input:** Rollback owner supplies old/candidate proof, exact old interpretation and fenced post-cut receipt inventory.
- **Decision and output:** Check mapping of every acknowledged scoped mutation, then emit bounded representability and receipt-preservation judgment.
- **Stop and custody:** Any inexact or missing mapping blocks rollback eligibility; hold witness with owner, no writer activation or catalog rewind.

## HANDOFF-CFM-014

[Control CFM-014](CONFORMANCE.md#cfm-014) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-014). **NotRun.**

- **Logical owner:** `migration-review`.
- **Authoritative input:** Mutation authority supplies post-cut acknowledgments and backup owner supplies pre-cut snapshot/cut references.
- **Decision and output:** Reconcile acknowledgment inventory to the fenced witness and compare exact reconstruction before reporting retention completeness.
- **Stop and custody:** Missing post-cut event blocks rollback even with matching old checksum; private acknowledged effect evidence remains with owner.

## HANDOFF-CFM-015

[Control CFM-015](CONFORMANCE.md#cfm-015) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-015). **NotRun.**

- **Logical owner:** `compatibility-check`.
- **Authoritative input:** Scientific profile owner supplies admitted carrier role and exact lineage fixture; archive owner supplies content proofs.
- **Decision and output:** Validate role and mandatory provenance separately from opaque bytes, recording ordering, typing and absence of execution claims.
- **Stop and custody:** Unqualified role or missing lineage blocks typed verdict without dispatching device/simulator execution; archive custodian retains originals.

## HANDOFF-CFM-016

[Control CFM-016](CONFORMANCE.md#cfm-016) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-016). **NotRun.**

- **Logical owner:** `compatibility-check`.
- **Authoritative input:** Language edition owner supplies admitted grammar/semantics, catalog authority supplies pinned type/descriptor context.
- **Decision and output:** Confirm edition and full-input interpretation before comparing ordered result and dispatch observations across baselines.
- **Stop and custody:** Unsupported syntax or incomplete EOF cannot qualify via a parsed prefix; retain only sanitized operations/results in common evidence.

## HANDOFF-CFM-017

[Control CFM-017](CONFORMANCE.md#cfm-017) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-017). **NotRun.**

- **Logical owner:** `compatibility-check`.
- **Authoritative input:** Target qualification owners supply fingerprints and fixture owner provides immutable shared expectations.
- **Decision and output:** Match targets to named scope before comparing exact bytes, value order and refusals; emit per-target verdicts including skipped or unsupported.
- **Stop and custody:** Undeclared or skipped target blocks that portability scope; results do not stand in for durability or unrelated qualification.

## HANDOFF-CFM-018

[Control CFM-018](CONFORMANCE.md#cfm-018) · [Acceptance case](CONFORMANCE-CASES.md#case-cfm-018). **NotRun.**

- **Logical owner:** `case-review`.
- **Authoritative input:** Comparison/review jobs supply scoped baseline, input/oracle and observed digests, run outcome and independent reviewer record.
- **Decision and output:** Verify all evidence bindings and separation of duties before mapping each verdict to its explicit release gate.
- **Stop and custody:** Missing provenance, run or reviewer keeps evidence incomplete/NotRun as applicable; release custody remains with authorized owner.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L37: literal candidate | Review context |
| Scope | L11: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L48: literal candidate | Review context |
| Requirements | L84: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L48: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L28: literal candidate | Review context |
| Interfaces | L1: Compatibility and conformance job handoffs | Review section |
| Behaviour | L11: literal candidate | Review context |
| Algorithms | L38: literal candidate | Review context |
| State management | L66: literal candidate | Review context |
| Integration | L1: Compatibility and conformance job handoffs | Review section |
| Concurrency | L120: literal candidate | Review context |
| Scalability | L119: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L137: literal candidate | Review context |
| Resource safety | L101: literal candidate | Review context |
| Security | L37: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L38: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L57: literal candidate | Review context |
| Persistence | L65: literal candidate | Review context |
| Serialization | L11: literal candidate | Review context |
| Compatibility | L1: Compatibility and conformance job handoffs | Review section |
| Extensibility | L91: literal candidate | Review context |
| Configuration | L11: literal candidate | Review context |
| Observability | L30: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L7: literal candidate | Review context |
| Implementation plan | L1: Compatibility and conformance job handoffs | Review section |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L30: literal candidate | Review context |
| Design decisions | L11: literal candidate | Review context |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L7: literal candidate | Review context |
| References | L7: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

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
