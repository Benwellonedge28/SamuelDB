---
document_id: "SDB-DOC-0D62788AED7E19FF5F7D"
title: "Rust contract: crates/samueldb-adaptive/src/compression_advisor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/compression_advisor.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/compression_advisor.contract.md"
implementation_path: "crates/samueldb-adaptive/src/compression_advisor.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0D62788AED7E19FF5F7D-9E73E878F3","REQ-0D62788AED7E19FF5F7D-53D0C7ED15","REQ-0D62788AED7E19FF5F7D-R154-01","REQ-0D62788AED7E19FF5F7D-R154-02"]
test_ids: ["TEST-0D62788AED7E19FF5F7D-2B1D6194EB","TEST-0D62788AED7E19FF5F7D-6637840178","TEST-0D62788AED7E19FF5F7D-EB5F2AB0C0","TEST-0D62788AED7E19FF5F7D-R154-01","TEST-0D62788AED7E19FF5F7D-R154-02"]
referenced_requirement_ids: ["F52","F74","P073"]
prior_document_sha256: "0f22616dcf1fbf292cc8f83f5578a795fa4c76e36a087e9259a624380377cac5"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5674a08c39d1a66cdc0c3181083bf367813eee526350283530ede78bdda67beb"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-0D62788AED7E19FF5F7D-9E73E878F3","REQ-0D62788AED7E19FF5F7D-53D0C7ED15"],"dependency":["TEST-0D62788AED7E19FF5F7D-EB5F2AB0C0"],"verification":["TEST-0D62788AED7E19FF5F7D-EB5F2AB0C0"]}}
paired_requirement_tests: [{"requirement":"REQ-0D62788AED7E19FF5F7D-R154-01","test":"TEST-0D62788AED7E19FF5F7D-R154-01","status":"NotRun"},{"requirement":"REQ-0D62788AED7E19FF5F7D-R154-02","test":"TEST-0D62788AED7E19FF5F7D-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-adaptive/src/compression_advisor.rs

**Revision 042 P073:** [Candidate refinement](../../../docs/implementation/224-p073-adaptive-lossless-compression.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/compression_advisor.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Redacted metrics/window and active profile → evidence-qualified reversible proposal

This file operates inside the adaptive boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Explain expected model, named thresholds, alternative and rollback; does not itself execute

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InsufficientEvidence or PolicyDenied; preserve prior runtime

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Input trend with uncertain samples cannot rewrite storage/permission policy
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Comparable adaptive trials and bounded decisions (R079)

Measure actual peak and decode cost including metadata and errors, not compression ratio alone. Losslessness is exact canonical round-trip including required presentation/nullable states under qualified readers. Incompatible old reader prevents activation even if treatment is faster.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input QualifiedCodecCandidates, protected custody requirements and comparable data sample; output immutable lossless recommendation, not active codec. Check canonical roundtrip, bounded decompression and required storage/profile parity before matched comparison. Dispose private sample on refusal. Fixture: byte-identical decode plus compatible cost can qualify recommendation; smaller artifact changing exact scale/profile semantics cannot.

## Paired interface R092 · Q12

[Integration rule Q12](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q12) · [Counterpart](../../../crates/samueldb-adaptive/src/storage_advisor.contract.md).

Q12 producer of optional lossless-compression recommendation evidence for storage_advisor. Bind exact source profile, qualified codec and custody context; compare under equal workloads only after verified roundtrip with resource caps. Fixture: exact roundtrip can produce advice, but smaller bytes with unsupported context or omitted values cannot attest eligible migration.

## Implementation acceptance R094-QUERY-25

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A25 bit-exact roundtrip. Use approved synthetic value stream with exact typed Decimal identity and Null slot. Candidate A restores complete required canonical stream and qualified cost may support advice; candidate B shortens size by mapping Null to zero or changing required type tag, so refuses parity. Retain matched cohort and restored canonical witness protected under scope; no compression activation or destructive migration in either run.

## End-to-end schedule R100-Q08-1

[Implementation schedule Q08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q08) · [Step 2](../../../crates/samueldb-adaptive/src/storage_advisor.contract.md#end-to-end-schedule-r100-q08-2) · [Step 3](../../../crates/samueldb-adaptive/src/rollback.contract.md#end-to-end-schedule-r100-q08-3). Documentary acceptance only; not executed.

Q08 role 1. Compare optional lossless candidate T against qualified baseline using matched protected data and budget. Fixture canonical exact type/Null roundtrips byte-identically where required and bounded decode is proven; output immutable non-authorizing parity evidence. Control smaller T maps Null to zero or weakens custody: reject advice eligibility, dispose private sample.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Collect allowed matched cost cohort, typed canonical roundtrip proof and private artifact disposal counters before advice. Independent decode-and-compare reference verifies original type identity, Null positions and exact payload including protected custody capabilities. Candidate reducing bytes by dropping Null/precision or relaxing admitted protection cannot qualify, and any automatic codec activation from advice or early scratch refund blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Consume approved storage-api capability/custody metadata, authorized scope and bounded trial observations; independently require exact roundtrip parity and matched cost validity before emitting recommendation. Do not link codec or protection implementations merely to broaden capabilities. Unsupported protection, decode budget or omitted semantic type prevents actionable advice; no active codec switch or premature release of trial scratch from recommendation.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Comparable qualified trial with exact typed roundtrip and admitted custody may produce bounded advice; smaller representation mapping Null to zero or requiring unsupported decompression/protection cannot. Drop private trial artifacts only after owned leases return, leave live codec unchanged. Retry requires independently authorized exact codec/custody qualification and budget, never a lossy retry or weakening encryption to achieve performance.

## Master clause reconciliation R118 M17-016

[Pinned master clause M17-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L926-L926) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m17-016). Reviewed-partial; design only, runtime NotRun.

Compare codec allocations and measured cost only after exact canonical decoded value/representation contract and verified worst allowed expansion are qualified for the protected path. A compressed artifact's byte size is not evidence of complete unchanged rows or of equally safe custody; storage owner independently activates bound generation. Incomplete dictionary provenance or mismatched policy leaves current codec authoritative.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later optional lossless compression advice; G1-V carries no durable/active codec switch requirement. Require approved parity oracle on exact typed representations, bounded decoder work and effective custody profile, plus observed zero activation on advice. Requalify every changed codec/protection contract. While gated refuse codec recommendations beyond inert review and never weaken storage protection or precision.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Receive qualified codec/custody capability and exact parity from owner/resource interfaces, not direct dependency on codec backend or protection implementation. Advisory compares eligible protected options without picking active format, while owning provider/catalog publishes separately. Unknown decode bounds, descriptor/custody mismatch or failed roundtrip refuses recommendation as actionable, never a lower-protection fallback.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Compare two scoped synthetic compression samples using independently decoded canonical typed stream containing exact Decimal and explicit Null. Candidate changes neither payload nor custody and may enter comparable advice; control yields smaller bytes but coerces Null to zero or fails exact roundtrip, so must be rejected. Retain qualified profile, roundtrip equality, measured cost labels and tracked private artifact disposal, not active codec authority.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R110 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L37: literal candidate | Review context |
| Determinism | L31: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R114 | Review section |
| Serialization | L31: literal candidate | Review context |
| Compatibility | L81: Release qualification relevance R125 | Review section |
| Observability | L57: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0D62788AED7E19FF5F7D-9E73E878F3 | 14 | requirement_group |
| REQ-0D62788AED7E19FF5F7D-53D0C7ED15 | 19 | requirement_group |
| TEST-0D62788AED7E19FF5F7D-2B1D6194EB | 24 | evidence_group |
| TEST-0D62788AED7E19FF5F7D-6637840178 | 57 | evidence_group |
| TEST-0D62788AED7E19FF5F7D-EB5F2AB0C0 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R087; L38: Input QualifiedCodecCandidates, protected custody requirements and comparable data sample; output immutable lossless recommendation, not active codec. Check canonical roundtrip, bounded decompression and required storage/profile parity before matched comparison. Dispose private sample on refusal. Fixture: byte-identical decode plus compatible cost can qualify recommendation; smaller artifact changing exact scale/profile semantics cannot. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Explain expected model, named thresholds, alternative and rollback; does not itself execute; existing IDs REQ-0D62788AED7E19FF5F7D-9E73E878F3, REQ-0D62788AED7E19FF5F7D-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R127; L92: Receive qualified codec/custody capability and exact parity from owner/resource interfaces, not direct dependency on codec backend or protection implementation. Advisory compares eligible protected options without picking active format, while owning provider/catalog publishes separately. Unknown decode bounds, descriptor/custody mismatch or failed roundtrip refuses recommendation as actionable, never a lower-protection fallback.; existing IDs TEST-0D62788AED7E19FF5F7D-EB5F2AB0C0 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R114; L74: Comparable qualified trial with exact typed roundtrip and admitted custody may produce bounded advice; smaller representation mapping Null to zero or requiring unsupported decompression/protection cannot. Drop private trial artifacts only after owned leases return, leave live codec unchanged. Retry requires independently authorized exact codec/custody qualification and budget, never a lossy retry or weakening encryption to achieve performance. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R135; L98: Compare two scoped synthetic compression samples using independently decoded canonical typed stream containing exact Decimal and explicit Null. Candidate changes neither payload nor custody and may enter comparable advice; control yields smaller bytes but coerces Null to zero or fails exact roundtrip, so must be rejected. Retain qualified profile, roundtrip equality, measured cost labels and tracked private artifact disposal, not active codec authority.; existing IDs TEST-0D62788AED7E19FF5F7D-EB5F2AB0C0 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-0D62788AED7E19FF5F7D-9E73E878F3, REQ-0D62788AED7E19FF5F7D-53D0C7ED15 and existing verification identifiers TEST-0D62788AED7E19FF5F7D-EB5F2AB0C0 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped measured codec profile and authorized exact-parity/custody evidence → compression proposal. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [224-p073-adaptive-lossless-compression.md](../../../docs/implementation/224-p073-adaptive-lossless-compression.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md).

### Normative behaviour and paired acceptance

**REQ-0D62788AED7E19FF5F7D-R154-01.** MUST require typed lossless parity and bounded decode evidence, independently of byte savings

**TEST-0D62788AED7E19FF5F7D-R154-01 (NotRun; verifies REQ-0D62788AED7E19FF5F7D-R154-01).** Candidate 40 bytes vs baseline 100 loses Integer precision above 2^128; refuse despite lower size. (NotRun).

**REQ-0D62788AED7E19FF5F7D-R154-02.** MUST not activate codec on recommendation, and exclude ineligible custody profile

**TEST-0D62788AED7E19FF5F7D-R154-02 (NotRun; verifies REQ-0D62788AED7E19FF5F7D-R154-02).** Same decoded values and sufficient budget but candidate lacks current protected custody permission; no active codec switch, retain old profile. (NotRun).

### Applicability and remaining decisions

Later optional lossless codec advice. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
