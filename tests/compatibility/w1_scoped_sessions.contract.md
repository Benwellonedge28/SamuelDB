---
document_id: "SDB-DOC-EFE4C5831C2FA2BDF5FB"
title: "Contract: tests/compatibility/w1_scoped_sessions.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "tests/compatibility/w1_scoped_sessions.rs"
contract_level: 5
design_path: "tests/compatibility/w1_scoped_sessions.contract.md"
implementation_path: "tests/compatibility/w1_scoped_sessions.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EFE4C5831C2FA2BDF5FB-R154-01","REQ-EFE4C5831C2FA2BDF5FB-R154-02","REQ-EFE4C5831C2FA2BDF5FB-R193-01","REQ-EFE4C5831C2FA2BDF5FB-R195-01","REQ-EFE4C5831C2FA2BDF5FB-R196-01","REQ-EFE4C5831C2FA2BDF5FB-R237-01"]
test_ids: ["TEST-EFE4C5831C2FA2BDF5FB-F7A86C685F","TEST-EFE4C5831C2FA2BDF5FB-521A5466F5","TEST-EFE4C5831C2FA2BDF5FB-F64E85B391","TEST-EFE4C5831C2FA2BDF5FB-R154-01","TEST-EFE4C5831C2FA2BDF5FB-R154-02","TEST-EFE4C5831C2FA2BDF5FB-R193-01","TEST-EFE4C5831C2FA2BDF5FB-R195-01","TEST-EFE4C5831C2FA2BDF5FB-R196-01","TEST-EFE4C5831C2FA2BDF5FB-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "7c38a53985316e0cf3b595fb77acf29aaae2f1fa6aa043da98de5fa0d6e7c9fb"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "605203f958795a6fe4cd0c2339be43c91c7fc306dcc26bbecfde07d34de44689"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-EFE4C5831C2FA2BDF5FB-F64E85B391"],"verification":["TEST-EFE4C5831C2FA2BDF5FB-F64E85B391"]}}
paired_requirement_tests: [{"requirement":"REQ-EFE4C5831C2FA2BDF5FB-R154-01","test":"TEST-EFE4C5831C2FA2BDF5FB-R154-01","status":"NotRun"},{"requirement":"REQ-EFE4C5831C2FA2BDF5FB-R154-02","test":"TEST-EFE4C5831C2FA2BDF5FB-R154-02","status":"NotRun"},{"requirement":"REQ-EFE4C5831C2FA2BDF5FB-R193-01","test":"TEST-EFE4C5831C2FA2BDF5FB-R193-01","status":"NotRun"},{"requirement":"REQ-EFE4C5831C2FA2BDF5FB-R195-01","test":"TEST-EFE4C5831C2FA2BDF5FB-R195-01","status":"NotRun"},{"requirement":"REQ-EFE4C5831C2FA2BDF5FB-R196-01","test":"TEST-EFE4C5831C2FA2BDF5FB-R196-01","status":"NotRun"},{"requirement":"REQ-EFE4C5831C2FA2BDF5FB-R237-01","test":"TEST-EFE4C5831C2FA2BDF5FB-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Complete W1 byte/session and resource credit qualification."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"Actual W1 scoped session authentication, transport/reconnect and incremental frame delivery remain unapproved"}
approved_design_scopes: ["W1-INERT0-VERIFY-W1_SCOPED_SESSIONS: D4 scoped; runtime NotRun"]
---

# Contract: tests/compatibility/w1_scoped_sessions.rs

**Proposed Safe Rust source, not implemented.** Owner: testkit. [Design](../../docs/implementation/187-w1-independent-qualification.md) · [Qualification](../../docs/implementation/189-parallel-profile-qualification-matrix.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Verify W1 byte fragmentation, bounded exact framing, frozen negotiation and authenticated session placement.

## Acceptance
Truncated/noncanonical input, late auth, credit exhaustion and uncertain commit handled independently.

## Scoped compatibility and fault schedules (R082)

Script authentication success for A and stall a second session before auth; require zero dispatch from the stalled session. Reconnect A using fresh session evidence and verify old session-local response correlations are rejected. Keep transport codec verdict separate from authenticated scope admission.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Negotiate only the qualified fixture version with approved auth and then probe a matching byte stream against missing auth. Codec acceptance in both runs does not authorize dispatch; G1-V embedded acceptance cannot open W1 by default. Emit frame admission, authentication and effective session profile independently, never secrets.

## Paired interface R089 · V06

[Integration rule V06](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v06) · [Counterpart](../../fuzz/fuzz_targets/protocol_decode.contract.md).

V06 authority half paired with protocol_decode: deliver exact same decoded frame after successful or missing scripted session evidence. Only fully authorized matching session may dispatch; after connection rotation its prior session correlation cannot qualify a new attempt. Record decoded count, auth binding, dispatch count and terminal phase separately. Embedded G1-V cannot enable W1 merely by passing codec fixtures.

## Implementation acceptance R095-TESTS-07

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B07 setup: complete legal W1 request under qualified framing and exact scope A. Drop session binding before final dispatch after codec success; observer must record zero dispatch and refusal/closed session according to transport profile. Decode cannot mint authorization. Separately establish fresh synthetic A session and dispatch permitted control once; emit frame, current scope and owned credit cleanup independently.

## End-to-end schedule R098-V03-1

[Implementation schedule V03](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v03) · [Step 2](../../tests/fault/live_authorization.contract.md#end-to-end-schedule-r098-v03-2) · [Step 3](../../tests/security/authorization.contract.md#end-to-end-schedule-r098-v03-3). Documentary acceptance only; not executed.

V03 fixture/setup: qualified synthetic W1 decoder, independently scripted authenticator for A at G7 and legal request projected to scoped output. Freeze exact framing result and independent authorized dispatch ID. Positive G7 authority stays valid throughout; refusal variant injects G8 revoke only before irreversible transport release. Offline adapter and no real endpoints.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R098-V03-1 capture same W1 codec/ABI/profile tuple and independently scripted G7 authentication success, G8 revocation, and precise atomic envelope gate. Verify frame parity in both runs separately from dispatch/release counts. A codec pass with missing revoke or listener-sentinel instrumentation is Incomplete for that gate, not authenticated scoped runtime success.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Require framing/handshake from samueldb-protocol/src/handshake.rs, scoped session ownership from samueldb-server/src/session.rs and independent synthetic verifier fixture before enabling client/session tests. Negotiate then verify authority then observe dispatch on offline adapter; authorization schedule consumes admitted session evidence separately. Missing transport/identity or scope-fence observation blocks this optional feature, not the core embedded target.

## Failure decisions R114

[Effect, cleanup and retry rules](../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R098-V03-1: correctly framed request without current agreed scope must not dispatch or release, while an explicitly valid G7 control may. Reached premature dispatch/release is Fail; absent authentication or pre-publication ordering makes Incomplete. Preserve synthetic session/profile event IDs, return exact credit after close, rerun offline deterministic adapter on new session without substituting real credentials.

## Master clause reconciliation R118 M44-002

[Pinned master clause M44-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2874-L2874) · [Reconciliation register](../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m44-002). Reviewed-partial; design only, runtime NotRun.

Use offline ordinary controls for valid legal frame with independently allowed authentication and same frame with auth missing, stale or bound to different session. Missing/auth-denied cases must observe zero engine dispatch, resolver opening or successful egress; successful codec verdict cannot supply session authority. Record approved scope and verifier outcome using synthetic IDs and keep deployment/TLS identity evidence separate.

## Release qualification relevance R122

[Named release boundaries](../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later independently admitted W1 driver/session target, excluded from initial G1-V. Exact frame, qualified auth, lease and dispatch/egress observations all required; missing approval blocks networking claims and dispatches no request. Keep synthetic codec-only success distinct from transport/security/deployment qualification and do not start listeners from local engine setup.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Synthetic frame/admission observations must follow samueldb-protocol/src/handshake.rs and qualified session binding through samueldb-server/src/session.rs. Test verifier fixture can script accepted/denied authentication only within this offline harness, never mint real scope or label parse success as auth. Missing current scope/profile proof closes dispatch; no real listener, held credential or cross-profile fallback is allowed as shortcut.

## Implementation evidence packet R131

[Packet instructions and review order](../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK20 later transport packet: reproduce approved offline legal W1 frame with A session at G7, then G8 invalidation before governed release. Collect canonical structural frame, context verifier, matched dispatch, receiver-visible result and credit/lease cleanup independently. Frame parity cannot credentialize session; missing receiver or matched revocation hook makes case incomplete. G1-V first build observes no listener startup. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Contract: tests/compatibility/w1_scoped_sessions.rs | Review section |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R128 | Review section |
| Requirements | L31: literal candidate | Review context |
| Invariants | L19: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R108 | Review section |
| Data model | L25: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R085 | Review section |
| Behaviour | L19: literal candidate | Review context |
| Integration | L15: Implementation handoff R085 | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L6: literal candidate | Review context |
| Determinism | L55: literal candidate | Review context |
| Resource safety | L31: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R114 | Review section |
| Recovery | L51: Failure decisions R114 | Review section |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L1: Contract: tests/compatibility/w1_scoped_sessions.rs | Review section |
| Observability | L39: Implementation sign-off evidence R104 | Review section |
| Testing | L1: Contract: tests/compatibility/w1_scoped_sessions.rs | Review section |
| Acceptance criteria | L8: Acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-EFE4C5831C2FA2BDF5FB-F7A86C685F | 8 | evidence_group |
| TEST-EFE4C5831C2FA2BDF5FB-521A5466F5 | 39 | evidence_group |
| TEST-EFE4C5831C2FA2BDF5FB-F64E85B391 | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R085; L20: Negotiate only the qualified fixture version with approved auth and then probe a matching byte stream against missing auth. Codec acceptance in both runs does not authorize dispatch; G1-V embedded acceptance cannot open W1 by default. Emit frame admission, authentication and effective session profile independently, never secrets. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R128; L74: Synthetic frame/admission observations must follow samueldb-protocol/src/handshake.rs and qualified session binding through samueldb-server/src/session.rs. Test verifier fixture can script accepted/denied authentication only within this offline harness, never mint real scope or label parse success as auth. Missing current scope/profile proof closes dispatch; no real listener, held credential or cross-profile fallback is allowed as shortcut.; existing IDs TEST-EFE4C5831C2FA2BDF5FB-F64E85B391 | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R114; L56: R098-V03-1: correctly framed request without current agreed scope must not dispatch or release, while an explicitly valid G7 control may. Reached premature dispatch/release is Fail; absent authentication or pre-publication ordering makes Incomplete. Preserve synthetic session/profile event IDs, return exact credit after close, rerun offline deterministic adapter on new session without substituting real credentials. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R131; L80: VPK20 later transport packet: reproduce approved offline legal W1 frame with A session at G7, then G8 invalidation before governed release. Collect canonical structural frame, context verifier, matched dispatch, receiver-visible result and credit/lease cleanup independently. Frame parity cannot credentialize session; missing receiver or matched revocation hook makes case incomplete. G1-V first build observes no listener startup. NotRun.; existing IDs TEST-EFE4C5831C2FA2BDF5FB-F64E85B391 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic W1 connection profile and scoped auth events → independent frame/authorization/dispatch observations.

Controlling and related design paths: [handshake.contract.md](../../crates/samueldb-protocol/src/handshake.contract.md) · [session.contract.md](../../crates/samueldb-server/src/session.contract.md).

### Normative behaviour and paired acceptance

**REQ-EFE4C5831C2FA2BDF5FB-R154-01.** MUST prevent dispatch on well-framed request absent current agreed authorization

**TEST-EFE4C5831C2FA2BDF5FB-R154-01 (NotRun; verifies REQ-EFE4C5831C2FA2BDF5FB-R154-01).** NotRun: Send identical accepted W1 byte stream under valid and missing auth; only qualified valid control may dispatch, missing auth returns no payload.

**REQ-EFE4C5831C2FA2BDF5FB-R154-02.** MUST do not derive remote W1 support from successful G1-V embedded path or accept implicit fallback

**TEST-EFE4C5831C2FA2BDF5FB-R154-02 (NotRun; verifies REQ-EFE4C5831C2FA2BDF5FB-R154-02).** NotRun: Verify typed embedded fixture works but W1 admission absent; refuse remote dispatch and return scoped credit without opening listener.

### Applicability and remaining decisions

Offline W1 compatibility harness, not real credential issuance or transport startup.

**Open before D4:** Actual frame/credit and pre-publication auth ordering observers remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Record full frame extent, negotiated version, authenticated session scope and independent flow-credit accounting. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [187-w1-independent-qualification.md](../../docs/implementation/187-w1-independent-qualification.md) · [189-parallel-profile-qualification-matrix.md](../../docs/implementation/189-parallel-profile-qualification-matrix.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [416-r085-first-implementation-handoff.md](../../docs/implementation/416-r085-first-implementation-handoff.md) · [420-r089-paired-interface-consistency-review.md](../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [protocol_decode.contract.md](../../fuzz/fuzz_targets/protocol_decode.contract.md) · [426-r095-implementation-acceptance-evidence-round-two.md](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md) · [429-r098-end-to-end-implementation-schedules.md](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md) · [live_authorization.contract.md](../fault/live_authorization.contract.md).

**REQ-EFE4C5831C2FA2BDF5FB-R193-01.** A late-authenticated or depleted-credit session MUST not retroactively authorize any earlier input.

**TEST-EFE4C5831C2FA2BDF5FB-R193-01 (NotRun; verifies REQ-EFE4C5831C2FA2BDF5FB-R193-01).** Feed complete frames fragmented at each byte boundary; assert same ordered frame count. Hold authentication until after operation arrives: no dispatch. Exhaust granted credit with two admitted requests and check third stops before dispatch without borrowing another session's quota. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Complete W1 byte/session and resource credit qualification..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Only public inert exact-frame inspection and explicit non-session classification. Supporting handshake fixture shape does not imply actual session, and no authentication/transport calls occur. Positive framing and separate negative shape/cap cases; no session-positive claims. Propose one explicit standard integration target w1_scoped_sessions at ../../tests/compatibility/w1_scoped_sessions.rs in existing crates/samueldb-protocol/Cargo.toml; reuse already approved w1-inert-reference selector (defaults off), normal edges Resource and Error exact native g1-v cells, no new dev/build/normal edges, no unrelated targets. Only inert public façade exercised. New target admission explicitly reviewed; existing inline tests retained.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-protocol/Cargo.toml.contract.md) · [187-w1-independent-qualification.md](../../docs/implementation/187-w1-independent-qualification.md) · [lib.contract.md](../../crates/samueldb-protocol/src/lib.contract.md).

**REQ-EFE4C5831C2FA2BDF5FB-R195-01.** The selected compatibility test MUST retain borrowed exact frame evidence without transforming a structural Hello/Chosen-shaped value into any session or executable request.

**TEST-EFE4C5831C2FA2BDF5FB-R195-01 (NotRun; verifies REQ-EFE4C5831C2FA2BDF5FB-R195-01).** NotRun: WI-01 exact hex 5344423101010000000000030102030405060708616263 returns borrowed abc kind01 length3 correlation 0x0102030405060708, 21 charged work. WI-02 kind02 and length0 20-byte shape valid structure only. Remove byte or append trailing byte invalid; cap2 refuses; public surface exposes no session or authentication. Compare exact extent/kind/counter and original borrowed input lifetime.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** Actual W1 scoped session authentication, transport/reconnect and incremental frame delivery remain unapproved.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion tests/compatibility/w1_scoped_sessions.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): W1-INERT0-VERIFY-W1_SCOPED_SESSIONS. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-EFE4C5831C2FA2BDF5FB-R196-01.** Preserve exact approved role tests/compatibility/w1_scoped_sessions.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-EFE4C5831C2FA2BDF5FB-R196-01 (NotRun; verifies REQ-EFE4C5831C2FA2BDF5FB-R196-01).** RV196-APPROVAL: compare exact tests/compatibility/w1_scoped_sessions.contract.md membership and scope W1-INERT0-VERIFY-W1_SCOPED_SESSIONS with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected inert verification attachment

**REQ-EFE4C5831C2FA2BDF5FB-R237-01.** Exercise actual public inspect_exact_frame with fixed WI-01 and WI-02 independent bytes; exact borrowed payload pointer, kind, version, fixed correlation, all strict prefixes, added trailer, payload cap and partial-work refusal. These are only inert structural frame shapes with zero session/authentication/dispatch capability.

**TEST-EFE4C5831C2FA2BDF5FB-R237-01 (NotRun in design; verifies REQ-EFE4C5831C2FA2BDF5FB-R237-01).** Compile the exact approved native selected unit graph and execute the fixed positive/refusal fixtures with independent expected values and measured resource settlement. Actual selected local evidence is indexed separately; no production qualification.
