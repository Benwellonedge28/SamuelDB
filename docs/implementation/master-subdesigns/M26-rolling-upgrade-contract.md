---
document_id: "SDB-DOC-723D39972C4FF23BDA6E"
title: "M26: Rolling upgrade, version admission and rollback"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M26-rolling-upgrade-contract"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M26-rolling-upgrade-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-723D39972C4FF23BDA6E-0021C35443"]
referenced_requirement_ids: ["F27"]
prior_document_sha256: "e70f17b01034f9a0173341fe1385886c35634abb686fe50366b3505ac6fc6f2f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9953894bd1317aecff000630ac0100ce92be4418d7e0b487734a0647526156b7"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-723D39972C4FF23BDA6E-0021C35443"]}}
---

# M26: Rolling upgrade, version admission and rollback

**Revision 047:** [Scoped design refinement](../317-r047-query-wire-evolution.md); this takes precedence for its named first profiles only.

**Proposed design; compatibility claims qualified per profile.** Preserve [compatibility gates](../18-conformance-and-implementation-order.md), [migration](../features/F27.md) and [upgrades baseline](../../operations/UPGRADES.md). Reuse release/cluster/migration/provider authorities; Safe Rust only.

## Inputs and states
UpgradePlan names source/target artifact, store/format, schema, consensus and key profiles, supported mixed-version matrix for drivers/peers/extensions/backup readers, target quorum/order, preserved feature floor, required checkpoint and measured restore/rollback capacity. States Planned → PreflightValidated → Staged → Rolling/BaselineMaintained → CutoverQualified → Enabled or Paused/Rejected. Terminal exceptions distinguish Reversible, IrreversibleWithinPlan, OutcomeUnknown and RecoveryRequired.

## Flow
Inspect all live/warm readers, writers and backups; validate exact encoding/semantic parity, grant and signed artifacts, dry-run schema migration against protected copy and verify key/restore coverage. Upgrade one eligible node or failure domain within authorized quorum budget, rejoin as qualified member and verify current term, applied/rollback frontier and identical results before next. Jointly supported wire/storage feature floor remains active throughout mixed operation. Reject a mixed-version state lacking verified interoperability; use explicitly authorized maintenance/downtime instead. Activate new features/irreversible file format only after old writers fenced, backup and reader compatibility checked, and separate decision and migration proof. Rollback before cutover reinstates compatible profile with verified state; afterward use approved reverse mapping/replay or fresh restored staged environment that accounts for newer writes, never silently discard them.

## Acceptance
Upgrade mixed driver/peer/extension fixture, prove lowest admissible profile persists, and reject unsupported mandatory capabilities. Crash while upgrading a voter and verify minimum quorum remains protected; no assumption of uninterrupted operation without qualification. Attempt format activation while old writer remains and refuse. Restore retained older backup under tested reader/custody or flag incompatibility; test rollback after new writes with safe replay or explicit irreversible stop.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L5: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L11: literal candidate | Review context |
| Requirements | L8: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L8: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L11: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L7: Inputs and states | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L14: literal candidate | Review context |
| Scalability | L11: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L11: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L11: literal candidate | Review context |
| Reliability | L11: literal candidate | Review context |
| Recovery | L1: M26: Rolling upgrade, version admission and rollback | Review section |
| Persistence | L8: literal candidate | Review context |
| Serialization | L8: literal candidate | Review context |
| Compatibility | L1: M26: Rolling upgrade, version admission and rollback | Review section |
| Extensibility | L5: literal candidate | Review context |
| Configuration | L5: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | L11: literal candidate | Review context |
| Compliance | L5: literal candidate | Review context |
| Testing | L13: Acceptance | Review section |
| Implementation plan | L14: literal candidate | Review context |
| Acceptance criteria | L13: Acceptance | Review section |
| Traceability | L8: literal candidate | Review context |
| Design decisions | L11: literal candidate | Review context |
| Risks | L11: literal candidate | Review context |
| Open issues | L14: literal candidate | Review context |
| References | L5: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-723D39972C4FF23BDA6E-0021C35443 | 13 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L14–17, Acceptance; L15: Upgrade mixed driver/peer/extension fixture, prove lowest admissible profile persists, and reject unsupported mandatory capabilities. Crash while upgrading a voter and verify minimum quorum remains protected; no assumption of uninterrupted operation without qualification. Attempt format activation while old writer remains and refuse. Restore retained older backup under tested reader/custody or flag incompatibility; test rollback after new writes with safe replay or explicit irreversible stop.; existing IDs TEST-723D39972C4FF23BDA6E-0021C35443 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
