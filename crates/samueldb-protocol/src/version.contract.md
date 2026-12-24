---
document_id: "SDB-DOC-1F0AA16C12CF48F4A0A2"
title: "Rust contract: crates/samueldb-protocol/src/version.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-protocol/src/version.rs"
contract_level: 4
design_path: "crates/samueldb-protocol/src/version.contract.md"
implementation_path: "crates/samueldb-protocol/src/version.rs"
parent_contract: "docs/implementation/crates/protocol.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1F0AA16C12CF48F4A0A2-813FFB0E44","REQ-1F0AA16C12CF48F4A0A2-6D2BA34116","REQ-1F0AA16C12CF48F4A0A2-R154-01","REQ-1F0AA16C12CF48F4A0A2-R154-02","REQ-1F0AA16C12CF48F4A0A2-R193-01","REQ-1F0AA16C12CF48F4A0A2-R194-01","REQ-1F0AA16C12CF48F4A0A2-R195-01","REQ-1F0AA16C12CF48F4A0A2-R233-01"]
test_ids: ["TEST-1F0AA16C12CF48F4A0A2-A2E94225D0","TEST-1F0AA16C12CF48F4A0A2-E56B962EE5","TEST-1F0AA16C12CF48F4A0A2-F6E841C861","TEST-1F0AA16C12CF48F4A0A2-R154-01","TEST-1F0AA16C12CF48F4A0A2-R154-02","TEST-1F0AA16C12CF48F4A0A2-R193-01","TEST-1F0AA16C12CF48F4A0A2-R194-01","TEST-1F0AA16C12CF48F4A0A2-R195-01","TEST-1F0AA16C12CF48F4A0A2-R233-01"]
referenced_requirement_ids: ["F24","F25","F54"]
prior_document_sha256: "ced095cf4150fb20242173a58211a8153392f833a2ae44f767d506bfe16636ea"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f7879598b8e239b0665366ca5cdf34d2240b610101438053e6823f1bf5baf902"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1F0AA16C12CF48F4A0A2-813FFB0E44","REQ-1F0AA16C12CF48F4A0A2-6D2BA34116"],"dependency":["TEST-1F0AA16C12CF48F4A0A2-F6E841C861"],"verification":["TEST-1F0AA16C12CF48F4A0A2-F6E841C861"]}}
paired_requirement_tests: [{"requirement":"REQ-1F0AA16C12CF48F4A0A2-R154-01","test":"TEST-1F0AA16C12CF48F4A0A2-R154-01","status":"NotRun"},{"requirement":"REQ-1F0AA16C12CF48F4A0A2-R154-02","test":"TEST-1F0AA16C12CF48F4A0A2-R154-02","status":"NotRun"},{"requirement":"REQ-1F0AA16C12CF48F4A0A2-R193-01","test":"TEST-1F0AA16C12CF48F4A0A2-R193-01","status":"NotRun"},{"requirement":"REQ-1F0AA16C12CF48F4A0A2-R194-01","test":"TEST-1F0AA16C12CF48F4A0A2-R194-01","status":"NotRun"},{"requirement":"REQ-1F0AA16C12CF48F4A0A2-R195-01","test":"TEST-1F0AA16C12CF48F4A0A2-R195-01","status":"NotRun"},{"requirement":"REQ-1F0AA16C12CF48F4A0A2-R233-01","test":"TEST-1F0AA16C12CF48F4A0A2-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact registered version/codec/feature qualification tuples remain open."}
r194_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit","remaining_gate":"Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun"}
approved_design_scopes: ["W1-INERT0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-protocol/src/version.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-protocol/src/version.rs` · **Owner:** [protocol authority](../../../docs/implementation/crates/protocol.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F54](../../../docs/implementation/features/F54.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Requested and actually qualified capabilities/encodings → version intersection and effective support

This file operates inside the protocol boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate mandatory and optional flags, verify scope/epochs before admitting operation

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported when required profile absent; no silent downgrade

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Unknown required flag refuses before state mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact carrier projection and advisory metadata (R077)

Required schema/type/qualifier changes need explicit version negotiation. Ignorable advisory entries use a separately declared namespaced versioned map and cannot change interpretation. Unrecognized required members refuse, even where the core typed value would parse.

## Bounded frames and exact transport grants (R079)

Pin exact decoder/profile bundle for connection generation. New in-process registry cannot reinterpret current frame. Reject unsupported required version before owner dispatch.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**SelectVersion(requested tuple set, qualified tuple registry, profile requirement) → exact tuple or Unsupported.** Filter eligible whole tuples before applying registered preference; never form a Cartesian product of codecs and versions. Fixture: advertised v1/A and v2/B admits v2/B, not v2/A; both results are inert, with no session or dispatch.

## Paired interface R091 · K03

[Integration rule K03](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k03) · [Counterpart](../../../crates/samueldb-protocol/src/negotiation.contract.md).

**K03 producer → Protocol Negotiation (crates/samueldb-protocol/src/negotiation.rs).** Filter qualified wire tuples including exact codec and required flags and return inert QualifiedWireTuples. If v1/A and v2/B qualify, no v2/A tuple is synthesized. Release candidate views without creating session state.

## Implementation acceptance R096-OPS-17

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C17.** Registry qualifies tuple v1/A with required mode X and tuple v2/B with mode Y. Peer asking v2/B/Y selects that inert tuple; v2/A/Y or v2/B with unsupported mandatory flag refuses before session grants. Release negotiation state on refusal; selected bundle alone cannot permit an application frame.

## End-to-end schedule R099-O01-1

[Implementation schedule O01](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o01) · [Step 2](../../../crates/samueldb-protocol/src/negotiation.contract.md#end-to-end-schedule-r099-o01-2) · [Step 3](../../../crates/samueldb-protocol/src/message.contract.md#end-to-end-schedule-r099-o01-3). Documentary acceptance only; not executed.

**O01 · Select capabilities.** Start with approved version suites v1/A and v2/B and require the exact codec/effect tuple. Offer v2/B to select one inert choice; v2/A is not permitted even though the version and codec each exist. Reject incompatible tuple before establishing an operation route, and release negotiation view.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Wire tuple sign-off.** Independently list qualified whole bundles (including required effects and codec) and compare selection under controlled peer v1/A, v2/B and incompatible v2/A offers. Incompatible combination creates zero operation route or session grant despite fieldwise overlap; valid selection remains pre-auth and releases lookup scope afterward.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Use registered and actually qualified exact wire tuple, required feature bits and supported semantic codec; provide inert result to negotiation only after comparing whole-tuple compatibility. Missing mandatory element rejects before handshake readiness or owner credit; do not form mixed tuples from individually known elements or downgrade required semantics.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** A known version paired with wrong exact codec or unsupported mandatory feature refuses before offer/admission, and negotiation resources retire. If qualified tuple becomes invalid before handshake commitment, obtain fresh exact evidence rather than retain stale capability. No downgrade, tuple splicing, session grant or decision evidence can be created by version selection alone.

## Master clause reconciliation R117 M26-008

[Pinned master clause M26-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1188-L1188) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m26-008). Reviewed-partial; design only, runtime NotRun.

Driver compatibility shall be expressed per exact adapter/dialect, wire tuple and projected effect family. A driver can qualify for exact reads while unsupported for scoped ambiguous-write resolution or streamed completion evidence. Explicitly refuse unsupported required features instead of advertising compatibility from successfully parsed header or popular driver version name.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional W1 version/codec/effect negotiation qualifies per exact compiled and independently controlled supported tuple, not advertised component versions. Missing mandatory capability disables that route before binding session or dispatch. Requalify drivers and effect mappings on tuple changes, with no approximate numeric, older anonymous, or cleartext substitution.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Use qualified whole tuple facts from approved composition over current protocol/core/type interfaces; no registry or platform/provider imports to activate a suite or guess endpoint trust. Missing mandatory feature/version intersection refuses before authentication; do not combine unrelated registered parts or silently downgrade.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Identity of admitted G1-V native profile is not a W1 version or a driver advertisement. Capture supported capabilities as actual route output, and compare optional wire suite status to exact qualification scope, not compiler dependencies. Fixture requesting remote mandatory tuple under G1-V emits no transport offer; later optional tuple tests need fully qualified exact components without fieldwise splicing.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-007

**W1 portable version.**

- **Input and exact expected result:** Independent registry fixture offers (v1, exact carrier A) and (v2, exact carrier B). Wanting B for Rational 1/3 selects supported v2/B and retains (1,3); v1/B is not synthesized because both components appear.
- **Scope, failure and reviewer evidence:** Unsupported required tuple refuses before dispatch without rounding to decimal, fallback profile or unauthenticated readiness. Record checked tuple and exact expected representation as separate evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R115 | Review section |
| Serialization | L45: literal candidate | Review context |
| Compatibility | L1: Rust contract: crates/samueldb-protocol/src/version.rs | Review section |
| Observability | L59: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1F0AA16C12CF48F4A0A2-813FFB0E44 | 12 | requirement_group |
| REQ-1F0AA16C12CF48F4A0A2-6D2BA34116 | 17 | requirement_group |
| TEST-1F0AA16C12CF48F4A0A2-A2E94225D0 | 22 | evidence_group |
| TEST-1F0AA16C12CF48F4A0A2-E56B962EE5 | 59 | evidence_group |
| TEST-1F0AA16C12CF48F4A0A2-F6E841C861 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/protocol.md](../../../docs/implementation/crates/protocol.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R085; L40: **SelectVersion(requested tuple set, qualified tuple registry, profile requirement) → exact tuple or Unsupported.** Filter eligible whole tuples before applying registered preference; never form a Cartesian product of codecs and versions. Fixture: advertised v1/A and v2/B admits v2/B, not v2/A; both results are inert, with no session or dispatch. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Separate mandatory and optional flags, verify scope/epochs before admitting operation; existing IDs REQ-1F0AA16C12CF48F4A0A2-813FFB0E44, REQ-1F0AA16C12CF48F4A0A2-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R129; L94: **Dependency/authority guard:** Use qualified whole tuple facts from approved composition over current protocol/core/type interfaces; no registry or platform/provider imports to activate a suite or guess endpoint trust. Missing mandatory feature/version intersection refuses before authentication; do not combine unrelated registered parts or silently downgrade.; existing IDs TEST-1F0AA16C12CF48F4A0A2-F6E841C861 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R115; L76: **Failure decisions:** A known version paired with wrong exact codec or unsupported mandatory feature refuses before offer/admission, and negotiation resources retire. If qualified tuple becomes invalid before handshake commitment, obtain fresh exact evidence rather than retain stale capability. No downgrade, tuple splicing, session grant or decision evidence can be created by version selection alone. | Review applicability and completeness |
| Acceptance evidence | L96–101, Implementation evidence packet R131; L100: **First-build evidence:** Identity of admitted G1-V native profile is not a W1 version or a driver advertisement. Capture supported capabilities as actual route output, and compare optional wire suite status to exact qualification scope, not compiler dependencies. Fixture requesting remote mandatory tuple under G1-V emits no transport offer; later optional tuple tests need fully qualified exact components without fieldwise splicing.; existing IDs TEST-1F0AA16C12CF48F4A0A2-F6E841C861 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1F0AA16C12CF48F4A0A2-813FFB0E44, REQ-1F0AA16C12CF48F4A0A2-6D2BA34116 and existing verification identifiers TEST-1F0AA16C12CF48F4A0A2-F6E841C861 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Version intersection and explicit support across mandatory/optional flags.

Controlling and related design paths: [protocol.md](../../../docs/implementation/crates/protocol.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md).

### Normative behaviour and paired acceptance

**REQ-1F0AA16C12CF48F4A0A2-R154-01.** MUST refuse unknown mandatory version capability before any mutation or session admission while distinguishing optional unknown extension

**TEST-1F0AA16C12CF48F4A0A2-R154-01 (NotRun; verifies REQ-1F0AA16C12CF48F4A0A2-R154-01).** NotRun: offer same known version with unknown required versus optional marker; assert required refusal and qualified optional handling

**REQ-1F0AA16C12CF48F4A0A2-R154-02.** MUST check the operation expected scope/epoch and required encoding against actual selected support rather than version number alone

**TEST-1F0AA16C12CF48F4A0A2-R154-02 (NotRun; verifies REQ-1F0AA16C12CF48F4A0A2-R154-02).** NotRun: use compatible version with stale scope epoch and unsupported encoding; assert no qualified operation admission

### Applicability and remaining decisions

Only the existing protocol owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Enumerate supported exact tuples and choose highest registered mutually compatible version under approved first-profile policy; version ordering operates only among complete candidate tuples. Unsupported tuple returns inert refusal, not decoder fallback or implicit required-feature removal.

Readiness: targeted design refinement only. Exact registered version/codec/feature qualification tuples remain open. No activation or implementation conformance is claimed.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md).

**REQ-1F0AA16C12CF48F4A0A2-R193-01.** Version selection MUST exclude unqualified tuple before ordering and preserve required codec/profile binding.

**TEST-1F0AA16C12CF48F4A0A2-R193-01 (NotRun; verifies REQ-1F0AA16C12CF48F4A0A2-R193-01).** Local qualified v1/A and unqualified v2/B; peer offers both and requires B. Refuse rather than select v2/B or strip requirement; with optional B choose admissible v1/A.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact registered version/codec/feature qualification tuples remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Native typed fixture order for W1-INERT0 uses Version { major:u8, minor:u32 }, lexicographic major then minor, solely for deterministic synthetic offer input; no asserted minor wire encoding. Both endpoints use inclusive closed intervals, validate lo ≤ hi, and each registry row’s version must strictly increase. Compare only whole candidate rows; never infer availability from interval or construct a codec/version pair. Unique row per version is narrow cell input requirement, not universal registry policy. For sorted ascending eligible rows, choosing final eligible row realizes highest lexicographic row. Work charged per row/adjacent comparison through existing Resource grant before inspection; reject if any remaining input unexamined under grant.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [negotiation.contract.md](negotiation.contract.md) · [error.contract.md](error.contract.md) · [admission.contract.md](../../samueldb-resource/src/admission.contract.md).

**REQ-1F0AA16C12CF48F4A0A2-R194-01.** Fixture version selection MUST reject reversed interval or duplicate/unsorted rows, and compare actual registered whole rows rather than infer intermediate supported versions.

**TEST-1F0AA16C12CF48F4A0A2-R194-01 (NotRun; verifies REQ-1F0AA16C12CF48F4A0A2-R194-01).** WI-04–05: rows v1.0,v1.1,v1.2 select highest eligible v1.1 under specified offered feature constraints; duplicate v1.1 or reversed interval refuses before selection.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit.

**Remaining gate:** Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion crates/samueldb-protocol/src/version.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): W1-INERT0. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [protocol.md](../../../docs/implementation/crates/protocol.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md).

**REQ-1F0AA16C12CF48F4A0A2-R195-01.** Preserve the approved role boundary for W1-INERT0; do not use its documented handoff to widen the component or assert execution.

**TEST-1F0AA16C12CF48F4A0A2-R195-01 (NotRun; verifies REQ-1F0AA16C12CF48F4A0A2-R195-01).** RV195-APPROVAL-version.contract.md: verify this exact role against Rev194 scope membership W1-INERT0; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 233 selected local implementation candidate

REQ-1F0AA16C12CF48F4A0A2-R233-01: Lexicographic native major u8 and minor u32 pair, no numeric wire registration. Reject reversed/duplicate version intervals/rows through negotiation owner.

TEST-1F0AA16C12CF48F4A0A2-R233-01: WI-04/05 exact highest eligible row and reversed/unsorted row refusal. Exact local native test and graph outputs are recorded separately; no hosted, real network or broader protocol capability claimed. W1-HELLO-CODEC0 remains held pending its own exact Encoding helper graph.
