---
document_id: "SDB-DOC-D1E177684D7014516510"
title: "Rust contract: fuzz/fuzz_targets/protocol_decode.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "fuzz/fuzz_targets/protocol_decode.rs"
contract_level: 5
design_path: "fuzz/fuzz_targets/protocol_decode.contract.md"
implementation_path: "fuzz/fuzz_targets/protocol_decode.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D1E177684D7014516510-813FFB0E44","REQ-D1E177684D7014516510-6D2BA34116","REQ-D1E177684D7014516510-R154-01","REQ-D1E177684D7014516510-R154-02"]
test_ids: ["TEST-D1E177684D7014516510-A2E94225D0","TEST-D1E177684D7014516510-054E306228","TEST-D1E177684D7014516510-65BCA1FC25","TEST-D1E177684D7014516510-R154-01","TEST-D1E177684D7014516510-R154-02"]
referenced_requirement_ids: ["F02","F24","P099"]
prior_document_sha256: "cfe9d27499e3c3f1c32ac3f92d3a9a6cbe223c40039df59f0de2205fb9286097"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fbc47f92711fa65c52f6d6fb796ec6cd2b7b08f9d19a2f7f77e655ce0b18d6ac"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D1E177684D7014516510-813FFB0E44","REQ-D1E177684D7014516510-6D2BA34116"],"dependency":["TEST-D1E177684D7014516510-65BCA1FC25"],"verification":["TEST-D1E177684D7014516510-65BCA1FC25"]}}
paired_requirement_tests: [{"requirement":"REQ-D1E177684D7014516510-R154-01","test":"TEST-D1E177684D7014516510-R154-01","status":"NotRun"},{"requirement":"REQ-D1E177684D7014516510-R154-02","test":"TEST-D1E177684D7014516510-R154-02","status":"NotRun"}]
---

# Rust contract: fuzz/fuzz_targets/protocol_decode.rs

**Status:** proposed design; source not included. **Target type:** Bounded fuzz target.  
**Source:** `fuzz/fuzz_targets/protocol_decode.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../docs/implementation/features/F02.md), [F24](../../docs/implementation/features/F24.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
W1 frame boundary and negotiation fuzz entry point: consume declared scoped synthetic inputs and return a typed "fuzz target" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Require accepted typed framing within grants and safe deterministic rejection of truncated/unsupported variants before effects.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Defensive scope and parser properties (R082)

Partition registered legal synthetic byte frames at reproducible offsets. If transport provides all bytes within the same qualifying grant, full typed frame verdict matches whole-buffer verdict; early close never yields successful dispatch. Assert bounded buffering and no session minting from the pure codec.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M45-007](../../docs/implementation/414-r083-master-clause-contract-audit.md#m45-007).

Fragment one registered legal exact typed frame across reproducible read splits. When all fragments arrive and grant suffices it matches the whole-frame verdict, while early EOF never yields a complete dispatchable frame. Test credit/resource observation independently of decoder verdict; no sockets or real credentials.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

From an authorized registered fixture frame, fuzz benign chunk schedules carrying all bytes and schedules stopping at each boundary. Same byte order and grant yield same complete decode, while early termination has no dispatch observation. Track effective charged bytes from an independent framed-length oracle and distinguish codec acceptance from authentication.

## Paired interface R089 · V06

[Integration rule V06](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v06) · [Counterpart](../../tests/compatibility/w1_scoped_sessions.contract.md).

V06 codec half paired with tests/compatibility/w1_scoped_sessions: take a registered synthetic complete frame, feed deterministic fragment offsets at 1 and final-1, verify equivalent full decoded structure under same credit. Stop after the last complete prefix fragment and assert no successful complete frame. Evidence includes frame completeness and charged bytes without any authentication stamp.

## Implementation acceptance R097-TESTS-06

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D06 positive: take qualified binary golden frame, chunk into one-byte events under exact sufficient reservation, and compare complete consumption and typed output against unchanged whole-frame control. Negative drop final byte while preserving prefix validity; no complete message dispatch or session binding. Return buffers, record grant, synthetically injected EOF and structural verdict; no real sockets.

## End-to-end schedule R100-V03-1

[Implementation schedule V03](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v03) · [Step 2](../../tests/compatibility/driver_protocol.contract.md#end-to-end-schedule-r100-v03-2) · [Step 3](../../tests/security/malformed_inputs.contract.md#end-to-end-schedule-r100-v03-3). Documentary acceptance only; not executed.

V03 setup: one published valid W1 synthetic frame with fixed type/length and adequate credit, and a chunk schedule stopping one byte short. Freeze expected canonical typed decode and verified request metadata independently of session authorization. Never attach sockets or real credentials. Scenario NotRun.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R100-V03-1 sign-off fixes codec build, registered frame digest/type and reproducible chunk schedule under an independently bounded credit grant. Withhold last byte and observe actual synthetic EOF: no complete frame and no approved dispatch, versus full-frame typed control. Missing close/credit/codec instrumentation leaves Incomplete; decoder fixture never establishes authentication or real network behavior.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Wire only after samueldb-protocol/src/framing.rs and samueldb-protocol/src/codec.rs independently qualify the chosen W1 frame tuple, with offline published frame seeds and deterministic synthetic fragmentation inputs. Measure incomplete vs complete decoding before handing evidence to driver compatibility; do not depend on server dispatch or authentication. Missing fixture registry or EOF/credit observation blocks framing proof; this target cannot enable W1 on G1-V.

## Failure decisions R113

[Effect, cleanup and retry rules](../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R100-V03-1: truncated synthetic frame ending one octet short is expected refusal; counted complete decode or dispatch after reached EOF is Fail. If test stops before EOF hook or lacks independent consumption counter, classify Incomplete. Save seed/fragment schedule and typed event digest, not real credentials; rerun in offline fresh adapter instance with equivalent frame and grant.

## Master clause reconciliation R118 M44-006

[Pinned master clause M44-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2878-L2878) · [Reconciliation register](../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m44-006). Reviewed-partial; design only, runtime NotRun.

Bound defensive malformed-input smoke to published legal frame family, deterministic fragmented delivery and intentionally incomplete synthetic EOF in offline runner. Independent observer tracks complete framed input, credit released and actual dispatch count; incomplete request cannot become an accepted ordinary effect. Keep pure decoder verdict separate from authorization and use only approved bounded frame fixtures, no connected targets.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later W1 pure frame/codec lane, not authentication or first embedded launch. Protocol evidence owner requires approved registry/length/credit and full-consumption versus synthetic short-prefix observations. Missing actual EOF/credit observer marks Incomplete and cannot qualify transport startup. Requalify affected fixture corpus with codec/limit/version changes; no dispatch, listener, real network or scope evidence in pure parser.

## Dependency and authority boundary R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

The harness observes pure decode through samueldb-protocol/src/framing.rs and samueldb-protocol/src/codec.rs, and must not attach transport listener, session constructor or driver dispatch to claim stronger proof. Inject synthetic short EOF and record no full frame/credit leak; any reached complete dispatch indicates invalid harness boundary. Qualified codec positive remains structural evidence, not authorization or provider conformance.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ01 W1 framing worksheet: preserve one approved frame fixture digest and its exact chunk offsets under verified codec/version and credit. Complete synthetic frame must match the intact byte and typed-message oracle, while prefix ending before final byte yields no dispatchable frame. Review packet retains EOF, charged buffer curve, and whole-frame verdict independently; no credential, network or authorized-session evidence is inferred. NotRun.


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
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L23: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D1E177684D7014516510-813FFB0E44 | 12 | requirement_group |
| REQ-D1E177684D7014516510-6D2BA34116 | 17 | requirement_group |
| TEST-D1E177684D7014516510-A2E94225D0 | 22 | evidence_group |
| TEST-D1E177684D7014516510-054E306228 | 61 | evidence_group |
| TEST-D1E177684D7014516510-65BCA1FC25 | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: From an authorized registered fixture frame, fuzz benign chunk schedules carrying all bytes and schedules stopping at each boundary. Same byte order and grant yield same complete decode, while early termination has no dispatch observation. Track effective charged bytes from an independent framed-length oracle and distinguish codec acceptance from authentication. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-D1E177684D7014516510-813FFB0E44, REQ-D1E177684D7014516510-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R126; L96: The harness observes pure decode through samueldb-protocol/src/framing.rs and samueldb-protocol/src/codec.rs, and must not attach transport listener, session constructor or driver dispatch to claim stronger proof. Inject synthetic short EOF and record no full frame/credit leak; any reached complete dispatch indicates invalid harness boundary. Qualified codec positive remains structural evidence, not authorization or provider conformance.; existing IDs TEST-D1E177684D7014516510-65BCA1FC25 | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: R100-V03-1: truncated synthetic frame ending one octet short is expected refusal; counted complete decode or dispatch after reached EOF is Fail. If test stops before EOF hook or lacks independent consumption counter, classify Incomplete. Save seed/fragment schedule and typed event digest, not real credentials; rerun in offline fresh adapter instance with equivalent frame and grant. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R132; L102: VQ01 W1 framing worksheet: preserve one approved frame fixture digest and its exact chunk offsets under verified codec/version and credit. Complete synthetic frame must match the intact byte and typed-message oracle, while prefix ending before final byte yields no dispatchable frame. Review packet retains EOF, charged buffer curve, and whole-frame verdict independently; no credential, network or authorized-session evidence is inferred. NotRun.; existing IDs TEST-D1E177684D7014516510-65BCA1FC25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D1E177684D7014516510-813FFB0E44, REQ-D1E177684D7014516510-6D2BA34116 and existing verification identifiers TEST-D1E177684D7014516510-65BCA1FC25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic bounded frame bytes, registered version, fragmentation and EOF schedule → pure decoder observations.

Controlling and related design paths: [framing.contract.md](../../crates/samueldb-protocol/src/framing.contract.md) · [codec.contract.md](../../crates/samueldb-protocol/src/codec.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

### Normative behaviour and paired acceptance

**REQ-D1E177684D7014516510-R154-01.** MUST preserve codec result for equal complete byte sequence regardless benign fragmentation

**TEST-D1E177684D7014516510-R154-01 (NotRun; verifies REQ-D1E177684D7014516510-R154-01).** NotRun: Replay same legal synthetic frame split at every byte position within grant; complete decode and independent charged-byte oracle agree.

**REQ-D1E177684D7014516510-R154-02.** MUST reject truncated frame and never derive dispatch/authentication from valid decoding

**TEST-D1E177684D7014516510-R154-02 (NotRun; verifies REQ-D1E177684D7014516510-R154-02).** NotRun: Terminate one octet early; no complete frame and no dispatch, bounded credit observation; if EOF hook absent report Incomplete.

### Applicability and remaining decisions

Isolated codec-only fuzz harness; no live listener, session construction, real credentials or network.

**Open before D4:** Actual seed replay, independent consumed-byte counter and clean decoder boundary remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
