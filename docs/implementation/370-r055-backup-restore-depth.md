---
document_id: "SDB-DOC-509D71ABC470C703514D"
title: "Exact full-backup inventory, scoped restore previews and independent drills"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/370-r055-backup-restore-depth"
contract_level: 3
design_path: "docs/implementation/370-r055-backup-restore-depth.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-509D71ABC470C703514D-R166-01"]
test_ids: ["TEST-509D71ABC470C703514D-R166-01"]
referenced_requirement_ids: ["F11","F19","F56","F64","F75"]
prior_document_sha256: "301c13544ae71b021ff1f10acee2869a2ab55202f3a9b3c607a5b91a6975495d"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6e426632e97fb57cfb31f9c041db4cfcef67ed69d8323ade1f1bc1f38039d267"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-509D71ABC470C703514D-R166-01","test":"TEST-509D71ABC470C703514D-R166-01","status":"NotRun"}]
---

# Exact full-backup inventory, scoped restore previews and independent drills

**Revision 076:** [Shared backup backing bytes](../../crates/samueldb-backup/src/archive.contract.md) require independent ancestry and current per-archive authority. Standalone B1 exports still carry every required byte.

**Revision 056:** [Scoped design refinement](377-r056-replicated-recovery-contract.md); applies only to the named candidate profiles.

**Revision 055 candidate · F11/F19/F56/F64/F75.** Refines [B1 cut](76-d1c-backup-cut-and-publication.md), [backup states](78-d1c-backup-state-and-receipts.md), [H1 target restore](95-d1c-h1-exact-target-restore.md) and [recovery objectives](270-p020-recovery-slo-measurement.md).

## Prove closed membership under the pinned cut

Enumerate required references from exact approved roots under the cut pin and registered D1 classifications. Visit by (StoreID, kind, WriterID, ObjectID); require every repeated reference to agree on exact length/digest. A shared immutable object appears once in archive, and every ownership/dependency edge still verifies. Require admitted dependency closure to equal supplied inventory, including required bootstrap, active header, terminal/abort chain and outcomes under the profile. Duplicate entries, conflicting identity evidence, wrong-scope members or omitted required members refuse; do not traverse abandoned staging or silently include unregistered optional data. Release walk resources on failed or canceled stage. Fixture two roots sharing a member verify both edges with one member; conflicting digest or absent abort-only dependency fails.

## Approved preview identifies a target, not a permission

Preview binds source scope/incarnation, immutable base and extent digests, selector kind, exact resolved terminal/commit coordinates, policy and compatibility versions, grant expiry and designated isolated-target class. Execute rechecks all required evidence and current authorization before staging and again before Ready and each exposed batch. A newer archive or changed alias cannot retarget the preview. Late revocation fences subsequent visibility and forbids a completed result; already published authorized bytes are not recalled. Fixture CommitThrough(20) cannot substitute for TerminalThrough(abort following 20); alias replacement or revoked grant refuses despite earlier preview success.

## Drills must have an independent truth source

Pin independently approved expected typed inventory, coordinates and terminal/outcome observations before producing or faulting test artifacts. Restore into fresh isolated target with no original source path, unapproved network, warm-cache reuse or external app effects. Compare using an independently authored interpretation or a known oracle rather than the same parser that made the artifact. Bind report to exact release/profile/bytes/cut and scope; missing independent evidence yields Unmeasurable. A self-consistent artifact with wrong declared decimal presentation metadata or omitted required abort fails. Two runs of one decoder prove repeatability only; one target/cut does not certify all other restores or writable promotion.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Exact full-backup inventory, scoped restore previews and independent drills | Review section |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L15: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L11: literal candidate | Review context |
| Data model | L19: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L11: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Testing | L11: literal candidate | Review context |
| Acceptance criteria | L19: literal candidate | Review context |
| Traceability | L17: Drills must have an independent truth source | Review section |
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

Rev166 design scope reconciliation only. Mode-3 B1-ID1/H1-ID1 inspection MUST retain exact eligible archived allocation evidence without granting relocation, writer lease or promotion; preserve older mode-2 relocation as a separately qualified rule. Existing byte assignments and activation are unchanged.

Controlling design references: [79-d1c-restore-and-promotion.md](79-d1c-restore-and-promotion.md).

**REQ-509D71ABC470C703514D-R166-01.** Mode-3 B1-ID1/H1-ID1 inspection MUST retain exact eligible archived allocation evidence without granting relocation, writer lease or promotion; preserve older mode-2 relocation as a separately qualified rule.

**TEST-509D71ABC470C703514D-R166-01 (NotRun; verifies REQ-509D71ABC470C703514D-R166-01).** Verified historical archive yields same StoreID and exact H; attempting to mount it as a writer fails despite qualified inspection output; original source remains untouched.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
