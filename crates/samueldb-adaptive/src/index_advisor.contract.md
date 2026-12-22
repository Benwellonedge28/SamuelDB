---
document_id: "SDB-DOC-589E6EEF795AC4CD2517"
title: "Rust contract: crates/samueldb-adaptive/src/index_advisor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/index_advisor.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/index_advisor.contract.md"
implementation_path: "crates/samueldb-adaptive/src/index_advisor.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-589E6EEF795AC4CD2517-C6867AC191","REQ-589E6EEF795AC4CD2517-7DB322AFFE","REQ-589E6EEF795AC4CD2517-R154-01","REQ-589E6EEF795AC4CD2517-R154-02"]
test_ids: ["TEST-589E6EEF795AC4CD2517-1190F25CA0","TEST-589E6EEF795AC4CD2517-E3C1872F0A","TEST-589E6EEF795AC4CD2517-3557EC113F","TEST-589E6EEF795AC4CD2517-R154-01","TEST-589E6EEF795AC4CD2517-R154-02"]
referenced_requirement_ids: ["F52","F74","P071","P080","P099"]
prior_document_sha256: "9c757e9e2c1c1fe03b628b1d39fbc766e39beae3b68beabcc5ca999d481167f6"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b0c4f898d637eccd642149dce1dcee1d1967574a8d635912829ad75d262ca4f7"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-589E6EEF795AC4CD2517-C6867AC191","REQ-589E6EEF795AC4CD2517-7DB322AFFE"],"dependency":["TEST-589E6EEF795AC4CD2517-3557EC113F"],"verification":["TEST-589E6EEF795AC4CD2517-3557EC113F"]}}
paired_requirement_tests: [{"requirement":"REQ-589E6EEF795AC4CD2517-R154-01","test":"TEST-589E6EEF795AC4CD2517-R154-01","status":"NotRun"},{"requirement":"REQ-589E6EEF795AC4CD2517-R154-02","test":"TEST-589E6EEF795AC4CD2517-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-adaptive/src/index_advisor.rs

**Revision 044 P080:** [Candidate refinement](../../../docs/implementation/263-p080-index-rebuild-and-recovery.md). Existing authority remains controlling.

**Revision 041 P071:** [Controlling candidate refinement](../../../docs/implementation/208-p071-online-index-qualification.md); no authority transfer.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/index_advisor.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** Pinned blueprint.  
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

Compare enabled and disabled qualified plans only at same typed semantics/cut classes and grant; measure real coverage, not observed winning rows. A candidate cannot qualify exact constraint enforcement from a query benchmark, and a later catalog dependency invalidates drop authority.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M17-012](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-012).

Record scoped workload shape, generation, key/comparator, cohort and projected read/write/storage cost as advice, not creation authority. Faster reads with missing maintenance or comparator evidence never qualify activation. New index work needs independent admission and proof.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ScopedWorkload and QualifiedKeyContract; output candidate recommendation with expected generation and separate placement/cost caveats. Check read benefit plus mutation overhead under comparable scopes before drafting; never open index-build authority. Fixture: complete comparator/equivalence can yield a proposed index; unknown null/collation semantics block the proposal's actionable status.

## Paired interface R093 · Q08

[Integration rule Q08](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q08) · [Counterpart](../../../crates/samueldb-adaptive/src/lib.contract.md).

Q08 producer for adaptive façade. Return typed scoped index advice only with comparable workload/key contract and expected owner generation; displayable advice and eligible trial are separate states. Fixture: complete evidence can justify advice; unknown comparator means no eligibility to start a shadow.

## Implementation acceptance R096-QUERY-23

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C23 pinned recommendation under repeated observation. Qualified comparable keyed read workload and complete write-cost coverage allow one scoped advisory artifact tied to data/comparator generation G. Change only G on reuse without coherent updated coverage; classify old recommendation no longer current, not safe to launch trial. Record immutable cohort/metrics class and zero active index mutations for both.

## End-to-end schedule R102-Q01-2

[Implementation schedule Q01](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#q01) · [Step 1](../../../crates/samueldb-adaptive/src/prediction.contract.md#end-to-end-schedule-r102-q01-1) · [Step 3](../../../crates/samueldb-adaptive/src/lib.contract.md#end-to-end-schedule-r102-q01-3). Documentary acceptance only; not executed.

Q01 role 2. The qualified optional advisor may consume Q01 forecast only as supplemental context after checking present read/write evidence, key comparator qualification and unchanged g. Positive inputs may yield immutable non-authorizing index advice naming expected generation; control Unknown/mismatched g or absent write cost leaves a non-actionable diagnosis. Do not start a shadow trial or reserve catalog/index writes.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Observe comparable cohort revision, exact key comparator, estimated read/write costs and downstream shadow/activation counters. Independent review declares advice eligible only when key semantics and complete maintenance evidence match the same scope/gen; a fast estimate from unknown comparator or missing write-cost control must not launch any trial. Either implicit build or missing retirement of trial-only inputs blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume exact eligible query comparison and comparable read/write workloads via allowed query/observability/resource ports; do not acquire or create index artifacts. Bind proposal to comparator, scope and expected owner generation, emit advisory to admitted governance/owner route after validating evidence. Unknown comparator, absent maintenance budget or unavailable trial proof yields incomplete advice or refusal, never directory build, active catalog switch or hidden fallback.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Current qualified comparator and complete comparable read/write cohort can produce scoped advice only. Unknown write cost, mismatched semantic space or stale descriptor cannot be promoted based on measured read speed; drop obsolete analysis snapshots without touching live index. Retry with exact refreshed scope/evidence and separate owner trial consent, not a build request from display-only advice.

## Master clause reconciliation R118 M17-013

[Pinned master clause M17-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L923-L923) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m17-013). Reviewed-partial; design only, runtime NotRun.

Index-removal advice must name the retired candidate's current generation, qualified affected alternative(s) and rollback/reader dependencies before comparable load evidence is presented. Zero observed seeks alone does not prove absence of required historical pins, governance retention or rare authorized access. Owner checks unpublication and reclamation independently; recommendation never grants delete or frees held bytes.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later workload advice for individually qualified optional indexes; not first G1-V primary-key reference. Require exact candidate-key/comparator fit, matched read/write maintenance cohorts and known owner generation while showing no index build/activation from advice alone. While gated use only qualified reference read or refusal, not prospective index claims based on missing or synthetic workload metrics.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume approved query/comparator context and measured resource data through allowed query/observability/governance contracts; do not depend directly on index providers or catalog writers to start shadow work. Adaptive can route recommendation only to authorized stage owner; missing parity or comparable proof blocks actionable recommendation, never activates or changes exact key semantics.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

With frozen comparator and authorized feature scope g, provide complete comparable synthetic read/write workload and valid expected index-key descriptor. Independent qualifier approves a proposal basis only, not index creation. Keep read speed favorable but remove comparator/maintenance burden evidence as control: mark insufficient, no shadow. Retain current generation, approved workload labels, exact-key meaning and zero provider build/activation calls.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R127 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R109 | Review section |
| Data model | L14: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | L75: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L77: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R125 | Review section |
| Observability | L65: Implementation sign-off evidence R105 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-adaptive/src/index_advisor.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-589E6EEF795AC4CD2517-C6867AC191 | 16 | requirement_group |
| REQ-589E6EEF795AC4CD2517-7DB322AFFE | 21 | requirement_group |
| TEST-589E6EEF795AC4CD2517-1190F25CA0 | 26 | evidence_group |
| TEST-589E6EEF795AC4CD2517-E3C1872F0A | 65 | evidence_group |
| TEST-589E6EEF795AC4CD2517-3557EC113F | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: Input ScopedWorkload and QualifiedKeyContract; output candidate recommendation with expected generation and separate placement/cost caveats. Check read benefit plus mutation overhead under comparable scopes before drafting; never open index-build authority. Fixture: complete comparator/equivalence can yield a proposed index; unknown null/collation semantics block the proposal's actionable status. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Explain expected model, named thresholds, alternative and rollback; does not itself execute; existing IDs REQ-589E6EEF795AC4CD2517-C6867AC191, REQ-589E6EEF795AC4CD2517-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R127; L100: Consume approved query/comparator context and measured resource data through allowed query/observability/governance contracts; do not depend directly on index providers or catalog writers to start shadow work. Adaptive can route recommendation only to authorized stage owner; missing parity or comparable proof blocks actionable recommendation, never activates or changes exact key semantics.; existing IDs TEST-589E6EEF795AC4CD2517-3557EC113F | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R115; L82: Current qualified comparator and complete comparable read/write cohort can produce scoped advice only. Unknown write cost, mismatched semantic space or stale descriptor cannot be promoted based on measured read speed; drop obsolete analysis snapshots without touching live index. Retry with exact refreshed scope/evidence and separate owner trial consent, not a build request from display-only advice. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R135; L106: With frozen comparator and authorized feature scope g, provide complete comparable synthetic read/write workload and valid expected index-key descriptor. Independent qualifier approves a proposal basis only, not index creation. Keep read speed favorable but remove comparator/maintenance burden evidence as control: mark insufficient, no shadow. Retain current generation, approved workload labels, exact-key meaning and zero provider build/activation calls.; existing IDs TEST-589E6EEF795AC4CD2517-3557EC113F | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-589E6EEF795AC4CD2517-C6867AC191, REQ-589E6EEF795AC4CD2517-7DB322AFFE and existing verification identifiers TEST-589E6EEF795AC4CD2517-3557EC113F are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped query/comparator context, maintenance/read cohorts and owner generation → index advice. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [263-p080-index-rebuild-and-recovery.md](../../../docs/implementation/263-p080-index-rebuild-and-recovery.md) · [208-p071-online-index-qualification.md](../../../docs/implementation/208-p071-online-index-qualification.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired acceptance

**REQ-589E6EEF795AC4CD2517-R154-01.** MUST verify exact typed key/comparator fit and comparable write/read evidence before recommending a qualified candidate

**TEST-589E6EEF795AC4CD2517-R154-01 (NotRun; verifies REQ-589E6EEF795AC4CD2517-R154-01).** Workload key Integer, candidate bytewise order puts 10 before 2; refuse fit even if benchmark faster. (NotRun).

**REQ-589E6EEF795AC4CD2517-R154-02.** MUST bind expected owner generation and keep build/activation authority external

**TEST-589E6EEF795AC4CD2517-R154-02 (NotRun; verifies REQ-589E6EEF795AC4CD2517-R154-02).** Recommend index at g9, catalog now g10, stale proposal cannot start shadow build or activate index; independent owner requalification required. (NotRun).

### Applicability and remaining decisions

Later optional index advice. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
