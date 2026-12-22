---
document_id: "SDB-DOC-15C5E9FBDD6A0095A1BA"
title: "Backup, point-in-time restore, migrations and operational commands"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/11-backup-migration-ops"
contract_level: 3
design_path: "docs/implementation/11-backup-migration-ops.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-15C5E9FBDD6A0095A1BA-R166-01"]
test_ids: ["TEST-15C5E9FBDD6A0095A1BA-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "8a8c7c6c788f45fa0479501283c8cf5fe7394ff675b74c60d47b40fdb34d3d4f"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "28286bb3566299d3bc8a310cc3d02c734104c0ee7c1904e7c847cdb7f35bd3bb"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-15C5E9FBDD6A0095A1BA-R166-01","test":"TEST-15C5E9FBDD6A0095A1BA-R166-01","status":"NotRun"}]
---

# Backup, point-in-time restore, migrations and operational commands

**Revision 055:** [Scoped design refinement](371-r055-transfer-tool-contract.md); applies only to the named candidate profiles.

**Revision 052:** [Scoped design refinement](353-r052-durable-client-compatibility.md); applies only to the named first profiles.

**Revision 049:** [Scoped design refinement](335-r049-consumer-integration-contract.md); this takes precedence for its named first profiles only.

**Revision 020:** [H1](93-d1c-h1-archive-coverage.md) is a commit/terminal-cursor read-only extension to B1, not time-target recovery, protected shipping or writable failover. Older exact-checkpoint-only statements apply to B1 itself.

**Revision 014 D1C:** [B1](76-d1c-backup-cut-and-publication.md) specifies a full backup of one exact local checkpoint with separately authorized [isolated restore and relocation](79-d1c-restore-and-promotion.md). Incremental, continuous and general PITR remain separate features.
**Owners:** backup/recovery/migration/observability. **G2 local chain, G3 operator tooling.**

## Data and flow
Backup job owns job_id, source store/scope/incarnation, snapshot/frontier, named key requirements, manifest digest, retained predecessor, ordered objects and readiness. States Planned→Pin→Copy→Verify→Published, or Failed/Cancelled before publish. Pin checkpoint and log range under budget. Stream validated objects into immutable target; confirm integrity and approved region/custody, then publish authenticated manifest atomically. Complete result includes explicit usable earlier/later recovery anchors. Incremental references last qualified base or delta chain; differential references base only. Missing objects/keys/log ranges prevent completion. Pilot and test can use fake local backup with synthetic data; no mandatory hosted store.
 
Restore ReadOnlyInspect→Stage new path→Verify chain/keys→Replay to coordinate→Checks→Await promotion→Promote with newly fenced writer incarnation. A timestamp request first maps to known ordered coordinate in that commit scope; clock ambiguity yields AmbiguousTarget. No inplace overwrite. Authorized operator compares rows/counts, typed hashes and receipts, compatibility/key availability and declared recovery objectives before promotion. Restore replay does not deliver external intents again; outbound sender resumes from approved receipt/frontier. Restored or copied environment must not reuse original keys/nonce state as writable.
 
Migration uses SourceSnapshot, SchemaMappingVersion, TargetStagingIdentity, reconciliation report and cutover ticket. Capture watermark, copy with verified scoped batch receipts, apply ordered changes to cut, compare exact values and decisions, fence old writer, publish then validate. Track new writes for viable rollback or disallow irreversible downgrade; retain recoverable source under policy. Vimbai adapter preserved separately and not in database core; compare currency/unit/scale in synthetic records and immutable posting IDs.
 
Operations are explicit: health/readiness, verify, checkpoint, compact, backup, restore-preview, promote, replay-inspect. Destructive retention/repair requires approved scoped plan plus verified restorable copy; no automated salvage overwrite. Redacted logs contain gate IDs, duration, capability and trace correlation; metrics use bounded labels, no record IDs or raw query. Alert observation does not authorize configuration mutation.
 
## Required tests
Crash at each backup state, object gap, key loss, older incompatible manifest, no source overwrite, restore cutoff before/after commit, Vimbai precision and no duplicate posting, migration with pending commits, operator denied at promotion, bounded log/metrics. Measure RPO/RTO per qualified profile; no fictional values.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: literal candidate | Review context |
| Ownership | L15: literal candidate | Review context |
| Does not own | L17: literal candidate | Review context |
| Requirements | L17: literal candidate | Review context |
| Invariants | L17: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L17: literal candidate | Review context |
| Interfaces | L17: literal candidate | Review context |
| Behaviour | L1: Backup, point-in-time restore, migrations and operational commands | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | L15: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L15: literal candidate | Review context |
| Security | L15: literal candidate | Review context |
| Errors | L15: literal candidate | Review context |
| Recovery | L12: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L17: literal candidate | Review context |
| Observability | L15: literal candidate | Review context |
| Testing | L23: Required tests | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L15: literal candidate | Review context |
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

Scoped cross-owner design clarification only. Original revision text and byte assignments remain intact. No source, format, provider, graph or profile activation; applicable acceptance remains NotRun.

Controlling design references: [95-d1c-h1-exact-target-restore.md](95-d1c-h1-exact-target-restore.md) · [170-p1r1-authority-backup-and-restore.md](170-p1r1-authority-backup-and-restore.md).

**REQ-15C5E9FBDD6A0095A1BA-R166-01.** Backup coordinator MUST NOT allow the generic Await promotion arrow to become writable promotion for B1-ID1/H1-ID1 or detached protected evidence. Require a separately authorized profile and exact current authority for any future comparable-StoreID write route.

**TEST-15C5E9FBDD6A0095A1BA-R166-01 (NotRun; verifies REQ-15C5E9FBDD6A0095A1BA-R166-01).** NotRun: An isolated restored H1-ID1 cut H=3 while current store H=5 verifies for read-only inspection but exposes neither Await promotion transition nor writer authority.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
