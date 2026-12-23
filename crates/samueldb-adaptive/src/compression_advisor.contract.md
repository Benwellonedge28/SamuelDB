---
document_id: "SDB-DOC-0D62788AED7E19FF5F7D"
title: "Rust contract: crates/samueldb-adaptive/src/compression_advisor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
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
requirement_ids: ["REQ-0D62788AED7E19FF5F7D-9E73E878F3","REQ-0D62788AED7E19FF5F7D-53D0C7ED15","REQ-0D62788AED7E19FF5F7D-R154-01","REQ-0D62788AED7E19FF5F7D-R154-02","REQ-0D62788AED7E19FF5F7D-R193-01","REQ-0D62788AED7E19FF5F7D-R195-01","REQ-0D62788AED7E19FF5F7D-R196-01","REQ-0D62788AED7E19FF5F7D-R233-01"]
test_ids: ["TEST-0D62788AED7E19FF5F7D-2B1D6194EB","TEST-0D62788AED7E19FF5F7D-6637840178","TEST-0D62788AED7E19FF5F7D-EB5F2AB0C0","TEST-0D62788AED7E19FF5F7D-R154-01","TEST-0D62788AED7E19FF5F7D-R154-02","TEST-0D62788AED7E19FF5F7D-R193-01","TEST-0D62788AED7E19FF5F7D-R195-01","TEST-0D62788AED7E19FF5F7D-R196-01","TEST-0D62788AED7E19FF5F7D-R233-01"]
referenced_requirement_ids: ["F52","F74","P073"]
prior_document_sha256: "0f22616dcf1fbf292cc8f83f5578a795fa4c76e36a087e9259a624380377cac5"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7bbe71f1be3e6df793ea311b86d234fa9aec3f821c30cf197dca7b73ce8df1bf"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-0D62788AED7E19FF5F7D-9E73E878F3","REQ-0D62788AED7E19FF5F7D-53D0C7ED15"],"dependency":["TEST-0D62788AED7E19FF5F7D-EB5F2AB0C0"],"verification":["TEST-0D62788AED7E19FF5F7D-EB5F2AB0C0"]}}
paired_requirement_tests: [{"requirement":"REQ-0D62788AED7E19FF5F7D-R154-01","test":"TEST-0D62788AED7E19FF5F7D-R154-01","status":"NotRun"},{"requirement":"REQ-0D62788AED7E19FF5F7D-R154-02","test":"TEST-0D62788AED7E19FF5F7D-R154-02","status":"NotRun"},{"requirement":"REQ-0D62788AED7E19FF5F7D-R193-01","test":"TEST-0D62788AED7E19FF5F7D-R193-01","status":"NotRun"},{"requirement":"REQ-0D62788AED7E19FF5F7D-R195-01","test":"TEST-0D62788AED7E19FF5F7D-R195-01","status":"NotRun"},{"requirement":"REQ-0D62788AED7E19FF5F7D-R196-01","test":"TEST-0D62788AED7E19FF5F7D-R196-01","status":"NotRun"},{"requirement":"REQ-0D62788AED7E19FF5F7D-R233-01","test":"TEST-0D62788AED7E19FF5F7D-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Choose qualified candidate codecs, permitted custody and evidence-backed resource accounting."}
r195_review: {"disposition":"D4 candidate bounded read-only advisory-local scope; owner approval pending","remaining_gate":"Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["ADVISORY-LOCAL1: D4 scoped; runtime NotRun"]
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


## Revision 193 — Remaining source-companion contract reconciliation

A lossless comparison holds the logical corpus, codec/profile versions, exact decoded values and reference error outcomes invariant. Include dictionary/index/framing overhead in total retained bytes and peak staging separately. Compute delta only for complete paired corpus; no saving if one side omitted an object. Candidate may not replace original encoded representation until the designated owner qualifies it.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [224-p073-adaptive-lossless-compression.md](../../../docs/implementation/224-p073-adaptive-lossless-compression.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md).

**REQ-0D62788AED7E19FF5F7D-R193-01.** A proposal MUST compare fully accounted encoded corpus sizes and preserve exact decoding including canonical precision.

**TEST-0D62788AED7E19FF5F7D-R193-01 (NotRun; verifies REQ-0D62788AED7E19FF5F7D-R193-01).** Baseline payload 120 + framing 10=130; candidate payload 90 + framing 50=140. Reject storage-saving claim despite smaller payload; if any reference object missing, report incomparable rather than 140 estimate. No codec-switch action.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Choose qualified candidate codecs, permitted custody and evidence-backed resource accounting..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

AdviseCodec(trial exact fixture ID/codec version/dictionary evidence,baseline and candidate complete fixed sample cohorts,approved constraints,grant)→Advisory. Every expected sample must carry successful independent exact logical decode parity, supported retained-reader/restore evidence, measured payload, frame and dictionary overhead, required work/peak memory; incomplete, timeout, changed corpus, revoked dictionary or parity mismatch veto. Sum actual stored bytes in checked u128 for one shared horizon/corpus, charge overhead exactly once by distinct allocated dictionary identity, never subtract imagined reclaim. Favorable iff candidate total smaller and all declared time/peak/reader constraints hold. No codec activation.

**ADVISORY-LOCAL1** — first bounded read-only synthetic cohort advisory, proposed default-off selector adaptive-local1. Inputs are complete immutable synthetic evidence fixtures supplied through admitted local caller, not live telemetry, query, storage, governance, registry or authorization provider jobs. Exact scope witness = (fixture source identity, tenant/purpose, metric and unit identities, profile, catalog/policy/topology/meter epochs, window/owner generation); use full identity equality, not display names. Fixture proof is non-authorizing and never substitutes for actual live owner authority. All decision inputs include original current RequestGrant, admitted purpose/current policy snapshot and immutable expected evidence set. Authority/scope/profile/current grant and stop before private inspection, no authority lookup by identifier. Input IDs fixed 16-byte opaque fixture coordinates, generation/window ordinals checked u64 in this synthetic source (exhaustion refuses, no wrap or production identity assignment). Observed count/byte/time metric values u64 only in this local typed meter representation, no imposed business or logical data size cap; source can refuse if actual measurement exceeds representation. Aggregate counts and metric sums checked u128; for this x86_64 target finite input extent is native usize, convert to u64 after proof; product of two u64 fits u128. Signed differences use i128 when both u64; aggregate signed differences only when checked. For exact ratios use (u64 numerator,u64 positive denominator), compare cross products in u128; if terms require larger representation in this cell, return ResourceExhausted or unqualified measurement, never float/truncate. No Numeric edge. Intermediate work/allocations separately charged before use; immutable borrowed inputs, explicit fallible owned copies measured backing with original RetainedTicket and ChargedBuffer; no infallible allocating Clone. Deterministic serial order by predeclared ordinal or exact fixture identity comparison. Retire partial state and settle tickets before refund; final whole advisory result rechecks granted scope/stop, no hidden callback/effect. Private output disposition classes: incomplete evidence (not false), scoped denied/unsupported via existing G1vError semantics, qualified recommendation/measurement/eligibility, never activation. Public registry, persistence, durable episodes, signed receipt, actual trial execution or rollback outside. No external wire format or private data disclosure. Synthetic fixture only.

Exact selected software graph: existing Adaptive lib.rs + all 14 listed existing source roles anomaly, cache_advisor, compression_advisor, controllers, index_advisor, intelligence, observation, partition_advisor, policy, prediction, recommendation, rollback, storage_advisor, workload. Adaptive direct normal edges Resource and Error (both g1-v defaults off); Resource→Error; Error→none. No other allowed ceiling edge selected, dev/build/proc-macro/external none. Existing native x86_64-unknown-linux-gnu edition2021 lib target, private same-module unit fixtures, no new source path or actual manifest. Resource g1-v roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error g1-v roles diagnostic, error, error_category, error_code, error_context, lib, result; 15+8+7=30 exact roles. No live adapter, owner-action dispatch or consumer needed by this local design.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [326-r048-adaptive-contract.md](../../../docs/implementation/326-r048-adaptive-contract.md) · [401-r059-adaptive-implementation-handoff.md](../../../docs/implementation/401-r059-adaptive-implementation-handoff.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [397-r059-adaptive-storage-contract.md](../../../docs/implementation/397-r059-adaptive-storage-contract.md).

**REQ-0D62788AED7E19FF5F7D-R195-01.** Codec advice MUST compare complete checked actual stored totals including dictionary/framing plus independently verified exact decode and retained-reader evidence.

**TEST-0D62788AED7E19FF5F7D-R195-01 (NotRun; verifies REQ-0D62788AED7E19FF5F7D-R195-01).** AL09 baseline100+10=110, candidate60+25+20=105 with exact parity and complete reader witnesses gives 5-byte saving advice. Candidate60+25+30=115 no saving. Missing small-block stratum veto regardless ratio. Rust NotRun.

**Design handoff disposition:** D4 candidate bounded read-only advisory-local scope; owner approval pending.

**Remaining gate:** Owner approval of ADVISORY-LOCAL1 exact local synthetic scope. Actual providers, durable telemetry, auth and action/rollback execution require independent owner qualifications; actual graph and Rust acceptance NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-adaptive/src/compression_advisor.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): ADVISORY-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-0D62788AED7E19FF5F7D-R196-01.** Preserve exact approved role crates/samueldb-adaptive/src/compression_advisor.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-0D62788AED7E19FF5F7D-R196-01 (NotRun; verifies REQ-0D62788AED7E19FF5F7D-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-adaptive/src/compression_advisor.contract.md membership and scope ADVISORY-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R233 exact private ADVISORY-LOCAL1 implementation candidate

**REQ-0D62788AED7E19FF5F7D-R233-01.** Complete expected sample identity/stratum and independent exact logical/retained-reader byte parity; checked measured payload/framing/dictionary total once per exact dictionary identity, peak/work constraints and no activation. All applicable operations remain original-scope synthetic evidence only, with admitted resource work/backing and cancellation/refusal, no live provider authority or physical outcome. Earlier design text and profile exclusions are preserved.

**TEST-0D62788AED7E19FF5F7D-R233-01 (NotRun in this documentary register; separate local execution evidence).** AL09 measured 110 versus 105 gives eligible 5-byte savings, 115 no saving, wrong parity or missing population unknown. Verify selected actual source and default-off graph separately, no production qualification.
