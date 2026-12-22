---
document_id: "SDB-DOC-DF433A330EF902ECF655"
title: "Cross-checking D1C catalog creation against durable receipts"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/407-r065-d1c-catalog-receipt-reconciliation"
contract_level: 3
design_path: "docs/implementation/407-r065-d1c-catalog-receipt-reconciliation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DF433A330EF902ECF655-R159-01","REQ-DF433A330EF902ECF655-R160-01"]
test_ids: ["TEST-DF433A330EF902ECF655-35A14458F1","TEST-DF433A330EF902ECF655-R159-01","TEST-DF433A330EF902ECF655-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "e5b97485a8c4785f6eb3a0bee6f07b0655daddca0d1936ed9359480a780b8751"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0593df595a2ea535517883fe86d237670e7c7105bde3e543ea2c1c1ee3deade2"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-DF433A330EF902ECF655-35A14458F1"],"dependency":["TEST-DF433A330EF902ECF655-35A14458F1"],"verification":["TEST-DF433A330EF902ECF655-35A14458F1"]}}
paired_requirement_tests: [{"requirement":"REQ-DF433A330EF902ECF655-R159-01","test":"TEST-DF433A330EF902ECF655-R159-01","status":"NotRun"},{"requirement":"REQ-DF433A330EF902ECF655-R160-01","test":"TEST-DF433A330EF902ECF655-R160-01","status":"NotRun"}]
---

# Cross-checking D1C catalog creation against durable receipts

**Revision 065 · design-only refinement.** Applies to [D1C mode 2](70-d1c-typed-embedded-profile.md) with immutable descriptors and complete unpruned retry epoch 1, including [B1](78-d1c-backup-state-and-receipts.md) verification. This does not change checkpoint bytes or give B1 an independent trust anchor.

## Verify both directions before readiness

1. From the qualified checkpoint, assemble validated descriptors by creation commit position, preserving original exact key and descriptor bytes. Separately read verified terminal outcome entries for the same store, tenant, retry epoch and cut. Derive one position-indexed view of **committed** outcomes. Reject duplicate claimed committed positions, inconsistencies with retained physical terminal links, or label/scope mismatches. Abort outcomes do not have commit positions and never require a descriptor, even if the operation kind is `d1c.create`.
2. Merge by increasing position: every descriptor has one verified committed `d1c.create` at the same position; every such in-scope committed create has one descriptor. Interleaved row-write positions need not be creation positions. Use checked grants for evidence ordering or use a separately qualified bounded ordering procedure. Exhaustion is not evidence that either list ended.
3. For each matched pair, reconstruct the canonical **logical** [D1C create preimage](72-d1c-transaction-execution.md) with admitted StoreID/TenantID and prior epoch = descriptor epoch minus one (checked), exactly one Put to the reserved catalog target, complete CV1 descriptor ID key, old version absent with Null position, inline value kind 1, and original CV1 descriptor bytes. Hash under the existing request digest domain. Compare with verified terminal receipt's full digest. Do not use reconstructed TxID, request key, descriptor hash or identity at a different frontier in place of that receipt. This is a verifier only: it never inserts, repairs or replays a create on the user's behalf.
4. Classification: missing trusted coverage or an exhausted proof pass prevents readiness without declaring corruption; once independent complete coverage is established, an unmatched entry, contradictory kind/scope/position/digest or physical terminal link quarantines the candidate. Neither a valid checksum nor agreeing locally recomputed inventory can override an independently pinned expected cut. Do not expose authoritative catalog, replay from this base or promote the restore until all checks pass. Keep existing protection and diagnostic redaction. This equivalence must not be extended to profiles with schema evolution, pruning or retirement unless those profiles define their own evidence rules.

## Acceptance and ownership

Create epoch 1 at position 2 and epoch 2 at position 5 with intervening data commits; reconcile successfully with original receipts and a durable aborted create. Re-encode the first descriptor with a different valid name, recompute enclosing artifact checksums and retain original receipt; digest comparison must reject. Renaming a committed `d1c.create` receipt to valid `d1c.write`, duplicating the position or retaining a create receipt but missing its descriptor rejects on otherwise complete evidence. Missing independent coverage remains unconfirmed, not evidence of a fresh empty store.

[Catalog validation](../../crates/samueldb-catalog/src/validation.contract.md) owns order, schema and preimage reconstruction. [Recovery replay](../../crates/samueldb-recovery/src/replay.contract.md) owns terminal provenance and readiness; [backup verification](../../crates/samueldb-backup/src/verification.contract.md) applies both to B1 and separates semantic consistency from source trust. [Backup tests](../../tests/integration/backup_restore.contract.md) cover proof and failure cases.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L12: Acceptance and ownership | Review section |
| Does not own | L7: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L8: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | L7: literal candidate | Review context |
| Serialization | L14: literal candidate | Review context |
| Compatibility | L9: literal candidate | Review context |
| Observability | L8: literal candidate | Review context |
| Testing | L12: Acceptance and ownership | Review section |
| Acceptance criteria | L12: Acceptance and ownership | Review section |
| Traceability | L8: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-DF433A330EF902ECF655-35A14458F1 | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–19, Acceptance and ownership; L15: Create epoch 1 at position 2 and epoch 2 at position 5 with intervening data commits; reconcile successfully with original receipts and a durable aborted create. Re-encode the first descriptor with a different valid name, recompute enclosing artifact checksums and retain original receipt; digest comparison must reject. Renaming a committed `d1c.create` receipt to valid `d1c.write`, duplicating the position or retaining a create receipt but missing its descriptor rejects on otherwise complete evi […]; existing IDs TEST-DF433A330EF902ECF655-35A14458F1 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L13–19, Acceptance and ownership; L15: Create epoch 1 at position 2 and epoch 2 at position 5 with intervening data commits; reconcile successfully with original receipts and a durable aborted create. Re-encode the first descriptor with a different valid name, recompute enclosing artifact checksums and retain original receipt; digest comparison must reject. Renaming a committed `d1c.create` receipt to valid `d1c.write`, duplicating the position or retaining a create receipt but missing its descriptor rejects on otherwise complete evi […]; existing IDs TEST-DF433A330EF902ECF655-35A14458F1 | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L13–19, Acceptance and ownership; L15: Create epoch 1 at position 2 and epoch 2 at position 5 with intervening data commits; reconcile successfully with original receipts and a durable aborted create. Re-encode the first descriptor with a different valid name, recompute enclosing artifact checksums and retain original receipt; digest comparison must reject. Renaming a committed `d1c.create` receipt to valid `d1c.write`, duplicating the position or retaining a create receipt but missing its descriptor rejects on otherwise complete evi […]; existing IDs TEST-DF433A330EF902ECF655-35A14458F1 | Review applicability and completeness |

Open evidence-location review: requirements, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Historical provenance vs reconstructed names/order.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](65-wal-payload-and-chain-encoding.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-DF433A330EF902ECF655-R159-01.** D1C reconciliation MUST compare actual retained scoped create outcome with exact compiled descriptor mapping, operation kind and committed coordinate, retaining proven abort separately without increment. No inference from apparent catalog equality.

**TEST-DF433A330EF902ECF655-R159-01 (NotRun; verifies REQ-DF433A330EF902ECF655-R159-01).** NotRun: Create at positions 2 and 5, data commits between, plus abort; a valid record with changed descriptor or wrong kind fails while original matches.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Reconcile checkpoints and restored allocation evidence against create lineage. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](65-wal-payload-and-chain-encoding.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md) · [89-d1c-safe-provider-and-fencing.md](89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-DF433A330EF902ECF655-R160-01.** Mode3 catalog/receipt review MUST verify exact allocation record and original coordinates, verified contiguous H and each relevant source identity/digest against actual committed create/qualified abort evidence. Unrepresented sufficient scope, cloned writer, live-ID reconstruction or mismatched target refuses cutover; unused burned IDs remain represented without catalog effect.

**TEST-DF433A330EF902ECF655-R160-01 (NotRun; verifies REQ-DF433A330EF902ECF655-R160-01).** NotRun: Across reservation-only ID2, abort ID3 and create ID4 verify mode3 retained H=4 and all three original typed records; remove ID2 or substitute digest on ID4, both fail before Ready and no ID reuse. Existing mode1/2 fixtures stay unchanged.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
