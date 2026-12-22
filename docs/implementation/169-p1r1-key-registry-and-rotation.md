---
document_id: "SDB-DOC-EC2C201545153C79C34E"
title: "P1R1: key registry, rotation and retirement"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 163
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/169-p1r1-key-registry-and-rotation"
contract_level: 3
design_path: "docs/implementation/169-p1r1-key-registry-and-rotation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EC2C201545153C79C34E-R163-01"]
test_ids: ["TEST-EC2C201545153C79C34E-R163-01"]
referenced_requirement_ids: []
prior_document_sha256: "880d2913b3503dcb4645659c3433fec81e48fb00f8468154ca780d19f33e8b11"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f7810ac91ceda06367c3623bb457d68c0e89e14d59ea3d198ef8420ea7da5f1e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-EC2C201545153C79C34E-R163-01","test":"TEST-EC2C201545153C79C34E-R163-01","status":"NotRun"}]
---

# P1R1: key registry, rotation and retirement

**Revision 072:** [Rewrap runs](../../crates/samueldb-security/src/key_registry.contract.md) persist the exact target epoch, source inventory and bounded contiguous progress. [Custody](../../crates/samueldb-security/src/key_management.contract.md) resolves each item by original intent. Progress is not a retirement grant.

**Revision 052:** [Scoped design refinement](354-r052-protected-custody-evidence.md); applies only to the named first profiles.

**Ownership:** security controls the typed custody provider and key lifecycle; storage owns object linkage and wrapper generation checks; transaction controls publication/fences; governance authorizes retention and dual-control destructive actions. There is one logical authority, not a second database. Scope every operation by StoreID, crypto scope, tenant custody domain and actor/purpose. A registry row is private metadata, not an encryption grant. See [NIST key management guidance](https://csrc.nist.gov/pubs/sp/800/57/pt1/r5/final) for lifecycle background, not a conformance claim.

## Records and interfaces

- `KeyRef`: provider binding, opaque immutable key ID/version, usage/custody domain, fingerprint or equivalent nonsecret attestation, allowed operations, lifecycle state. Lookups never resolve a mutable provider alias as an immutable KeyRef. Provider create verifies identity, scope and a synthetic custody round trip before staging KeyRef; failed publication leaves no active key.
- `WrapperRecord`: exact StoreID, scope, immutable writer/file identity, slot ID, suite/header digest, custody kind (live/backup), custody authority ID, key version, wrapper-generation and opaque authenticated wrapper. Logical context uses the canonical typed tuple: StoreID, ScopeID, WriterID, object number, header digest, slot ID, suite, custody kind/ID, KEK version, generation. Bind context at wrap and require exact match at open; if a selected wrapping primitive lacks associated data, the contextual binding itself needs an independently qualified construction. A provider error or malicious metadata may not point to a wider wrapping authority. Neither AAD nor context messages carry plaintext key material.
- `Wrap`, `UnwrapHandle`, `Rewrap` and `ResolveCustodyOperation` are versioned capabilities. Each takes a role-scoped grant, intended context, typed identity and budget. Rewrap uses narrowly scoped transfer within qualified custody; no plaintext key passed through application APIs or logged. Scope idempotency key to authority and canonical intent. Same-key different data returns conflict; a timed-out external operation resolves against the original request.

## Rotation / closure transitions

| Transition | Required evidence |
|---|---|
| Pending → ActiveWrite | Atomic activation of successor and increment of non-wrapping authoritative write epoch. Current key becomes ReadOnly in same decision. Only one active write key per custody domain. |
| ActiveWrite → ReadOnly | Only as predecessor in activation; permits scoped unwrap and rewrap while references exist; cannot publish new protected writes under old epoch. |
| ReadOnly → Retired | Reference closure holds across live objects, snapshots, staged checkpoints, restores, archive dependencies, process leases and governance holds. Retirement blocks new unwrap leases; check closure under same guard used to grant leases. |
| Retired → DestroyPending → Destroyed | Dual approval, independently verified zero dependency floor, fence proof and terminal provider receipt. Unknown outcome remains DestroyPending and blocks normal access. Operational reuse forbidden; do not imply destruction from a request or a timeout. |
| any live state → Quarantined overlay | Compromise or uncertain authority blocks normal access and publication. Separately approved evidence-preserving recovery does not reactivate writes under that key. |

The protected commit serializes the active key epoch with writer fencing. If rotation wins before a protected commit, prepared old-epoch ciphertext may exist but cannot publish. A still-private object may be rewrapped under the successor only if its original scoped DEK and data remain independently provable and uncompromised; otherwise discard stage and restage using a fresh object. Existing commits stay visible at their committed wrapper generations as long as current authorization and custody allow.

Rotation of existing files stages a successor wrapper (same ciphertext, DEK and physical identity). Compare-and-set against expected immutable file identity, prior wrapper generation and active target epoch. Existing root snapshots remain pinned to old wrappers until proved safe to reclaim. A competing rewrap or newer epoch conflicts rather than merging. No rename, copy or new encryption of payload is required for routine KEK rotation. Compromise response is different: replacement with new DEKs and authentic new ciphertext may be required; rewrapping alone does not repair recorded or stolen old copies. Nor does operational key destruction prove independent backups or downstream copies erased.

Every transition and final status has a sanitized audit record. Restore cannot recreate live authority from old registry contents. Monitor progress as authorized migration status, never present a complete rotation until required references switched or are explicitly retained with policy and evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L27: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L9: Records and interfaces | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L27: literal candidate | Review context |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L12: literal candidate | Review context |
| Resource safety | L13: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L29: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L27: literal candidate | Review context |
| Traceability | L29: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L10–15, Records and interfaces; L12: - `KeyRef`: provider binding, opaque immutable key ID/version, usage/custody domain, fingerprint or equivalent nonsecret attestation, allowed operations, lifecycle state. Lookups never resolve a mutable provider alias as an immutable KeyRef. Provider create verifies identity, scope and a synthetic custody round trip before staging KeyRef; failed publication leaves no active key. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Existing P1R1 profile only. This clarifies operational custody, not algorithms, protected-format codes, dependencies, authority selection, strong-ID interoperability or activation.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](170-p1r1-authority-backup-and-restore.md) · [171-p1r1-conformance-and-paths.md](171-p1r1-conformance-and-paths.md) · [354-r052-protected-custody-evidence.md](354-r052-protected-custody-evidence.md).

**REQ-EC2C201545153C79C34E-R163-01.** The rotation coordinator MUST hold original source inventory and exact target epoch across interrupted progress, preserving already verified progress without admitting new stale-epoch work or retiring skipped, unknown, or still pinned dependencies.

**TEST-EC2C201545153C79C34E-R163-01 (NotRun; verifies REQ-EC2C201545153C79C34E-R163-01).** NotRun: Lose one wrapper-update reply during a synthetic rotation and activate a later target before resume. Resolve only the original scoped stage; no continuation to the later alias and no retirement from partial records.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
