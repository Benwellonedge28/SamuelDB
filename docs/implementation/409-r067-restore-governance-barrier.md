---
document_id: "SDB-DOC-A8A06B045C3BB8C9492A"
title: "Restore publication without resurrecting erased data or losing holds"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 5
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/409-r067-restore-governance-barrier"
contract_level: 3
design_path: "docs/implementation/409-r067-restore-governance-barrier.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A8A06B045C3BB8C9492A-R162-01","REQ-A8A06B045C3BB8C9492A-R163-01","REQ-A8A06B045C3BB8C9492A-R166-01"]
test_ids: ["TEST-A8A06B045C3BB8C9492A-R162-01","TEST-A8A06B045C3BB8C9492A-R163-01","TEST-A8A06B045C3BB8C9492A-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "4da54bb71f4ec9c76e253bd515cd4728c9e18a2331bf559e2357037d12479ea9"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "243115987c5142880792844a7a18b77e05b960e226c4b62e729faf3347d91a5d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-A8A06B045C3BB8C9492A-R162-01","test":"TEST-A8A06B045C3BB8C9492A-R162-01","status":"NotRun"},{"requirement":"REQ-A8A06B045C3BB8C9492A-R163-01","test":"TEST-A8A06B045C3BB8C9492A-R163-01","status":"NotRun"},{"requirement":"REQ-A8A06B045C3BB8C9492A-R166-01","test":"TEST-A8A06B045C3BB8C9492A-R166-01","status":"NotRun"}]
---

# Restore publication without resurrecting erased data or losing holds

**Revision 067 · design-only refinement.** Extends the [existing restore fence](309-governance-publication-fence-reconciliation.md) with exact proof and handoff rules for a fresh target. Applies only to profiles with separately qualified governance authority. [P1R1](170-p1r1-authority-backup-and-restore.md) remains read-only; this document does not qualify writable protected relocation, create a sanctioned plaintext inspection exception, or rewrite [D1C exact restore](79-d1c-restore-and-promotion.md).

## Keep historical fidelity and current visibility distinct

Restore input binds original source scope/incarnation and exact cut/manifest. Obtain a **current, independently rooted** governance decision for that source lineage; authority cannot be bootstrapped from the old archive, its timestamp, its hold list, or a valid old signature. Bind tenant, source lineage, destination scope and admission intent, monotonic governance generation, required retention/hold and erasure fence roots, and a completeness witness for every applicable scope. Current evidence includes applicable fences effective after the archive cut and a current census of relevant hold obligations. An authorized verification stage may check historical bytes privately under the granted custody purpose; that is not ordinary data access. Without required current governance or custody evidence, the ordinary target stays closed; authorize ciphertext integrity checking independently, if available.

Keep these results distinct:

| Result | Evidence and availability |
|---|---|
| Historical bytes verified | Exact cut and integrity proof only; not authorization to disclose old values |
| Governed read-only view | Historical base remains exact, but exposed rows/derivatives obey current fences; identify it as a filtered view, not unfiltered historical equality |
| Governed derived target | Fresh lineage and new verified digest, with suppressed/remediated data; only a separately qualified adoption profile may make it writable |
| Physical removal verified | Independent proof for every required copy; neither a visibility fence nor fresh destination proves source removal |

In the first supported governed view, classify each reachable row and derived path against the current fence and pinned lineage. Deny ordinary use of a derivative, index, view, export path or CDC cursor whose suppression cannot be proved; for a derived target omit or rebuild it from admitted inputs before readiness. Do not expose candidate membership, aggregates, descriptors or cache outputs that leak a suppressed dependency. If no compatible profile can produce the requested visibility with complete evidence, refuse, not a silent downgrade or best-effort historical query.

## Carry preservation duties to exact copies

Build a sealed lineage map from immutable source members and versions to each retained destination custody locator/generation and to each deliberately omitted or rebuilt path; check actual staged inventory against the map. Account for every applicable active hold, including holds created after capture and holds tied to a shared member or derived object. Before adoption or source-pin release, register all retained target copies and bind them to the verified applicable hold IDs and their source authority. Preserve original hold identity, release authority and provenance; the fresh incarnation cannot make a hold disappear, and exact data identity does not imply permission to use its key. Removing a row from the visible root does not authorize deletion of held ciphertext. Preserve a restricted source/target copy in an approved placement if needed; if the qualified handoff cannot prove continuity, refuse adoption and retain the source. Do not release old pins on an unconfirmed response or due to a writable-target timeout.

## One externally visible decision

Require durable verified target bytes, suppression/lineage proof, target-copy hold registrations, and a current activation grant. A private prepared record binds attempt ID, source exact cut, full target root digest, locator-map and hold coverage digest, current generation/fence roots and expected destination incarnation. Commit the activation record only through an authority with a qualified joint fence: compare that exact tuple with current governance evidence and publish one target decision. If the authorities cannot provide that joint fence, do not enable the profile; a read-then-publish gap is not equivalent. A concurrent generation change before decision forces re-verification, not recycling the old grant. For a visible read-only view recheck current fence at issuance and every exposed batch, using the existing scoped release boundary. For a separately allowed writable target, the first and subsequent admissions must consult current governance; the activation receipt is not a perpetual bypass.

Before marker: only isolated data and restricted custody obligations may exist. Unknown marker: resolve the original attempt against the authoritative decision; keep isolation and hold pins, and never publish from local directory presence or retry under a new identity. After marker: verify same sealed target and current read authority before exposing; a newly committed fence applies to subsequent release. Proofs and diagnostics use scoped evidence references, not erased payload. Release pins only under a known authorized handoff with continuity proof; uncertain cleanup stays recorded and charged.

## Fault fixtures and owner seams

- Archive at G12 contains X and an OCR derivative. G14 holds the original ciphertext, G15 fences X's visibility. Restored view at G15 shows neither X nor derivative. Destination retention cannot delete the held copy; the source remains preserved until its own authorized disposition.
- Crash after sanitized staging and before target registrations/activation. Resume with no ordinary read access; compare new G16 before activation. Move G16 immediately before the authority decision and verify refusal even though old proof and staged digest are valid. Lose activation response; resolve the same attempt, do not duplicate authority.
- Withdraw or make current governance unavailable; valid historical signatures cannot release data. Change new target ID or omit a derivative dependency despite valid ciphertext CRC; verification rejects. Inability to prove physical removal remains distinct from now-inaccessible data.
- [Restore](../../crates/samueldb-backup/src/restore.contract.md), [verification](../../crates/samueldb-backup/src/verification.contract.md), [lineage](../../crates/samueldb-governance/src/lineage.contract.md), [retention](../../crates/samueldb-governance/src/retention.contract.md), and [recovery](../../crates/samueldb-distributed/src/recovery.contract.md) split verification, custody and assignment. [Backup tests](../../tests/integration/backup_restore.contract.md) and [governance tests](../../tests/integration/governance_authority.contract.md) carry the seam fixtures.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L28: literal candidate | Review context |
| Dependencies | L18: literal candidate | Review context |
| Data model | L26: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L22: literal candidate | Review context |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L22: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L33: literal candidate | Review context |
| Recovery | L28: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L18: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L30: Fault fixtures and owner seams | Review section |
| Acceptance criteria | L26: literal candidate | Review context |
| Traceability | L7: literal candidate | Review context |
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
| Acceptance evidence | L31–38, Fault fixtures and owner seams; L33: - Archive at G12 contains X and an OCR derivative. G14 holds the original ciphertext, G15 fences X's visibility. Restored view at G15 shows neither X nor derivative. Destination retention cannot delete the held copy; the source remains preserved until its own authorized disposition. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Rev162 synthetic B1-ID1/H1-ID1 inspection only. Governance barrier MUST recheck current read authorization against exact target and audience before publication; a validated archive or prior permission is insufficient. No existing profile bytes, runtime selection or public format freeze change.

Controlling design references: [79-d1c-restore-and-promotion.md](79-d1c-restore-and-promotion.md) · [95-d1c-h1-exact-target-restore.md](95-d1c-h1-exact-target-restore.md).

**REQ-A8A06B045C3BB8C9492A-R162-01.** Governance barrier MUST recheck current read authorization against exact target and audience before publication; a validated archive or prior permission is insufficient.

**TEST-A8A06B045C3BB8C9492A-R162-01 (NotRun; verifies REQ-A8A06B045C3BB8C9492A-R162-01).** Validate while authorized then revoke before publish; hold or clean private candidate without a published result or custody transfer.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

If future protected strong-ID restore is approved, retain exact authenticated allocation witness inside restricted verification scope, inclusive of reserve-only and aborted entries even after current data visibility fences. Its retention is not permission to disclose old operation keys or IDs: a governed read-only view exposes no prohibited evidence, no current writable root, and no promotion. If applicable retention/erasure obligations cannot coexist with a required witness under the approved policy, refuse the affected restore profile rather than rewrite historical proof or resurrect erased content. An authorized historical verification stage is separately confined.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](170-p1r1-authority-backup-and-restore.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [354-r052-protected-custody-evidence.md](354-r052-protected-custody-evidence.md).

**REQ-A8A06B045C3BB8C9492A-R163-01.** Governed protected read-only release MUST separate retained allocation/outcome proof from authorized ordinary view, never prune proof to simulate visibility or expose restricted reservation identities.

**TEST-A8A06B045C3BB8C9492A-R163-01 (NotRun; verifies REQ-A8A06B045C3BB8C9492A-R163-01).** NotRun: archive contains A reserve-only and B committed, current erasure fence suppresses B and original operation identities; privately validate complete proof, expose only allowed governed view or refuse if policy conflicts; no writable promotion.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 166 — Architecture and owner boundary reconciliation

Rev166 design scope reconciliation only. Read-only mode-3 exact restore MUST apply current release scope at publication to rows and metadata, including H/coverage targeted at the allowed cut; privately verified post-cut reservations cannot be disclosable. Existing byte assignments and activation are unchanged.

Controlling design references: [95-d1c-h1-exact-target-restore.md](95-d1c-h1-exact-target-restore.md).

**REQ-A8A06B045C3BB8C9492A-R166-01.** Read-only mode-3 exact restore MUST apply current release scope at publication to rows and metadata, including H/coverage targeted at the allowed cut; privately verified post-cut reservations cannot be disclosable.

**TEST-A8A06B045C3BB8C9492A-R166-01 (NotRun; verifies REQ-A8A06B045C3BB8C9492A-R166-01).** Select AllocationThrough 02 and privately authenticate a later reservation 03. Revoke authorization just before publication. No view, allocation count or later-record witness is returned.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
