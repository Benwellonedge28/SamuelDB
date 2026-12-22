---
document_id: "SDB-DOC-47E84152E5B1E069E737"
title: "M13: Verifiable retirement and qualified secure-erasure evidence"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M13-verifiable-retirement-and-erasure"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M13-verifiable-retirement-and-erasure.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-47E84152E5B1E069E737-1E71C31223"]
referenced_requirement_ids: ["F28","F49"]
prior_document_sha256: "170a81ef608d78de15c614262a78bc2c1dc0ba3d615ca53f89dde80b867b3042"
source_revision: "Rev145"
coverage_status: "R152 local-evidence-indexed-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "42e17f352984fcfa5cd7bb188e183946e64f121819cb186986de42d183624a27"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":["dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["TEST-47E84152E5B1E069E737-1E71C31223"],"verification":["TEST-47E84152E5B1E069E737-1E71C31223"]}}
---

# M13: Verifiable retirement and qualified secure-erasure evidence

**Candidate subdesign, not implemented.** Extends [governance/lifecycle](../features/F28.md), [approved key custody](../../design/36-key-custody-and-data-lifecycle.md), and [qualified copy placement](../features/F49.md). Retention authorization, deletion and media/key evidence remain separate claims. Safe Rust only, no native erase/firmware command or unsafe shim; an unavailable qualified erasure mechanism must report Unsupported, never claim overwrite or purge.

## Inputs and outputs
RetirementIntent identifies authorized tenant/object/version scope, lawful hold decision and policy epoch, required evidence, operation identity, immutable manifest frontier and retention window. CopyInventory provides verifiable authorized destinations and evidence types for live versions, readers, CDC, replica/object/tier, backups, old generations and accountable offline/export copies. Output is an evidence-bound scoped report: Planned, Blocked, LogicallyRetired, ReclaimPending, ReclaimedVerified, CryptoErasedVerified, MediaErasedVerified where qualified, or Unknown/Unsupported. Preserve unresolved copy/hold/recipient limitations without disclosing protected plaintext.

## Ordered behavior and invariants
1. Revalidate scope, lawful hold, provider capabilities and current usage. Give each copy its required persistence proof and retirement eligibility. Unknown or not-controllable copy status prevents claiming global erasure and remains visible as report limitation. Revoking new access, logical tombstone, unreachable object reclamation, destroying a relevant key and verified media erase are not equivalent.
2. Publish permitted logical retirement via ordinary transaction and record intent atomically with qualified effect. Pin evidence for unresolved backup/replica horizon. Revisit each eligible physical copy only with current authority and durable proof of unreachable generation. A live reader, indexed descendant, duplicate object reference, required receipt, key needed by another permitted scope or legal hold blocks premature destruction. Recompute hold conditions at step boundary.
3. Where protected storage supports independently qualified crypto-erasure, require scope-specific key identity and verified destruction or irrecoverable revocation of all applicable wrapped/backup/origin key copies plus proof no permissible readable plaintext/other-key copy is known. Otherwise report limited scope or Unsupported. Neither crypto-erasure nor logical deletion proves physical purge or recipient deletion. Physical media proof may be accepted only from qualified governed provider behavior, not a generic unlink/overwrite or an operation backed by native/unreviewed tooling.
4. Persist redacted step evidence with epoch and idempotent operation identity. Stale authorization or uncertain acknowledgment stops destructive work pending scoped resolution. On restart compare ordinary committed retirement state and trusted evidence; retry only if exact effect is proven safe, otherwise preserve Unknown. A later hold blocks further action, not rewind an already verified lawful effect.

## Acceptance
- Logical retirement with reader and backup copies only reports LogicallyRetired/ReclaimPending; expiry and verified release permit reclaim, not automatic secure-erasure claim.
- Shared encryption key protects an unrelated live record, or a wrapped backup copy persists: do not retire shared key or certify scoped crypto-erasure.
- Unknown offline/export copy status or unqualified media provider cannot yield global erasure success.
- Kill after verified logical tombstone but before reclamation, and after an uncertain provider response; reopen reports existing state without redispatching unverifiable destructive work.
- Concurrent lawful hold or stale policy blocks the next irreversible step and produces a scoped redacted audit result.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Scope | L3: literal candidate | Review context |
| Ownership | L10: literal candidate | Review context |
| Does not own | L3: literal candidate | Review context |
| Requirements | L8: Ordered behavior and invariants | Review section |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L3: literal candidate | Review context |
| Invariants | L8: Ordered behavior and invariants | Review section |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L10: literal candidate | Review context |
| Interfaces | L6: literal candidate | Review context |
| Behaviour | L8: Ordered behavior and invariants | Review section |
| Algorithms | L12: literal candidate | Review context |
| State management | L3: literal candidate | Review context |
| Integration | L6: literal candidate | Review context |
| Concurrency | L19: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L10: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L3: literal candidate | Review context |
| Reliability | L12: literal candidate | Review context |
| Recovery | L12: literal candidate | Review context |
| Persistence | L10: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Extensibility | L9: literal candidate | Review context |
| Configuration | L6: literal candidate | Review context |
| Observability | L1: M13: Verifiable retirement and qualified secure-erasure evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L3: literal candidate | Review context |
| Testing | L1: M13: Verifiable retirement and qualified secure-erasure evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L1: M13: Verifiable retirement and qualified secure-erasure evidence | Review section |
| Traceability | L3: literal candidate | Review context |
| Design decisions | L6: literal candidate | Review context |
| Risks | L3: literal candidate | Review context |
| Open issues | L3: literal candidate | Review context |
| References | L3: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-47E84152E5B1E069E737-1E71C31223 | 14 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–8, Inputs and outputs; L7: RetirementIntent identifies authorized tenant/object/version scope, lawful hold decision and policy epoch, required evidence, operation identity, immutable manifest frontier and retention window. CopyInventory provides verifiable authorized destinations and evidence types for live versions, readers, CDC, replica/object/tier, backups, old generations and accountable offline/export copies. Output is an evidence-bound scoped report: Planned, Blocked, LogicallyRetired, ReclaimPending, ReclaimedVerif […] | Review applicability and completeness |
| Required behaviour | L9–14, Ordered behavior and invariants; L10: 1. Revalidate scope, lawful hold, provider capabilities and current usage. Give each copy its required persistence proof and retirement eligibility. Unknown or not-controllable copy status prevents claiming global erasure and remains visible as report limitation. Revoking new access, logical tombstone, unreachable object reclamation, destroying a relevant key and verified media erase are not equivalent.; existing IDs TEST-47E84152E5B1E069E737-1E71C31223 | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L15–22, Acceptance; L16: - Logical retirement with reader and backup copies only reports LogicallyRetired/ReclaimPending; expiry and verified release permit reclaim, not automatic secure-erasure claim.; existing IDs TEST-47E84152E5B1E069E737-1E71C31223 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers TEST-47E84152E5B1E069E737-1E71C31223 and existing verification identifiers TEST-47E84152E5B1E069E737-1E71C31223 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
