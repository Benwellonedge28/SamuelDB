---
document_id: "SDB-DOC-E350FCD49FB05215452A"
title: "Protected authority, custody leases and no stale-key fallback"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 163
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/354-r052-protected-custody-evidence"
contract_level: 3
design_path: "docs/implementation/354-r052-protected-custody-evidence.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E350FCD49FB05215452A-R163-01"]
test_ids: ["TEST-E350FCD49FB05215452A-R163-01"]
referenced_requirement_ids: ["F19","F22","F28","F64","F75"]
prior_document_sha256: "4382153487914f9b2be3deedde1c83d8f19c501156e848bff592f269ee1c78d6"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "35e5743ce2762e28a68b16d65c96b58cdab016d2b405f39f11a45fce591c6931"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-E350FCD49FB05215452A-R163-01","test":"TEST-E350FCD49FB05215452A-R163-01","status":"NotRun"}]
---

# Protected authority, custody leases and no stale-key fallback

**Revision 052 · defensive design-only candidate · F19/F22/F28/F64/F75.** Refines [protected objects](168-p1r1-protected-object-format.md), [wrapper rotation](169-p1r1-key-registry-and-rotation.md), [protected restore](170-p1r1-authority-backup-and-restore.md) and [portable protected backups](254-p018-portable-protected-backup.md). Does not assign different crypto algorithms, modes or protection bytes.

## Current authority first

Resolve authoritative root/frontier, requested archive cut if applicable, and matching wrapper/key generation before any unwrap. Correct bytes, matching content digest or an old valid signature cannot supply current authority. Compare expected writer/key epoch at root CAS and preserve committed objects and wrappers on refusal. Do not retry via older trust, fallback KMS or unprotected mode. A lost CAS response preserves original receipt identity; consult authoritative frontier to resolve it. Fixture stage under K1, activate K2 before CAS; publication refuses. If K1 publication won first and reply was lost, resolve the exact previous decision through verified authority instead of replaying or repudiating it.

## Retention and verified restore

Pin an independently qualified scoped archive key lease. Lease admission and irreversible custody retirement arbitrate under the same registry generation; if lease wins preserve authorized needed copy through its admitted lifetime unless current policy fences publication, if retirement wins no new unwrap starts. Record exact lease/retirement disposition and block unverified copies. Before visibility verify cut descriptors, full authenticated frame coverage, expected logical/outcome witnesses and current release policy. Key availability, wrong authority/integrity, and an unknown terminal receipt are distinct outcomes, none is a successful partial restore. Fixture missing last required member, concurrent retirement, or a complete valid wrapper bound to another archive cut cannot expose plaintext. No unauthorized restoration or key export is implied.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L1: Protected authority, custody leases and no stale-key fallback | Review section |
| Does not own | L1: Protected authority, custody leases and no stale-key fallback | Review section |
| Requirements | L11: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L11: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L7: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | L7: literal candidate | Review context |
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


## Revision 163 — Protected storage, authority and durable identity reconciliation

Existing P1R1 profile only. This clarifies operational custody, not algorithms, protected-format codes, dependencies, authority selection, strong-ID interoperability or activation.

Controlling design references: [168-p1r1-protected-object-format.md](168-p1r1-protected-object-format.md) · [170-p1r1-authority-backup-and-restore.md](170-p1r1-authority-backup-and-restore.md) · [204-p011-protected-bootstrap-byte-registry.md](204-p011-protected-bootstrap-byte-registry.md).

**REQ-E350FCD49FB05215452A-R163-01.** P1R1 admission MUST NOT treat D1C-ID1 allocation coverage, B1-ID1/H1-ID1 lineage, or an unprotected same-store cut as evidence of qualified protected custody or current freshness. A protected historical view requires its own separately qualified release proof and must remain read-only.

**TEST-E350FCD49FB05215452A-R163-01 (NotRun; verifies REQ-E350FCD49FB05215452A-R163-01).** NotRun: Give a verified synthetic D1C-ID1 cut and complete allocation evidence but omit protected freshness/custody evidence. Deny protected open or promotion with no fallback or live permission reuse.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
