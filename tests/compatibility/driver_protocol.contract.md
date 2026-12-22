---
document_id: "SDB-DOC-EDE211AF4B8A5F135F12"
title: "Rust contract: tests/compatibility/driver_protocol.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "tests/compatibility/driver_protocol.rs"
contract_level: 5
design_path: "tests/compatibility/driver_protocol.contract.md"
implementation_path: "tests/compatibility/driver_protocol.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EDE211AF4B8A5F135F12-813FFB0E44","REQ-EDE211AF4B8A5F135F12-6D2BA34116","REQ-EDE211AF4B8A5F135F12-R154-01","REQ-EDE211AF4B8A5F135F12-R154-02"]
test_ids: ["TEST-EDE211AF4B8A5F135F12-A2E94225D0","TEST-EDE211AF4B8A5F135F12-045C4D0ACB","TEST-EDE211AF4B8A5F135F12-988B5DEC8E","TEST-EDE211AF4B8A5F135F12-R154-01","TEST-EDE211AF4B8A5F135F12-R154-02"]
referenced_requirement_ids: ["F24","F25","F54","P099"]
prior_document_sha256: "3ad32dbfe981f3e9d9f8cdcb5c77c8c9ecc740c9f03c952bf51f2c4fd7918d48"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0c970b5faf9036806c99703aa1d5999528f8fff3167ab367a9466bddf21c07fe"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-EDE211AF4B8A5F135F12-813FFB0E44","REQ-EDE211AF4B8A5F135F12-6D2BA34116"],"dependency":["TEST-EDE211AF4B8A5F135F12-988B5DEC8E"],"verification":["TEST-EDE211AF4B8A5F135F12-988B5DEC8E"]}}
paired_requirement_tests: [{"requirement":"REQ-EDE211AF4B8A5F135F12-R154-01","test":"TEST-EDE211AF4B8A5F135F12-R154-01","status":"NotRun"},{"requirement":"REQ-EDE211AF4B8A5F135F12-R154-02","test":"TEST-EDE211AF4B8A5F135F12-R154-02","status":"NotRun"}]
---

# Rust contract: tests/compatibility/driver_protocol.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/compatibility/driver_protocol.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../docs/implementation/features/F24.md), [F25](../../docs/implementation/features/F25.md), [F54](../../docs/implementation/features/F54.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Old/new W1 frame and session compatibility reader: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Feed declared compatible/incompatible version pairs and exact wide values, asserting precise Unsupported and typed outcome parity.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Bounded frames and exact transport grants (R079)

Exercise direction, profile and version matrices plus fragmentation of each legal prefix. Under 64 KiB grant a 2 GiB claimed frame creates zero body allocation and zero engine calls; EOF at 47 of 48 bytes never ACKs.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-239](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-239), [M39-240](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-240), [M39-241](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-241), [M39-242](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-242), [M39-250](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-250), [M39-251](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-251).

Independently gate each optional language binding against exact API/protocol tuple and target. Require exact integer >2^53, rational 1/3, Missing versus Null and opaque outcomes using only admitted carriers; unrepresentable values refuse. A successful Rust fixture does not qualify Python, JS/TS, Java or Go. Missing language-specific run is Unqualified, not conformance by specification.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

In supported synthetic driver pair, carry separate exact integers 9007199254740992 and 9007199254740993 and recover ordered identity without collapse. Negotiate driver lacking exact carrier and expect pre-effect unsupported outcome; no roundtrip test can select a weaker result in same profile. Emit negotiation, codec and application authority as three independent phases.

## Paired interface R091 · L02

[Integration rule L02](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l02) · [Counterpart](../../tests/integration/sdk_compatibility.contract.md).

L02 byte half paired with sdk_compatibility: framed exact integers 9007199254740992 and 9007199254740993 must retain distinct typed values and canonical order under admitted Q. Variant unsupported by negotiated carrier refuses before dispatch even with syntactically valid transport header. Report frame, negotiation and dispatch separately.

## Implementation acceptance R096-TESTS-04

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C04 fixture: two qualified W1 exact carriers preserve logical unknown versus definitive abort under identical success-shaped transport framing. Interrupt after parsing frame but before profile-specific outcome binding and feed unqualified older carrier variant; refuse typed decoding/dispatch rather than call unknown abort. Scope evidence and framing verdict logged separately; no live traffic.

## End-to-end schedule R100-V03-2

[Implementation schedule V03](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v03) · [Step 1](../../fuzz/fuzz_targets/protocol_decode.contract.md#end-to-end-schedule-r100-v03-1) · [Step 3](../../tests/security/malformed_inputs.contract.md#end-to-end-schedule-r100-v03-3). Documentary acceptance only; not executed.

V03 controlled fault: delay final chunk beyond synthetic close and disable normal dispatch; incomplete prefix may consume bounded credit but cannot produce successful frame, dispatch or outcome. Positive complete same tuple decodes, then separately uses qualified driver protocol negotiation; wrong peer profile cannot cause fallback or grant. Release exact buffer/credit once; missing controlled EOF is not pass. Scenario NotRun.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Signoff artifact for R100-V03 binds client/server target-feature-lock tuples, exact registered frame digest, each fragment position and observed synthetic close event. Independent verifier requires zero complete dispatch for prefix-only EOF and unchanged requested profile on wrong-peer refusal; a missing close hook yields Incomplete even if dispatch count is zero. Codec passage alone is not authentication.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require exact qualified negotiation owner samueldb-protocol/src/negotiation.rs, typed codec samueldb-protocol/src/codec.rs and driver side credential-free state through samueldb-client/src/connection.rs before running offline version/carrier matrix. Establish syntax and exact profile tuple first, then authorize any higher-level request. SDK conformance consumes negotiated tuple and preserved typed dispositions separately; unsupported current tag or missing dispatch observer blocks transport signoff without weakening semantics.

## Failure decisions R113

[Effect, cleanup and retry rules](../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R100-V03-2: known synthetic EOF before final frame octet is expected complete-frame refusal; an acknowledged/dispatchable request or implicit weaker carrier after matching gate is Fail. Missing controlled EOF or active credit observer is Incomplete, not safe close. Preserve exact version/feature and fragment transcript; rerun same offline tuple with checked fragmentation, never send it to a deployed listener.

## Master clause reconciliation R117 M50-015

[Pinned master clause M50-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2995-L2995) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m50-015). Reviewed-partial; design only, runtime NotRun.

Driver conformance owner pairs exact negotiated client/server version, feature and type profile with independent request/response records. With appropriate qualified authority simulate terminal publication followed by reply loss and resolve using exact original digest through fresh authorized session; absence of named resolver refuses rather than converting timeout into success or NotSent. Separate wire framing, typed values, authentication and decision parity in evidence.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later exact driver conformance scope. Protocol/driver owners must agree requested and admitted version/features, exact typed carriers and outcome mapping across qualified session. Without matched version/dispatch/authority witness refuse unqualified operation, never silently narrow values or relabel Unknown. Revalidate each client/server/profile tuple after changes and avoid using W1 codec success alone as evidence of SDK/query compatibility.

## Dependency and authority boundary R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

samueldb-protocol/src/codec.rs owns exact typed framing, while samueldb-protocol/src/negotiation.rs and qualified samueldb-server/src/session.rs provide compatible exchange and authorized dispatch. A driver parsing complete legal payload cannot call storage directly or assume session rights; missing independent auth yields zero observed engine dispatch even though parse is clean. Separate no-transport pure fixture from qualified driver conformance.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP07 driver matrix worksheet: freeze exact qualified client/server/version/carrier for adjacent wide values 9007199254740992 and 9007199254740993, plus explicit UnknownOutcome arm. Old incompatible carrier refuses before dispatch or projection rather than collapsing values/status. Record independently prepared bytes, negotiated tuple and actual authorized response evidence separately. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L47: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L41: literal candidate | Review context |
| Compatibility | L1: Rust contract: tests/compatibility/driver_protocol.rs | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L1: Rust contract: tests/compatibility/driver_protocol.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EDE211AF4B8A5F135F12-813FFB0E44 | 12 | requirement_group |
| REQ-EDE211AF4B8A5F135F12-6D2BA34116 | 17 | requirement_group |
| TEST-EDE211AF4B8A5F135F12-A2E94225D0 | 22 | evidence_group |
| TEST-EDE211AF4B8A5F135F12-045C4D0ACB | 61 | evidence_group |
| TEST-EDE211AF4B8A5F135F12-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: In supported synthetic driver pair, carry separate exact integers 9007199254740992 and 9007199254740993 and recover ordered identity without collapse. Negotiate driver lacking exact carrier and expect pre-effect unsupported outcome; no roundtrip test can select a weaker result in same profile. Emit negotiation, codec and application authority as three independent phases. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-EDE211AF4B8A5F135F12-813FFB0E44, REQ-EDE211AF4B8A5F135F12-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R126; L96: samueldb-protocol/src/codec.rs owns exact typed framing, while samueldb-protocol/src/negotiation.rs and qualified samueldb-server/src/session.rs provide compatible exchange and authorized dispatch. A driver parsing complete legal payload cannot call storage directly or assume session rights; missing independent auth yields zero observed engine dispatch even though parse is clean. Separate no-transport pure fixture from qualified driver conformance.; existing IDs TEST-EDE211AF4B8A5F135F12-988B5DEC8E | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: R100-V03-2: known synthetic EOF before final frame octet is expected complete-frame refusal; an acknowledged/dispatchable request or implicit weaker carrier after matching gate is Fail. Missing controlled EOF or active credit observer is Incomplete, not safe close. Preserve exact version/feature and fragment transcript; rerun same offline tuple with checked fragmentation, never send it to a deployed listener. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R133; L102: VP07 driver matrix worksheet: freeze exact qualified client/server/version/carrier for adjacent wide values 9007199254740992 and 9007199254740993, plus explicit UnknownOutcome arm. Old incompatible carrier refuses before dispatch or projection rather than collapsing values/status. Record independently prepared bytes, negotiated tuple and actual authorized response evidence separately. NotRun.; existing IDs TEST-EDE211AF4B8A5F135F12-988B5DEC8E | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-EDE211AF4B8A5F135F12-813FFB0E44, REQ-EDE211AF4B8A5F135F12-6D2BA34116 and existing verification identifiers TEST-EDE211AF4B8A5F135F12-988B5DEC8E are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Registered old/new driver negotiation and synthetic frame corpus → separate codec, auth and dispatch evidence.

Controlling and related design paths: [codec.contract.md](../../crates/samueldb-protocol/src/codec.contract.md) · [negotiation.contract.md](../../crates/samueldb-protocol/src/negotiation.contract.md) · [session.contract.md](../../crates/samueldb-server/src/session.contract.md).

### Normative behaviour and paired acceptance

**REQ-EDE211AF4B8A5F135F12-R154-01.** MUST preserve exact carrier semantics across qualified compatible driver versions

**TEST-EDE211AF4B8A5F135F12-R154-01 (NotRun; verifies REQ-EDE211AF4B8A5F135F12-R154-01).** NotRun: Roundtrip adjacent integers 9007199254740992 and 9007199254740993 in ordered positions; preserve exact adjacent identities; old incompatible carrier refuses pre-effect.

**REQ-EDE211AF4B8A5F135F12-R154-02.** MUST distinguish complete decoding from authenticated scope and dispatch

**TEST-EDE211AF4B8A5F135F12-R154-02 (NotRun; verifies REQ-EDE211AF4B8A5F135F12-R154-02).** NotRun: Send structurally valid fixture through unauthorized driver context; zero engine dispatch despite codec success, no local database shortcut.

### Applicability and remaining decisions

Offline driver matrix and synthetic data only; codec/framing is not session grant.

**Open before D4:** Actual old/new versions, auth observer, EOF/credit counter and independent exact oracle remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
