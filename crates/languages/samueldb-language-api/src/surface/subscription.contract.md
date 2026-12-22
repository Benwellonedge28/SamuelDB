---
document_id: "SDB-DOC-73A66CE699E79613FCCA"
title: "Contract: crates/languages/samueldb-language-api/src/surface/subscription.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/src/surface/subscription.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/surface/subscription.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/surface/subscription.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-73A66CE699E79613FCCA-R153-01","REQ-73A66CE699E79613FCCA-R153-02"]
test_ids: ["TEST-73A66CE699E79613FCCA-6FF1BE9AF5","TEST-73A66CE699E79613FCCA-108F977BCC","TEST-73A66CE699E79613FCCA-R153-01","TEST-73A66CE699E79613FCCA-R153-02"]
referenced_requirement_ids: []
prior_document_sha256: "f282bca4d8f80586a07904d74db2f9a8d7dd90c68c8298b823dcd81543b932ed"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "57e2a4591724e1c21db821ea4af0abf5b1891a2419dfe651cd7220893f5bf505"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-73A66CE699E79613FCCA-108F977BCC"],"verification":["TEST-73A66CE699E79613FCCA-108F977BCC"]}}
paired_requirement_tests: [{"requirement":"REQ-73A66CE699E79613FCCA-R153-01","test":"TEST-73A66CE699E79613FCCA-R153-01","status":"NotRun"},{"requirement":"REQ-73A66CE699E79613FCCA-R153-02","test":"TEST-73A66CE699E79613FCCA-R153-02","status":"NotRun"}]
---

# Contract: crates/languages/samueldb-language-api/src/surface/subscription.rs

**Proposed Safe Rust source; not implemented.** Owner: language-api. [SDL-STREAM1](../../../../../docs/implementation/124-sdl-stream1-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Carry an unbound subscription shape with projected fields, exact predicate and explicit start variant. No cursor trust or runtime dispatch in this crate.

## Required acceptance
Reject absent start and unchecked serialized cursor, never default to current frontier.

## Typed frontend request boundaries (R081)

Define starts as an explicit sum: NOW captures frontier only under CDC authority; AFTER receives only a named cursor binding and makes no claim to its trust. Decode demand with neither or both arms as invalid; an expired AFTER binding stays a gap outcome, not an automatic NOW request.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input exact stream start role, declared shape and immutable parameter fingerprint; output scoped request to CDC owner. No delivery-scoped receipt can become durable resume proof by conversion. If predicate or visible projection changes while resuming, refuse the old token and require a separately admitted start; never refill from NOW implicitly.

## Paired interface R091 · J05

[Integration rule J05](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j05) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md).

J05 consumer of SDL parser/subscription. Validate profile and inert syntax shape, retaining filters and roles, before handing to stream binding; resume/authorization remain independent. Fixture: equal-shaped surface from a disabled profile cannot attach to live stream; parsed subscription does not consume/change prior resume frontier.

## Paired interface R093 · Q22

[Integration rule Q22](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q22) · [Counterpart](../../../../../crates/samueldb-query/src/execution/subscription_filter.contract.md).

Q22 controlling source of filter semantics through stream binding. Preserve registered predicate roles and projection requirements without choosing missing-image behavior or holding a delivery lease. Fixture: an approved subscription supports explicit filter dependency; absence of required field semantics cannot be normalized to no filter.

## Implementation acceptance R097-LANGUAGE-10

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

At the stream binding boundary, forward an admitted AFTER request with its exact projection order and filter-parameter fingerprint; assert the same acknowledged live cursor is requested and no lease is owned by the surface. Replace it with a delivery receipt for the same row: assert refusal, unchanged acknowledged frontier and no implicit FROM NOW start.

## End-to-end schedule R099-Q07-2

[Implementation schedule Q07](../../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q07) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#end-to-end-schedule-r099-q07-1) · [Step 3](../../../../../crates/samueldb-query/src/execution/subscription_filter.contract.md#end-to-end-schedule-r099-q07-3). Documentary acceptance only; not executed.

Q07/2 bind-ready request. Preserve approved source syntax roles and declared stream version for independent scoped binder; request cannot assert image coverage, delivery permission or resume ownership. Control surface version mismatches supported profile, refuse inert handoff rather than invent less restrictive source/filter.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Compare Q07 against an independently written table of declared source/filter roles and selected streaming version; verify the table contains no resume ownership, image proof or delivery grant. The subscription surface owner must retain both matching inert handoff and mismatched-version refusal evidence. Any silent filter relaxation, lease acquisition or default restart on refusal blocks sign-off.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Require the selected streaming parser's complete source, projection, predicate and start declarations in their exact profile before handing a request to stream binding and the CDC owner. The surface carries parameter fingerprint and start role, but no lease or coverage witness. Unsupported mode stops the handoff; only an independently qualified binder can validate resume evidence or authorize delivery.

## Failure decisions R112

[Design review rules](../../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

A trusted acknowledged cursor for the same live scope, projection, predicate and retained incarnation can proceed to scoped resume binding. A delivery receipt, different fingerprint or lost retained coverage does not authorize resume; use the specified refusal or gap/resnapshot disposition without exposing row images. Release attempt-only reservations, not the old committed frontier. Any FROM NOW restart requires its own explicit authorized request.

## Master clause reconciliation R117 M15-011

[Pinned master clause M15-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L801-L801) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-011). Reviewed-partial; design only, runtime NotRun.

The native SDL-STREAM1 implementation of the master streaming interface must preserve FROM NOW and AFTER as different source roles. An AFTER argument requires independent proof of current incarnation, retained scope and exact acknowledgement. Neither parsed syntax nor a delivery receipt can create a resume frontier or imply STREAM2.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Give SDL-STREAM1 its own admission for qualified D1C local committed-change and CDC evidence, exact scoped projection/filter and retained acknowledged cursor authority. Volatile G1-V does not imply that durable-source ability, and STREAM1 does not imply STREAM2. A silently restarted cursor or uncertified image coverage blocks the route; keep subscription off without exposing a provisional feed as committed CDC.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Forward the selected stream profile's declared source, projection and start role in the neutral request. Do not import CDC or stream state, decode a receipt as a cursor, allocate credit or advance a frontier. The scoped stream/CDC authority independently verifies acknowledgement and retained source proof; without it the requested resume refuses rather than restarting.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

In separately qualified SDL-STREAM1, present a live acknowledged cursor for the same start/predicate/projection and then a delivery receipt for the same offered row lacking acknowledgement. Only the first can enter authorized resume; neither parser output opens CDC. Keep independent stream/CDC ACK, held lease, route and no implicit FROM NOW evidence, and exercise scope/time expiry as a separately classified refusal.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L61: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L75: Dependency and authority boundary R126 | Review section |
| Requirements | L31: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L51: Build prerequisites and handoff R108 | Review section |
| Data model | L31: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/surface/subscription.rs | Review section |
| Behaviour | L9: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L57: Failure decisions R112 | Review section |
| Recovery | L57: Failure decisions R112 | Review section |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L69: Release qualification relevance R122 | Review section |
| Observability | L45: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-73A66CE699E79613FCCA-6FF1BE9AF5 | 45 | evidence_group |
| TEST-73A66CE699E79613FCCA-108F977BCC | 81 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input exact stream start role, declared shape and immutable parameter fingerprint; output scoped request to CDC owner. No delivery-scoped receipt can become durable resume proof by conversion. If predicate or visible projection changes while resuming, refuse the old token and require a separately admitted start; never refill from NOW implicitly. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L76–81, Dependency and authority boundary R126; L80: Forward the selected stream profile's declared source, projection and start role in the neutral request. Do not import CDC or stream state, decode a receipt as a cursor, allocate credit or advance a frontier. The scoped stream/CDC authority independently verifies acknowledgement and retained source proof; without it the requested resume refuses rather than restarting.; existing IDs TEST-73A66CE699E79613FCCA-108F977BCC | Review applicability and completeness |
| Failure/recovery | L58–63, Failure decisions R112; L62: A trusted acknowledged cursor for the same live scope, projection, predicate and retained incarnation can proceed to scoped resume binding. A delivery receipt, different fingerprint or lost retained coverage does not authorize resume; use the specified refusal or gap/resnapshot disposition without exposing row images. Release attempt-only reservations, not the old committed frontier. Any FROM NOW restart requires its own explicit authorized request. | Review applicability and completeness |
| Acceptance evidence | L82–88, Implementation evidence packet R131; L86: In separately qualified SDL-STREAM1, present a live acknowledged cursor for the same start/predicate/projection and then a delivery receipt for the same offered row lacking acknowledgement. Only the first can enter authorized resume; neither parser output opens CDC. Keep independent stream/CDC ACK, held lease, route and no implicit FROM NOW evidence, and exercise scope/time expiry as a separately classified refusal.; existing IDs TEST-73A66CE699E79613FCCA-108F977BCC | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Inert source subscription shape with explicit NOW or AFTER start.

Controlling and related design paths: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [124-sdl-stream1-profile.md](../../../../../docs/implementation/124-sdl-stream1-profile.md) · [subscription.contract.md](../../../samueldb-sdl/src/parser/subscription.contract.md).

### Normative behaviour and paired acceptance

**REQ-73A66CE699E79613FCCA-R153-01.** MUST reject requests with neither start arm or both start arms, never imply a current frontier

**TEST-73A66CE699E79613FCCA-R153-01 (NotRun; verifies REQ-73A66CE699E79613FCCA-R153-01).** NotRun: construct an empty start variant and a dual-start variant and assert no subscription shape created

**REQ-73A66CE699E79613FCCA-R153-02.** MUST retain AFTER cursor slot as untrusted named binding and no fallback to NOW on resolution failure

**TEST-73A66CE699E79613FCCA-R153-02 (NotRun; verifies REQ-73A66CE699E79613FCCA-R153-02).** NotRun: associate expired binding with AFTER shape and verify proposed adapter refuses rather than reconstruct NOW

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
