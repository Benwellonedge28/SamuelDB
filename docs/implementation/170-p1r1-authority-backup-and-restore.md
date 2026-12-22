---
document_id: "SDB-DOC-99635C3B09AE4E3C21F7"
title: "P1R1 authority, backup and isolated restore"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 163
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/170-p1r1-authority-backup-and-restore"
contract_level: 3
design_path: "docs/implementation/170-p1r1-authority-backup-and-restore.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-99635C3B09AE4E3C21F7-R163-01"]
test_ids: ["TEST-99635C3B09AE4E3C21F7-R163-01"]
referenced_requirement_ids: []
prior_document_sha256: "62ff93806261d1a8aca9913dc5d3f0ce801bd707598df18dc128aba8b7523e68"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "12c7a2860e4a497c0b2c5b402876596e9fb888077f5ecfaf40c0f15505b2fe8d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-99635C3B09AE4E3C21F7-R163-01","test":"TEST-99635C3B09AE4E3C21F7-R163-01","status":"NotRun"}]
---

# P1R1 authority, backup and isolated restore

**Revision 067:** [Current governance barrier](409-r067-restore-governance-barrier.md) refines isolated read-only release without enabling promotion.

**Revision 052:** [Scoped design refinement](354-r052-protected-custody-evidence.md); applies only to the named first profiles.

**Revision 046 refinement:** [Exact scoped decision](309-governance-publication-fence-reconciliation.md). Where this applies, it takes precedence over the prior candidate wording; all unspecified profiles remain separate.

**Revision 041:** [Bounded refinement](204-p011-protected-bootstrap-byte-registry.md) adds exact behavior for the applicable profile; provider qualification is independent.

A qualified freshness authority is a prerequisite; a MAC, ciphertext hash or local A/B slot alone cannot detect a valid rollback. Store provisioning pins the authority's provider identity, scope and trust root outside the encrypted store. The protected root includes store/scope, monotonic generation, writer fence, active key epoch, exact manifest digest and locator, manifest wrapper and context, private key-registry root reference and prior decision digest. The trust binding authenticates this tuple and fences obsolete authority. Bootstrap includes only opaque identifiers, profile/version, authority locator and proof; credentials never come from unauthenticated disk. To open the encrypted manifest and registry root, obtain their context-bound unwrap capability from the pinned trust authority without consulting the catalog inside those roots. Other objects use the authenticated registry. There is no circular “decrypt to learn the key” dependency.

## Commit and restart rule

Prepare protected ciphertext and matching wrapper updates privately; apply existing qualified file and metadata durability barriers; then compare-and-set the trusted root against expected generation, writer fence and active write epoch. This profile requires that authority to anchor every acknowledged protected commit and key state change, including exact committed active WAL prefix evidence if the commit does not create a new manifest. A format/provider that cannot identify the exact protected WAL boundary, prove anchoring and resolve lost replies is unqualified. The authority is a narrow freshness/publication primitive under the transaction coordinator, not a provider that infers a second commit outcome. No success before required storage barriers and a committed root decision are both known. No live reader picks an uncommitted stage. On torn or uncertain publication, reconcile by scoped operation and root decision/verified frontier. An authenticated current root pointing to damaged data is a failed protected open, not permission to search older readable roots. Older roots can be used only in separately authorized historical restore. If the external authority is unavailable, refuse live open/write; offline protection needs an independently qualified local rooted freshness provider, not a silent weakened fallback.

## Restricted backup profile

Select and pin one exact verified B1 cut and its old wrapper bindings before provider work. Use the authorized source unwrap and separate archive-custody wrap grant for each object DEK; preserve immutable ciphertext bytes, and create fresh archive wrappers context-bound to archive ID, original exact cut, object header and destination custody key version. Backup ACL never inherits live grants. Bind the authenticated archive manifest to membership, original/supported ciphertext lengths and digests, wrapper identity/context/digest and proofs of custody completeness. Stage all, verify all, publish atomically with authorized receipt. A crash or concurrent rewrap may leave private candidate wrappers; the cut remains pinned and has exactly its original objects. No backup success for N−1 of N references, or if archive custody cannot later resolve them. An independently authenticated but old backup is allowed only as an explicitly named verified cut, not current live authority.

Restore requires independent currently valid custody/hold authorization and archive membership proof, plus qualified pinned read-only destination and scoped wrapper leases. Validate manifest, whole object coverage, and frame authentication before releasing the protected view. Do not import old operational permissions, live KEKs, or writer leases. Revocation and corrupt/missing dependencies prevent readiness, with no ordinary partial result and no fallback to live KEKs. Never auto-promote archive output; protected writable relocation and H1 protected archive history need separate profiles. Report restoration status separately from key recovery, data erasure and backup policy compliance.

Migration from unprotected stores requires intentional, separately fenced export/import with fresh IDs and keys where needed, complete checking of logical data and custody, and a governed source retention decision. No in-place upgrade, hidden copy or conversion based on missing key metadata. P1R1 protects the new authoritative generation, not old plaintext copies; leaving those copies in place defeats retroactive confidentiality claims.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Ownership | L1: P1R1 authority, backup and isolated restore | Review section |
| Does not own | L1: P1R1 authority, backup and isolated restore | Review section |
| Requirements | L15: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | L11: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L21: literal candidate | Review context |
| Behaviour | L15: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L11: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | L15: literal candidate | Review context |
| Recovery | L11: literal candidate | Review context |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | L15: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L15: literal candidate | Review context |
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


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected authority design reconciliation only. This conditional behavior neither selects a protected compatibility profile nor changes the existing mode3, B1-ID1/H1-ID1, mode1/2, G1-V or existing P1R1 formats, dependencies, providers or release status.

Controlling design references: [protected_authority.contract.md](../../crates/samueldb-recovery/src/protected_authority.contract.md) · [214-p012-protected-wal-frontier.md](214-p012-protected-wal-frontier.md) · [204-p011-protected-bootstrap-byte-registry.md](204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](354-r052-protected-custody-evidence.md) · [168-p1r1-protected-object-format.md](168-p1r1-protected-object-format.md) · [169-p1r1-key-registry-and-rotation.md](169-p1r1-key-registry-and-rotation.md) · [171-p1r1-conformance-and-paths.md](171-p1r1-conformance-and-paths.md).

**REQ-99635C3B09AE4E3C21F7-R163-01.** Protected restore MUST treat archive inspection, approved import and current-root writable admission as different authorities. A detached earlier root with valid bytes and lower H cannot open the same StoreID for writes or erase a later proved burn; protected ID1 compatibility remains a separate explicit decision.

**TEST-99635C3B09AE4E3C21F7-R163-01 (NotRun; verifies REQ-99635C3B09AE4E3C21F7-R163-01).** NotRun: Restore internally valid archive H=3 while externally current comparable StoreID is H=5; qualified read-only evidence may be assessed under applicable custody rules, but deny same-store writes and never reconstruct H from catalog rows.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
