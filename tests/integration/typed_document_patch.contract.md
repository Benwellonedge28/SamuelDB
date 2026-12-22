---
document_id: "SDB-DOC-CCA899B3D4010F7AB66E"
title: "Contract: tests/integration/typed_document_patch.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "tests/integration/typed_document_patch.rs"
contract_level: 5
design_path: "tests/integration/typed_document_patch.contract.md"
implementation_path: "tests/integration/typed_document_patch.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CCA899B3D4010F7AB66E-R153-01","REQ-CCA899B3D4010F7AB66E-R153-02"]
test_ids: ["TEST-CCA899B3D4010F7AB66E-17CB705FB6","TEST-CCA899B3D4010F7AB66E-9A4EC0A2BE","TEST-CCA899B3D4010F7AB66E-BE6F09720D","TEST-CCA899B3D4010F7AB66E-R153-01","TEST-CCA899B3D4010F7AB66E-R153-02"]
referenced_requirement_ids: ["P032"]
prior_document_sha256: "5be495bd510442f136694e4708ad71d501f464a4efbd5c52566d4d28e2325c33"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a7c19e984b93e659bfb902a102d8e5a2eff7deaa157dd5bb1dd263213243614b"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-CCA899B3D4010F7AB66E-BE6F09720D"],"verification":["TEST-CCA899B3D4010F7AB66E-BE6F09720D"]}}
paired_requirement_tests: [{"requirement":"REQ-CCA899B3D4010F7AB66E-R153-01","test":"TEST-CCA899B3D4010F7AB66E-R153-01","status":"NotRun"},{"requirement":"REQ-CCA899B3D4010F7AB66E-R153-02","test":"TEST-CCA899B3D4010F7AB66E-R153-02","status":"NotRun"}]
---

# Contract: tests/integration/typed_document_patch.rs

**Proposed Safe Rust test source, not implemented.** Owner: testkit. [Controlling acceptance](../../docs/implementation/206-p032-exact-document-patch.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Independent fixtures
Verify exact path and Missing semantics, private staging, final-step atomicity and scoped idempotency. Include negative, interruption and recovery cases in the controlling design; assert no unauthorized output, duplicate effect or unaccounted resource where relevant.

## Independent boundary fixtures (R080)

Insert an array member at index 0, shifting a protected existing member to 1. Where destination authorization denies the shift, outcome leaves revision unchanged. Include exact member name "0" versus array index 0 and Set NULL versus Remove.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

A document holds map member `0`=7 and array item 0=8 on distinct exact paths. Stage typed Member replacement and typed Index removal in same candidate, then deny affected array location when destination policy changes before commit. Both old values remain; correct authorization at same expected version commits both with one new revision. Record exact typed paths, revision, policy fence and atomic receipt count.

## Paired interface R092 · V09

[Integration rule V09](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v09) · [Counterpart](../../examples/document/src/main.contract.md).

V09 atomic-effect half paired with document example: patch document at expected R6, testing exact Member named 0 and distinct Array Index(0), then Remove with exact typed location. Positive maps map-member replacement and array removal to one new revision; stale R6 after competing publication refuses whole bundle. Compare admitted typed paths, stage outcomes and committed version separately.

## Implementation acceptance R094-TESTS-23

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A23 condition: qualified exact Member setting x=2, Index removal from same expected revision R7. Interrupt after first private stage then deny current authorization to affected array index. No revision, receipt or first-member effect publishes; drain candidate stages. Qualified positive preserves old pin while new authorized state shows both changes. Emit field/array semantic outcome, scope and revision fence without hidden key names.

## End-to-end schedule R100-V04-2

[Implementation schedule V04](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v04) · [Step 1](../../tests/integration/temporal_and_spatial_profiles.contract.md#end-to-end-schedule-r100-v04-1) · [Step 3](../../examples/document/src/main.contract.md#end-to-end-schedule-r100-v04-3). Documentary acceptance only; not executed.

V04 controlled fault: for separate admitted document control, stage exact typed metadata patch on document R1; then advance its revision by independently approved write before final publication. Stale proposal cannot publish a partial document effect. Keep temporal correction fixture isolated and separately test current exact slice/epoch before its own commit. Discard exclusively owned staging and preserve original historic pins; no cross-profile atomicity assumption. Scenario NotRun.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R100-V04-2 preserve same exact authorized patch-target profile, immutable staged R1 intent and observed independent competing revision before final publication. Compare whole typed document and original pin/reference independently; stale proposal must add neither partial field nor revision. Missing authority ordering or private cleanup observation yields Incomplete; temporal fixture remains separate.

## Build prerequisites and handoff R112

[Design review rules](../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Wire separately admitted P032 only after samueldb-model/src/document/path.rs and samueldb-model/src/document/update.rs expose typed path/shape ownership, and samueldb-transaction/src/commit.rs proves current expected document revision at final publication. Freeze independent original/new descriptor fixtures before staged effects; document conformance consumes exact comparison/revision evidence rather than a patcher's success string. Missing affected-index fence or revision check blocks signoff; no implied bitemporal composite transaction.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R100-V04-2: after competing revision advances original R1, qualified stale patch refuses all typed member/index effects. Reached partial document or receipt from its stage is Fail. Missing actual revision change, affected-index policy or final effect-count observation is Incomplete. Preserve immutable draft/original/competing revision witness, drain abandoned candidate then rerun named conflict, not auto-rebase.

## Master clause reconciliation R119 M42-005

[Pinned master clause M42-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2844-L2844) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m42-005). Reviewed-partial; design only, runtime NotRun.

For qualified concurrent-writer use at one exact document revision, stage two disjoint member patches by separate authorized actors under one expected R. Independent oracle requires at most one publishes at R; other cannot override due to disjoint paths without the profile's explicit rebase and revalidation. Include serial control yielding both under refreshed basis, preserve exact original path authority and distinguish candidate work from publish count.

## Release qualification relevance R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later P032 exact typed document patch; G1-V supports only its typed core operations. Model/transaction owners must independently establish path/affected-region authority, expected revision and atomic publication trace. Absent permission or stale generation refuses the whole applied effect and retains no publicly visible intermediate. Requalify altered schema/path policy or revision handling; compatible JSON rendering alone cannot enable patch.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Fixture exact paths use samueldb-model/src/document/path.rs and typed revision staging through samueldb-model/src/document/update.rs, then current authority via samueldb-transaction/src/commit.rs. A test must not manually patch live document or use JSON-text leaf equivalence to authorize wrong path. Missing current revision/affected-region verification prevents publication; unobserved stop or staged cleanup is Incomplete.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ21 patch worksheet: at R7 stage Member named 0=9 and remove nested Index(0) from [8,10]. Deny shifted destination index at final scoped validation, require both original locations intact. Positive new revision shows 9 and [10] together under exact approval. Retain expected revision, permitted path set and authoritative effect count; no JSON default conflating member and index. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L28: literal candidate | Review context |
| Ownership | L66: Dependency and authority boundary R130 | Review section |
| Does not own | L8: Independent boundary fixtures (R080) | Review section |
| Requirements | L40: literal candidate | Review context |
| Invariants | L70: literal candidate | Review context |
| Dependencies | L42: Build prerequisites and handoff R112 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R086 | Review section |
| Behaviour | L28: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/typed_document_patch.rs | Review section |
| Concurrency | L16: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L40: literal candidate | Review context |
| Resource safety | L6: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R116 | Review section |
| Recovery | L48: Failure decisions R116 | Review section |
| Serialization | L46: literal candidate | Review context |
| Compatibility | L60: Release qualification relevance R126 | Review section |
| Observability | L36: Implementation sign-off evidence R104 | Review section |
| Testing | L1: Contract: tests/integration/typed_document_patch.rs | Review section |
| Acceptance criteria | L24: Implementation acceptance R094-TESTS-23 | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-CCA899B3D4010F7AB66E-17CB705FB6 | 5 | evidence_group |
| TEST-CCA899B3D4010F7AB66E-9A4EC0A2BE | 36 | evidence_group |
| TEST-CCA899B3D4010F7AB66E-BE6F09720D | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–18, Implementation handoff R086; L17: A document holds map member `0`=7 and array item 0=8 on distinct exact paths. Stage typed Member replacement and typed Index removal in same candidate, then deny affected array location when destination policy changes before commit. Both old values remain; correct authorization at same expected version commits both with one new revision. Record exact typed paths, revision, policy fence and atomic receipt count. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L67–72, Dependency and authority boundary R130; L71: Fixture exact paths use samueldb-model/src/document/path.rs and typed revision staging through samueldb-model/src/document/update.rs, then current authority via samueldb-transaction/src/commit.rs. A test must not manually patch live document or use JSON-text leaf equivalence to authorize wrong path. Missing current revision/affected-region verification prevents publication; unobserved stop or staged cleanup is Incomplete.; existing IDs TEST-CCA899B3D4010F7AB66E-BE6F09720D | Review applicability and completeness |
| Failure/recovery | L49–54, Failure decisions R116; L53: R100-V04-2: after competing revision advances original R1, qualified stale patch refuses all typed member/index effects. Reached partial document or receipt from its stage is Fail. Missing actual revision change, affected-index policy or final effect-count observation is Incomplete. Preserve immutable draft/original/competing revision witness, drain abandoned candidate then rerun named conflict, not auto-rebase. | Review applicability and completeness |
| Acceptance evidence | L73–79, Implementation evidence packet R132; L77: VQ21 patch worksheet: at R7 stage Member named 0=9 and remove nested Index(0) from [8,10]. Deny shifted destination index at final scoped validation, require both original locations intact. Positive new revision shows 9 and [10] together under exact approval. Retain expected revision, permitted path set and authoritative effect count; no JSON default conflating member and index. NotRun.; existing IDs TEST-CCA899B3D4010F7AB66E-BE6F09720D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Independent P032 test compares exact path segment kinds, pinned document revision, staged updates, current scope and effect count. Detect omitted field, explicit Null and Delete independently, verify JSON interchange cannot replace typed path semantics.

Controlling and related design paths: [206-p032-exact-document-patch.md](../../docs/implementation/206-p032-exact-document-patch.md) · [optional.contract.md](../../crates/samueldb-types/src/optional.contract.md) · [model.md](../../docs/implementation/crates/model.md).

### Normative behaviour and paired acceptance

**REQ-CCA899B3D4010F7AB66E-R153-01.** MUST preserve exact Member versus Index path identity and atomic typed patch under pinned expected revision; invalid or denied destination leaves all original locations intact. Do not substitute a JSON-default field, wildcard path or shift index without changed revision validation.

**TEST-CCA899B3D4010F7AB66E-R153-01 (NotRun; verifies REQ-CCA899B3D4010F7AB66E-R153-01).** At R7 stage Member named 0=9 and remove nested Index(0) from [8,10]. Deny shifted destination index at final scope validation; original member and original [8,10] both intact. Positive same authorized revision yields 9 and [10] together with one effect.

**REQ-CCA899B3D4010F7AB66E-R153-02.** MUST distinguish explicit Null, structural Missing and removal under qualified patch profile, and revalidate authorization/version before publication. Replayed same authorized identity follows owning transaction receipt rules; changed digest may not reuse identity.

**TEST-CCA899B3D4010F7AB66E-R153-02 (NotRun; verifies REQ-CCA899B3D4010F7AB66E-R153-02).** Set nullable member a to Null then compare independent lookup with absent member b; then remove a in a separate qualified mutation. Distinct states and counts. Change expected revision while paused before publish: stale candidate refused with previous document unchanged; no fresh hidden write.

### Applicability and remaining decisions

Patch test verifies document/transaction owners, not parser defaults, path fallbacks or G1-V unsupported document writes.

**Open before D4:** Actual qualified P032 typed document adapter, exact path constraints, resource and effect counters NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
