---
document_id: "SDB-DOC-065486E69A534985B72F"
title: "Contract: crates/samueldb-composition/src/profile/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-composition/src/profile/mod.rs"
contract_level: 4
design_path: "crates/samueldb-composition/src/profile/mod.contract.md"
implementation_path: "crates/samueldb-composition/src/profile/mod.rs"
parent_contract: "docs/implementation/crates/composition.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-065486E69A534985B72F-R153-01","REQ-065486E69A534985B72F-R153-02","REQ-065486E69A534985B72F-R160-01","REQ-065486E69A534985B72F-R235-01"]
test_ids: ["TEST-065486E69A534985B72F-88F5CC3D8B","TEST-065486E69A534985B72F-EE18F1FF61","TEST-065486E69A534985B72F-R153-01","TEST-065486E69A534985B72F-R153-02","TEST-065486E69A534985B72F-R160-01","TEST-065486E69A534985B72F-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "8dec08276f40d4e128a33a4dd7c76750d8ac19b107ac63ede80fec74d9717aa5"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "09abdaa1a7575be45fefb7a8ddc105d8d4246b2b902522260e1764f045964e9a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-065486E69A534985B72F-EE18F1FF61"],"verification":["TEST-065486E69A534985B72F-EE18F1FF61"]}}
paired_requirement_tests: [{"requirement":"REQ-065486E69A534985B72F-R153-01","test":"TEST-065486E69A534985B72F-R153-01","status":"NotRun"},{"requirement":"REQ-065486E69A534985B72F-R153-02","test":"TEST-065486E69A534985B72F-R153-02","status":"NotRun"},{"requirement":"REQ-065486E69A534985B72F-R160-01","test":"TEST-065486E69A534985B72F-R160-01","status":"NotRun"},{"requirement":"REQ-065486E69A534985B72F-R235-01","test":"TEST-065486E69A534985B72F-R235-01","status":"NotRun"}]
---

# Contract: crates/samueldb-composition/src/profile/mod.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: composition. [Crate design](../../../../docs/implementation/crates/composition.md) and [Safe Rust policy](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
profile policy facade.

## Behavior and failure contract
Carry the caller’s required and optional capabilities and requested profile without accepting engine defaults implicitly or reclassifying handoff evidence.

## Required verification
Explicit volatile request can proceed under separate grant; durable request missing capability remains unsupported. Do not return success on an unsupported mode or when evidence is missing.

## Sealed profile wiring and provider boundaries (R080)

Separate stable profile identifiers from mutable deployment preferences. Expose profile definitions with mandatory role dependencies and explicit optional gaps, never infer behavior from package features or role count. Test disabling a prerequisite: the named profile refuses rather than becoming a nameless weaker profile.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ProfilePlan accepts exact profile identifier, coherent requested guarantee bundle and approved dependency contracts. Enforce mandatory roles as a conjunction; optional absence is explicit. Test disabling required terminal proof refuses a durable candidate; it cannot mutate a selected profile into a volatile fallback. The composition crate remains optional wiring where direct G1-V injection applies.

## Paired interface R092 · R01

[Integration rule R01](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r01) · [Counterpart](../../../../crates/samueldb-core/src/database_builder.contract.md).

R01 consumer of core/src/database_builder: match intent's exact required-role set and deployment posture before creating scoped assembly evidence. No configuration preference may mark a required barrier as optional. Positive explicit G1-V direct-port fixture uses no persistence; a durable candidate lacking this measure refuses at admission. Keep this assembly path optional for direct deterministic injection.

## Implementation acceptance R097-ROOT-03

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D03. Stage explicit requested tuple with exact data + volatile write + absent optional media reader. Verify absence shown separately from supported typed operations; do not load another media provider by default. Swap explicitly required media edition to unseen value; full required bundle refuses, closing privately probed scopes without affecting separate current engine. Fixture counters verify that no activation follows solely from successful configuration parse.

## End-to-end schedule R101-T01-2

[Implementation schedule T01](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t01) · [Step 1](../../../../crates/samueldb-core/src/version.contract.md#end-to-end-schedule-r101-t01-1) · [Step 3](../../../../crates/samueldb-composition/src/builder.contract.md#end-to-end-schedule-r101-t01-3). Documentary acceptance only; not executed.

T01 · Step 2 of 3. Carry only the accepted exact named profile and the currently qualified capability tuple. Offer a stale tuple from an otherwise equivalent version after negotiation; it cannot form a usable profile or be reclassified as D1C. Check that omitted optional capabilities are not passed as granted.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

At R101-T01 check declared required/optional capabilities, source qualification tuple and profile choice before construction. Feed a stale but equal-looking version tuple; independently observe zero admissions and no fallback. A correctly shaped tuple is not authorization and an absent optional port cannot be recorded as enabled.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

The host submits explicit profile demand; require a source qualification tuple from platform identifying target, generation and capabilities before separating required features from optional availability. Hand negotiation the frozen profile input without instantiating providers. Stale equal-looking tuples or absent required proof stop the path; optional absence cannot be marked enabled.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Explicit demand and one current source qualification tuple permit negotiation to distinguish required from optional capabilities. A stale equal-looking tuple or omitted required proof stops before factory entry and cannot enable an absent optional port. Discard private profile scratch and retry only with a new coherent matching generation and declared profile, without substituting an eligible-looking neighboring profile.

## Master clause reconciliation R118 M14-054

[Pinned master clause M14-054](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L767-L767) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-054). Reviewed-partial; design only, runtime NotRun.

Treat consistency guarantees as typed current eligibility, publication/retry and read-cut behavior rather than a string label. If the exact read/write or network-partition behavior has not been qualified for the active request, refuse the requirement explicitly. Carry hard exclusions into composition, so successful local initialization cannot be described as distributed or durable readiness.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Freeze exact first G1-V volatile read/write and retry requirements before construction; do not describe that local eligibility as later durability/distributed consistency. A stale or substituted qualification tuple, unsupported required cut or unverified network-partition claim blocks admission. Leave the implicated profile unavailable pending fresh exact evidence; do not weaken its named guarantee or route to another profile.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Compose typed required and optional profile evidence from already permitted registry/config/platform/core seams. Do not depend on languages, server, transaction or concrete storage to silently enable a feature a profile fails to qualify; the host supplies exact capability inputs. A well-formed config with missing owners remains unadopted.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-W05: Compare separate explicit G1-V and D1C evaluation requests against the same fixture port inventory. The authoritative registry/profile requirements define the exact scope, with D1C unqualified absent its host and barrier proofs. Retain both evaluation traces and reject default reinterpretation of the explicit durable request.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L82: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L16: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R110 | Review section |
| Data model | L34: literal candidate | Review context |
| Interfaces | L5: Interface and authority | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L18: Implementation handoff R087 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L64: literal candidate | Review context |
| Determinism | L28: literal candidate | Review context |
| Resource safety | L56: literal candidate | Review context |
| Security | L46: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L54: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R124 | Review section |
| Observability | L42: Implementation sign-off evidence R106 | Review section |
| Testing | L11: Required verification | Review section |
| Acceptance criteria | L30: Implementation acceptance R097-ROOT-03 | Review section |
| Traceability | L9: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-065486E69A534985B72F-88F5CC3D8B | 42 | evidence_group |
| TEST-065486E69A534985B72F-EE18F1FF61 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/composition.md](../../../../docs/implementation/crates/composition.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R087; L23: ProfilePlan accepts exact profile identifier, coherent requested guarantee bundle and approved dependency contracts. Enforce mandatory roles as a conjunction; optional absence is explicit. Test disabling required terminal proof refuses a durable candidate; it cannot mutate a selected profile into a volatile fallback. The composition crate remains optional wiring where direct G1-V injection applies. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R128; L77: Compose typed required and optional profile evidence from already permitted registry/config/platform/core seams. Do not depend on languages, server, transaction or concrete storage to silently enable a feature a profile fails to qualify; the host supplies exact capability inputs. A well-formed config with missing owners remains unadopted.; existing IDs TEST-065486E69A534985B72F-EE18F1FF61 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R115; L59: Explicit demand and one current source qualification tuple permit negotiation to distinguish required from optional capabilities. A stale equal-looking tuple or omitted required proof stops before factory entry and cannot enable an absent optional port. Discard private profile scratch and retry only with a new coherent matching generation and declared profile, without substituting an eligible-looking neighboring profile. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R134; L83: R134-W05: Compare separate explicit G1-V and D1C evaluation requests against the same fixture port inventory. The authoritative registry/profile requirements define the exact scope, with D1C unqualified absent its host and barrier proofs. Retain both evaluation traces and reject default reinterpretation of the explicit durable request.; existing IDs TEST-065486E69A534985B72F-EE18F1FF61 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Explicit requested profile plus mandatory/optional guarantees -> typed profile request and plan facade.

Controlling and related design paths: [composition.md](../../../../docs/implementation/crates/composition.md) · [negotiation.contract.md](negotiation.contract.md) · [readiness.contract.md](../readiness.contract.md).

### Normative behaviour and paired acceptance

**REQ-065486E69A534985B72F-R153-01.** Profile facade MUST preserve required guarantee conjunction when passing profile requirements to negotiation.

**TEST-065486E69A534985B72F-R153-01 (NotRun; verifies REQ-065486E69A534985B72F-R153-01).** NotRun: Request durability plus exclusive fencing; offer durable capability but no fence; facade never emits reduced valid plan.

**REQ-065486E69A534985B72F-R153-02.** Profile facade MUST keep explicitly requested volatile profile separate from unsupported durable request.

**TEST-065486E69A534985B72F-R153-02 (NotRun; verifies REQ-065486E69A534985B72F-R153-02).** NotRun: With no durable evidence, request D1C and separately request approved volatile profile; first refused, latter eligible only under its own grant.

### Applicability and remaining decisions

Profile policy selection is not provider proof, ordinary readiness or live conversion.

**Open before D4:** Concrete profile IDs and host support remain governed by the parent qualified profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Select profile/mod and negotiation only. D1C-ID1 is a separate explicit candidate entry, not an option spelling for D1C mode 2 or a default. Intent is inert, no imports of config/index or durable owner implementations.

Controlling design references: [negotiation.contract.md](negotiation.contract.md) · [lib.contract.md](../lib.contract.md) · [Cargo.toml.contract.md](../../../../Cargo.toml.contract.md).

**REQ-065486E69A534985B72F-R160-01.** MUST keep each requested profile and mode distinct in the inert profile descriptor.

**TEST-065486E69A534985B72F-R160-01 (NotRun; verifies REQ-065486E69A534985B72F-R160-01).** Proposed NotRun: create mode-2 and mode-3 profile descriptors with equal display labels; their profile identities remain distinct and neither activates.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.

## Revision 235 — Exact requested profile and config generation

**REQ-065486E69A534985B72F-R235-01.** ProfileRequest contains exact existing Core durable request and config revision, not grants. Compare full descriptor/store/scope/version/ceiling/child capacity/profile/config generation during consume; no required capability reduction.

**TEST-065486E69A534985B72F-R235-01 (NotRun; verifies REQ-065486E69A534985B72F-R235-01).** Changed config generation or unsupported requested profile fails before context delivery.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
