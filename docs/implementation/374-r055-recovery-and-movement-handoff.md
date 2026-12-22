---
document_id: "SDB-DOC-B50C2D531FCA660AE627"
title: "Fifth implementation handoff: move data without borrowing authority"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/374-r055-recovery-and-movement-handoff"
contract_level: 3
design_path: "docs/implementation/374-r055-recovery-and-movement-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F19","F22","F27","F37","F56","F61","F64","F75"]
prior_document_sha256: "2dbb47f668e06c171dda6c799099f694bdd7d468de23a6614b77a69ca35e0089"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d12f7cc737b4209c424e7588e4004ac312d1972ddc36a01cdc6244d5e5ba933e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Fifth implementation handoff: move data without borrowing authority

**Revision 058:** [Scoped design refinement](395-r058-offline-cdc-implementation-handoff.md); applies only to the named candidate profiles.

**Revision 056:** [Scoped design refinement](380-r056-single-group-replication-handoff.md); applies only to the named candidate profiles.

**Revision 055 candidate · F19/F22/F27/F37/F56/F61/F64/F75.** Continues the [durable storage handoff](355-r052-durable-implementation-handoff.md) and [first-server boundary](368-r054-first-server-handoff.md). Separate structural verification, admitted source evidence, private staged recovery, approved cutover and actual runtime qualification.

| Path | Existing source seams | Exact intended output and stop point |
|---|---|---|
| B1 physical checkpoint | [Backup](../../crates/samueldb-backup/src/backup.contract.md), [archive](../../crates/samueldb-backup/src/archive.contract.md), [B1 format](77-d1c-b1-archive-byte-format.md) | Pin one admitted cut, verify immutable bytes and terminal/cut witnesses, seal B1. Catalog and outcome evidence matter independently of row counts. |
| H1 verified physical history | [PITR owner](../../crates/samueldb-backup/src/point_in_time.contract.md), [H1 coverage](93-d1c-h1-archive-coverage.md), [exact restore](95-d1c-h1-exact-target-restore.md) | Verify contiguous sealed physical coverage and use exact requested commit or terminal cursor; don't silently truncate tail or choose a clock cutoff. Wall-clock targeting is a distinct clock qualification. |
| AP1 logical transfer | [Verifier](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md), [independent reader](25-independent-archive-reader.md), [migration executor](../../crates/samueldb-migration/src/executor.contract.md) | Verify schema, types, digests and scope, then stage typed values. File compatibility does not imply live database identity, writable promotion or preservation of original transaction outcomes. |
| Protected custody | [Protected cut](../../crates/samueldb-backup/src/protected_cut.contract.md), [protected custody rules](354-r052-protected-custody-evidence.md), [separate policy/erasure fence](309-governance-publication-fence-reconciliation.md) | Validate wrapper/key generation and current authority, legal custody/placement scope and erasure restrictions before plaintext results; no fallback to old root or plaintext. |

## Visibility and writer boundary

Expose inspection evidence and an explicitly authorized scoped preview as distinct from a write route. An isolated restore or import resolves data and expected receipts before any endpoint can point to it. Track original store/cut and newly approved isolated destination identity independently; the destination cannot claim original history or overwrite source. Promotion is an existing authority CAS with fresh writer fencing, current policy and an approved recovery manifest. On lost response resolve the exact original restore/cutover identity, and retain staging where certainty is unavailable; don't automatically retry, delete the old source, or create a second writable route. A public receipt says exactly which evidence was checked and whether the result is verified but not promoted, not that everything is recoverable.

## First qualification order

1. Read original bytes with independent decoder and malformed/unknown-profile/failed-digest refusal cases without mounting a writable namespace. Preserve original artifact.
2. Stage requested physical or logical cut, including retained terminal/outcome evidence where the profile supports it. Inject loss of key, middle range, duplicate/mismatched artifact, mismatched tenant and interruption; no plaintext or staged route becomes live from partial evidence.
3. Independently restore or verify imported values, catalog scopes, exact positions and receipt continuity. Prove prior environment remains unchanged except for separately authorized operations. Reconcile unresolved old operations or block routing.
4. Qualify write promotion separately, with policy, stale-writer and lost-acknowledgement schedules; test on approved independent provider and demonstrate recovery semantics. A successful fixture archive check alone never authorizes production or restores external effects.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L1: Fifth implementation handoff: move data without borrowing authority | Review section |
| Does not own | L1: Fifth implementation handoff: move data without borrowing authority | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L25: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: Fifth implementation handoff: move data without borrowing authority | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: Fifth implementation handoff: move data without borrowing authority | Review section |
| Concurrency | L18: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L18: literal candidate | Review context |
| Errors | L22: literal candidate | Review context |
| Recovery | L18: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L22: literal candidate | Review context |
| Observability | L18: literal candidate | Review context |
| Testing | L25: literal candidate | Review context |
| Acceptance criteria | L18: literal candidate | Review context |
| Traceability | L18: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–16, Fifth implementation handoff: move data without borrowing authority; L10: &#124; Path &#124; Existing source seams &#124; Exact intended output and stop point &#124; | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
