---
document_id: "SDB-DOC-2BDD29213A47BF3DEBFC"
title: "Rust contract: crates/samueldb-protocol/src/message.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-protocol/src/message.rs"
contract_level: 4
design_path: "crates/samueldb-protocol/src/message.contract.md"
implementation_path: "crates/samueldb-protocol/src/message.rs"
parent_contract: "docs/implementation/crates/protocol.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2BDD29213A47BF3DEBFC-813FFB0E44","REQ-2BDD29213A47BF3DEBFC-6D2BA34116","REQ-2BDD29213A47BF3DEBFC-R154-01","REQ-2BDD29213A47BF3DEBFC-R154-02"]
test_ids: ["TEST-2BDD29213A47BF3DEBFC-A2E94225D0","TEST-2BDD29213A47BF3DEBFC-BD8C88C062","TEST-2BDD29213A47BF3DEBFC-8FD252933C","TEST-2BDD29213A47BF3DEBFC-R154-01","TEST-2BDD29213A47BF3DEBFC-R154-02"]
referenced_requirement_ids: ["F24","F25","F54"]
prior_document_sha256: "c22a79792710ea7d8c64442761afe22ed64118ff69133853a27f19fa4eeac55a"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0eca2495a3764c33f460db1115a3cb7369fe1f44b9b0091b8591bd51d1a6f007"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-2BDD29213A47BF3DEBFC-813FFB0E44","REQ-2BDD29213A47BF3DEBFC-6D2BA34116"],"dependency":["TEST-2BDD29213A47BF3DEBFC-8FD252933C"],"verification":["TEST-2BDD29213A47BF3DEBFC-8FD252933C"]}}
paired_requirement_tests: [{"requirement":"REQ-2BDD29213A47BF3DEBFC-R154-01","test":"TEST-2BDD29213A47BF3DEBFC-R154-01","status":"NotRun"},{"requirement":"REQ-2BDD29213A47BF3DEBFC-R154-02","test":"TEST-2BDD29213A47BF3DEBFC-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-protocol/src/message.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-protocol/src/message.rs` · **Owner:** [protocol authority](../../../docs/implementation/crates/protocol.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F54](../../../docs/implementation/features/F54.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Untrusted typed wire frame/session request → scoped exchange, route or response

This file operates inside the protocol boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check lengths/versions then authenticate/bind, consume credits, close lifecycle and preserve retry semantics

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidInput/Denied/Unsupported/UnknownOutcome according to phase

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Lost connection after durable commit resolves original key without retry under new ID
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Bounded frames and exact transport grants (R079)

Validate message kind and direction/phase before owner handoff. A syntactically valid reply-only message sent in request direction has zero engine calls.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**RouteMessage(inert envelope, live negotiated state, available credit) → routed operation or pre-dispatch refusal.** Check admitted kind/route and scope before handing a frame to its authority; reserve accounting before dispatch and refund exactly once on owner release. One eligible frame consumes its grant, a duplicate frame over insufficient credit dispatches nothing; after owner acceptance transport failures do not prove abort.

## Paired interface R090 · D06

[Integration rule D06](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d06) · [Counterpart](../../../crates/samueldb-protocol/src/codec.contract.md).

**D06 consumer ← Protocol Codec (crates/samueldb-protocol/src/codec.rs).** Require inert typed envelope plus matching admitted session route and current credit before calling dispatch. Valid matching envelope can acquire one exchange reservation; a correctly decoded envelope presented under a different generation cannot spend credit or invoke the owner.

## Implementation acceptance R096-OPS-16

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C16.** With one eligible admitted route and credit, two attempts on the same pinned connection consume only the first available credit under the meter; an envelope on a mismatched session generation cannot spend it. Verify exactly one dispatcher call, explicit terminal release accounting, and no claimed abort when late transport closure follows owner acceptance.

## End-to-end schedule R099-O01-3

[Implementation schedule O01](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o01) · [Step 1](../../../crates/samueldb-protocol/src/version.contract.md#end-to-end-schedule-r099-o01-1) · [Step 2](../../../crates/samueldb-protocol/src/negotiation.contract.md#end-to-end-schedule-r099-o01-2). Documentary acceptance only; not executed.

**O01 · Route with separate authority.** Submit the exact envelope under current bound session and one available operation credit in successful branch. Reuse selected tuple without a live session or after session epoch changes: route zero operations, free temporary frame, and do not claim a decision. Observe one credit use only for successfully handed-off message.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Credit and dispatch sign-off.** In qualified optional W1 run observe actual owner dispatch and metering plus decoder acceptance as separate evidence. Present correctly decoded envelope with stale session generation or unavailable credit, each yielding zero owner calls and no new receipt. Positive yields one dispatch/charge only; independent trace retirement accounts for transport failures after acceptance.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Verify inert decoded message against negotiated version, current bound session context and finite credit before passing to requesting runtime owner. Couple transport completion only to message state and return separately sourced owner result through checked response projection. Missing session/version match or exhausted grant prevents dispatch; transport loss cannot synthesize abort or, by resolution alone, allocate new operation.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Structurally decoded message with stale session or insufficient credit creates no dispatch; retire frame staging. Connection loss after actual owner handoff closes only transport exchange and cannot prove abort. Retry operation only when directed by existing qualified identity/receipt rules under fresh scoped session, not by accidental correlation-token reuse or treating credit return as owner rollback.

## Master clause reconciliation R120 M51-008

[Pinned master clause M51-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3012-L3012) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m51-008). Reviewed-partial; design only, runtime NotRun.

Check driver interoperability per qualified message kind and effect lifecycle, including current admission, exact decoding and terminal disposition projection. An older driver that parses a message but cannot represent an unknown outcome is incompatible for that write route. Do not infer definitive failure from combined socket close and status category, or enable retry identity rewriting to emulate support.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional W1 per-operation routing requires actual session binding and bounded credit in addition to valid encoding, with independent wrong-generation refusal and no owner dispatch. Read-only routing qualification does not attest write or durable resolution. Keep unsupported routes disabled; decoding a frame cannot authorize default dispatch or infer terminal decision.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Protocol uses allowed encoding/core/types/resource/error for inert envelope and checked route inputs, not direct server/security/transaction dependencies. Actual scope and decision arrive through owners. A parsed message/correlation cannot authorize dispatch on its own; stale binding or missing credit refuses without synthesizing authoritative outcome.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**W1 routing worksheet.** In separately qualified scoped authenticated session consume one bounded operation grant for matching request and check actual owner admission once. In stale-generation and exhausted-credit branches present otherwise valid inert message; both produce zero owner calls and temporary frame accounting returned. Record session and namespace as opaque fixture identities, scope denial and bounded grant counts; no assumption that route acceptance certifies durability.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-008

**W1 rational credit.**

- **Input and exact expected result:** For one admitted StreamData containing Rational 1/3 with independently serialized payload p, require both one batch and p+20 bytes of data credit. Output carries exact (1,3); only the actual serialized envelope consumes this allowance.
- **Scope, failure and reviewer evidence:** p+19 bytes or zero batch credit holds/stops data according to profile without a truncated number or premature debit. Evidence includes expected octet count, observed sink and debit/refund counters, not a fabricated stream or durable terminal.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L83: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | L8: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2BDD29213A47BF3DEBFC-813FFB0E44 | 12 | requirement_group |
| REQ-2BDD29213A47BF3DEBFC-6D2BA34116 | 17 | requirement_group |
| TEST-2BDD29213A47BF3DEBFC-A2E94225D0 | 22 | evidence_group |
| TEST-2BDD29213A47BF3DEBFC-BD8C88C062 | 55 | evidence_group |
| TEST-2BDD29213A47BF3DEBFC-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/protocol.md](../../../docs/implementation/crates/protocol.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R085; L36: **RouteMessage(inert envelope, live negotiated state, available credit) → routed operation or pre-dispatch refusal.** Check admitted kind/route and scope before handing a frame to its authority; reserve accounting before dispatch and refund exactly once on owner release. One eligible frame consumes its grant, a duplicate frame over insufficient credit dispatches nothing; after owner acceptance transport failures do not prove abort. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check lengths/versions then authenticate/bind, consume credits, close lifecycle and preserve retry semantics; existing IDs REQ-2BDD29213A47BF3DEBFC-813FFB0E44, REQ-2BDD29213A47BF3DEBFC-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: **Dependency guard:** Protocol uses allowed encoding/core/types/resource/error for inert envelope and checked route inputs, not direct server/security/transaction dependencies. Actual scope and decision arrive through owners. A parsed message/correlation cannot authorize dispatch on its own; stale binding or missing credit refuses without synthesizing authoritative outcome.; existing IDs TEST-2BDD29213A47BF3DEBFC-8FD252933C | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R113; L72: **Failure decisions:** Structurally decoded message with stale session or insufficient credit creates no dispatch; retire frame staging. Connection loss after actual owner handoff closes only transport exchange and cannot prove abort. Retry operation only when directed by existing qualified identity/receipt rules under fresh scoped session, not by accidental correlation-token reuse or treating credit return as owner rollback. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R132; L96: **W1 routing worksheet.** In separately qualified scoped authenticated session consume one bounded operation grant for matching request and check actual owner admission once. In stale-generation and exhausted-credit branches present otherwise valid inert message; both produce zero owner calls and temporary frame accounting returned. Record session and namespace as opaque fixture identities, scope denial and bounded grant counts; no assumption that route acceptance certifies durability.; existing IDs TEST-2BDD29213A47BF3DEBFC-8FD252933C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-2BDD29213A47BF3DEBFC-813FFB0E44, REQ-2BDD29213A47BF3DEBFC-6D2BA34116 and existing verification identifiers TEST-2BDD29213A47BF3DEBFC-8FD252933C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed scoped envelope and correlation/credit roles, with no transaction durability decision.

Controlling and related design paths: [protocol.md](../../../docs/implementation/crates/protocol.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md).

### Normative behaviour and paired acceptance

**REQ-2BDD29213A47BF3DEBFC-R154-01.** MUST preserve message role and correlation independently from durable operation key; do not accept unknown required kind as ordinary request

**TEST-2BDD29213A47BF3DEBFC-R154-01 (NotRun; verifies REQ-2BDD29213A47BF3DEBFC-R154-01).** NotRun: give unknown required message kind with an otherwise well-formed operation key and assert no decoded dispatchable request

**REQ-2BDD29213A47BF3DEBFC-R154-02.** MUST preserve stream-bound credit and terminal tags, refusing stale or cross-stream use before handing off payload

**TEST-2BDD29213A47BF3DEBFC-R154-02 (NotRun; verifies REQ-2BDD29213A47BF3DEBFC-R154-02).** NotRun: inject stream A response under B correlation and verify no B terminal state or result decoded

### Applicability and remaining decisions

Only the existing protocol owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
