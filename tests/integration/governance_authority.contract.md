---
document_id: "SDB-DOC-5742811AC38107DDCD43"
title: "Contract: tests/integration/governance_authority.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "tests/integration/governance_authority.rs"
contract_level: 5
design_path: "tests/integration/governance_authority.contract.md"
implementation_path: "tests/integration/governance_authority.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5742811AC38107DDCD43-R154-01","REQ-5742811AC38107DDCD43-R154-02"]
test_ids: ["TEST-5742811AC38107DDCD43-440AC05233","TEST-5742811AC38107DDCD43-F3BC1EB494","TEST-5742811AC38107DDCD43-F80537C58C","TEST-5742811AC38107DDCD43-R154-01","TEST-5742811AC38107DDCD43-R154-02"]
referenced_requirement_ids: ["P041","P042","P043","P044","P045","P046","P047","P048"]
prior_document_sha256: "b6cfacff2b86a0f09b918dafc6993ab5cecc77a3a0f00770c8c4347231a01cb6"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1b4a2b57f3e0d0e32cd8ceef89d7250582ab08e237cbedd06e45f651cbe22b1e"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-5742811AC38107DDCD43-F80537C58C"],"verification":["TEST-5742811AC38107DDCD43-F80537C58C"]}}
paired_requirement_tests: [{"requirement":"REQ-5742811AC38107DDCD43-R154-01","test":"TEST-5742811AC38107DDCD43-R154-01","status":"NotRun"},{"requirement":"REQ-5742811AC38107DDCD43-R154-02","test":"TEST-5742811AC38107DDCD43-R154-02","status":"NotRun"}]
---

# Contract: tests/integration/governance_authority.rs

**Proposed test source, design only.** Owner: testkit. [P041](../../docs/implementation/279-p041-federated-identity.md) · [P042](../../docs/implementation/280-p042-key-compromise-recovery.md) · [P043](../../docs/implementation/281-p043-dynamic-data-classification.md) · [P044](../../docs/implementation/282-p044-compound-masking.md) · [P045](../../docs/implementation/283-p045-separation-of-approval.md) · [P046](../../docs/implementation/284-p046-retention-and-hold.md) · [P047](../../docs/implementation/285-p047-logical-erasure-evidence.md) · [P048](../../docs/implementation/286-p048-signed-audit-records.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Current governance at restore publication (R067)

Assert the held immutable destination copy survives automatic retention after adoption despite distinct fresh target identity. Require the exact source lineage mapping and registered target hold before releasing old pins; mismatched or missing mapping keeps the target isolated. Ciphertext preservation does not grant normal access.

## Independent integration oracles (R082)

Use same logical record eligible for retention expiry and explicitly held under independently registered exact lineage. Automated retention must not purge while hold is active; old hold handle after rebind cannot substitute target registration. A requester cannot satisfy both required independent approvals merely via multiple sessions.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Explicitly hold asset source version r1 through approved hold proof. Separately authorize r2 and deny destination adoption because mapping covers only r2. Restore staging does not prove r1 preservation under target hold. Emit scope, lineage, held coverage and cleanup refusal, not raw protected data.

## Paired interface R090 · E12

[Integration rule E12](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e12) · [Counterpart](../../tests/integration/protected_media_and_replica_evidence.contract.md).

E12 custody half paired with tests/integration/protected_media_and_replica_evidence: hold source asset R1 and stage destination adopt where original byte digest matches but lineage marker points to R2. Before adoption require exact target hold mapped to original R1 evidence and current policy. Same digest does not prove right record, and inventory mismatch blocks source hold release. Emit source hold and target authority decisions separately.

## Implementation acceptance R095-TESTS-18

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B18 setup: initial lineage r1 under hold H; target stages same bytes at different revision identity r2, with no authorized hold mapping. Stop at adoption finalizer; target remains isolated and source H pin survives. Positive exact mapped lineage requires current authority before adoption and source release. Emit old/new hold identities and move only authorized scoped references; no claim physical erasure.

## End-to-end schedule R099-V06-3

[Implementation schedule V06](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v06) · [Step 1](../../tests/integration/protected_media_and_replica_evidence.contract.md#end-to-end-schedule-r099-v06-1) · [Step 2](../../tests/fault/protected_storage.contract.md#end-to-end-schedule-r099-v06-2). Documentary acceptance only; not executed.

V06 independent observable: wrong-lineage staged target never releases old retention/hold or gains normal read access solely from byte validity. Exact separately qualified mapped R1 target may adopt while proving current policy/hold handling before release of original pin. Compare custody IDs, authority decision, pins and processor-call count independently.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R099-V06-3 keep same qualified custody/adoption target, original R1 hold and exact independent target mapping evidence. Wrong-lineage same bytes must leave original hold/pin intact and deny ordinary target readiness. Capture source release order after qualified adoption in positive clone; unobserved authority or pin transition is Incomplete, not proof of retention or erasure.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require explicit lineage and active governed hold owners at samueldb-governance/src/lineage.rs and samueldb-governance/src/retention.rs, plus the registered target adoption authority. Prepare isolated source/target proof paths before deciding mapped hold and release; restoration reviewers consume same-target scope, hold identity and actual current decision. Missing exact mapped hold or current policy evidence blocks adoption and any original pin release.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R099-V06-3: wrong-lineage staged target is expected not Ready and old R1 hold survives. Reached release/read under same-byte R2 proof is Fail; source pin or target adoption observer absent is Incomplete. Retain independent scope/lineage and current hold proof, resolve any ambiguous target cleanup before refund, rerun a new isolated authorized target under same original evidence.

## Local profile reconciliation R121

[Controlling local design](../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [Per-file source and profile register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Independent governance fixture validates originally authorized restore lineage with an approved hold, changes target scope before adoption and requires current governance check rather than successful preflight reuse. Source pin cannot be released just because a staged target has same bytes. Record current named hold/policy generation, independently admitted lineage mapping and final owner decision in distinct evidence keys.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later governance-specific hold, erasure, trust and approval profiles; no blanket policy qualification from a data fixture. Governance owner must prove exact lineage, current authority and independent hold/approval rules before cleanup/adoption. Missing proof retains holds or isolated target without ordinary readiness. Requalify each control after policy, wrapper, mapping or jurisdiction changes; explicit scope-eligible restore evidence stays separate from erasure certification.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use admitted current scoped proof from samueldb-governance/src/lineage.rs and retention/hold checks from samueldb-governance/src/retention.rs. Synthetic facts do not register target holds, release original custody or approve recovery by equal display/digest. Withheld mapping, changed target scope or missing current release observer keeps original protected obligations and target isolated; report Incomplete for the unobserved control, not erasure or implicit adoption.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP21 held-target worksheet: source r1 pinned by exact hold, staged destination r2 valid bytes but no approved r1→r2 scoped lineage. Independent oracle requires no adopt/readiness or old pin release; exact current mapping and governing target policy form positive control. Preserve scoped custody/hold record identifiers and proof of unchanged source; no key material capture or physical erasure claim. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L1: Contract: tests/integration/governance_authority.rs | Review section |
| Does not own | L1: Contract: tests/integration/governance_authority.rs | Review section |
| Requirements | L6: literal candidate | Review context |
| Invariants | L14: literal candidate | Review context |
| Dependencies | L46: Build prerequisites and handoff R111 | Review section |
| Data model | L14: literal candidate | Review context |
| Interfaces | L16: Implementation handoff R087 | Review section |
| Behaviour | L20: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/governance_authority.rs | Review section |
| Concurrency | L60: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L20: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L52: Failure decisions R115 | Review section |
| Recovery | L52: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L64: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/governance_authority.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-5742811AC38107DDCD43-440AC05233 | 5 | evidence_group |
| TEST-5742811AC38107DDCD43-F3BC1EB494 | 40 | evidence_group |
| TEST-5742811AC38107DDCD43-F80537C58C | 76 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L17–22, Implementation handoff R087; L21: Explicitly hold asset source version r1 through approved hold proof. Separately authorize r2 and deny destination adoption because mapping covers only r2. Restore staging does not prove r1 preservation under target hold. Emit scope, lineage, held coverage and cleanup refusal, not raw protected data. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L71–76, Dependency and authority boundary R129; L75: Use admitted current scoped proof from samueldb-governance/src/lineage.rs and retention/hold checks from samueldb-governance/src/retention.rs. Synthetic facts do not register target holds, release original custody or approve recovery by equal display/digest. Withheld mapping, changed target scope or missing current release observer keeps original protected obligations and target isolated; report Incomplete for the unobserved control, not erasure or implicit adoption.; existing IDs TEST-5742811AC38107DDCD43-F80537C58C | Review applicability and completeness |
| Failure/recovery | L53–58, Failure decisions R115; L57: R099-V06-3: wrong-lineage staged target is expected not Ready and old R1 hold survives. Reached release/read under same-byte R2 proof is Fail; source pin or target adoption observer absent is Incomplete. Retain independent scope/lineage and current hold proof, resolve any ambiguous target cleanup before refund, rerun a new isolated authorized target under same original evidence. | Review applicability and completeness |
| Acceptance evidence | L77–83, Implementation evidence packet R133; L81: VP21 held-target worksheet: source r1 pinned by exact hold, staged destination r2 valid bytes but no approved r1→r2 scoped lineage. Independent oracle requires no adopt/readiness or old pin release; exact current mapping and governing target policy form positive control. Preserve scoped custody/hold record identifiers and proof of unchanged source; no key material capture or physical erasure claim. NotRun.; existing IDs TEST-5742811AC38107DDCD43-F80537C58C | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Governance authority harness checks independent identity, approvals, classification, masking, retention, erasure and audit cases against exact source scope.

Controlling and related design paths: [283-p045-separation-of-approval.md](../../docs/implementation/283-p045-separation-of-approval.md) · [284-p046-retention-and-hold.md](../../docs/implementation/284-p046-retention-and-hold.md) · [285-p047-logical-erasure-evidence.md](../../docs/implementation/285-p047-logical-erasure-evidence.md) · [286-p048-signed-audit-records.md](../../docs/implementation/286-p048-signed-audit-records.md).

### Normative behaviour and paired acceptance

**REQ-5742811AC38107DDCD43-R154-01.** Separate approval roles MUST remain independent across sessions of same principal.

**TEST-5742811AC38107DDCD43-R154-01 (NotRun; verifies REQ-5742811AC38107DDCD43-R154-01).** NotRun: Use same actor A in two authenticated sessions for required independent approvals; assert second cannot satisfy separation, zero change publication.

**REQ-5742811AC38107DDCD43-R154-02.** Current hold obligations MUST survive restore/rebinding and block automated expiry even when copy is old.

**TEST-5742811AC38107DDCD43-R154-02 (NotRun; verifies REQ-5742811AC38107DDCD43-R154-02).** NotRun: Restore an expired object under active exact lineage hold, try using stale source hold handle rather than new target registration; assert no disposal eligibility and intact copy.

### Applicability and remaining decisions

Evidence profiles P041–P048 remain independently qualified; harness cannot create authority.

**Open before D4:** Actual restore mappings, legal policy, publication and audit evidence remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
