---
document_id: "SDB-DOC-197A3FC37CCF40E7FF0B"
title: "Contract: tests/integration/outbox_interchange_and_federation.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/outbox_interchange_and_federation.rs"
contract_level: 5
design_path: "tests/integration/outbox_interchange_and_federation.contract.md"
implementation_path: "tests/integration/outbox_interchange_and_federation.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-197A3FC37CCF40E7FF0B-R154-01","REQ-197A3FC37CCF40E7FF0B-R154-02","REQ-197A3FC37CCF40E7FF0B-R193-01","REQ-197A3FC37CCF40E7FF0B-R196-01","REQ-197A3FC37CCF40E7FF0B-R197-01"]
test_ids: ["TEST-197A3FC37CCF40E7FF0B-440AC05233","TEST-197A3FC37CCF40E7FF0B-A171155531","TEST-197A3FC37CCF40E7FF0B-3F958F8C0E","TEST-197A3FC37CCF40E7FF0B-R154-01","TEST-197A3FC37CCF40E7FF0B-R154-02","TEST-197A3FC37CCF40E7FF0B-R193-01","TEST-197A3FC37CCF40E7FF0B-R196-01","TEST-197A3FC37CCF40E7FF0B-R197-01"]
referenced_requirement_ids: ["P085","P086","P087"]
prior_document_sha256: "b055d3287e9bc067a3cd9dd0defb06c02b2d18a5f066a441bcd9ab387ca2cfad"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6ba0db5b549b3da2a8d5120455fff5e99c8422e793d42ac1366bb53923f251ab"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-197A3FC37CCF40E7FF0B-3F958F8C0E"],"verification":["TEST-197A3FC37CCF40E7FF0B-3F958F8C0E"]}}
paired_requirement_tests: [{"requirement":"REQ-197A3FC37CCF40E7FF0B-R154-01","test":"TEST-197A3FC37CCF40E7FF0B-R154-01","status":"NotRun"},{"requirement":"REQ-197A3FC37CCF40E7FF0B-R154-02","test":"TEST-197A3FC37CCF40E7FF0B-R154-02","status":"NotRun"},{"requirement":"REQ-197A3FC37CCF40E7FF0B-R193-01","test":"TEST-197A3FC37CCF40E7FF0B-R193-01","status":"NotRun"},{"requirement":"REQ-197A3FC37CCF40E7FF0B-R196-01","test":"TEST-197A3FC37CCF40E7FF0B-R196-01","status":"NotRun"},{"requirement":"REQ-197A3FC37CCF40E7FF0B-R197-01","test":"TEST-197A3FC37CCF40E7FF0B-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P085–P087 outbox retention, interchange codec and federated pushdown."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"actual outbox, interchange and remote federation held."}
approved_design_scopes: ["VERIFY-OUTBOX_INTERCHANGE_AND_FEDERATION: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/outbox_interchange_and_federation.rs

**Proposed test source, design only.** Owner: testkit. [P085](../../docs/implementation/245-p085-outbox-recovery-retention.md) · [P086](../../docs/implementation/246-p086-versioned-interchange.md) · [P087](../../docs/implementation/247-p087-federated-predicate-pushdown.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Complete federated observations (R074)

Invalidate remote semantic epoch after a narrow approved predicate. Assert no full projection, new endpoint or credentials leave the scope as automatic fallback. A separately admitted rerun starts a new observation and cannot reuse provisional pages as source proof.

## Independent integration oracles (R082)

Record one authoritative outbox effect, then lose publisher acknowledgement. Replay bound identity and compare exact effect count, receipts, and redelivery evidence separately. Change destination scope and require fresh admission rather than conflating original publication with authority to forward.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Create one outbox event for logical O bound to destination D and immutable cut. Replay exact scoped delivery after response loss; count one logical event even if delivery attempts increase. Offer different D2 with same cursor and verify no cross-destination advancement. Emit distinct source-cut, logical event, delivery and receipt IDs.

## Paired interface R089 · V10

[Integration rule V10](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v10) · [Counterpart](../../tests/fault/offline_reconnect_disposition.contract.md).

V10 destination half paired with offline reconnect fixture: use exact destination binding for O1 and O2 and audit each authoritative mutation count. Replay O1 after observer close and require one original committed effect, while repeat transport bytes remain possible. Route under D2 with same delivery ID must not settle D1. Keep source provisional outcome, destination receipt and outbox subscriber acknowledgement distinct.

## Implementation acceptance R097-TESTS-12

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D12 positive: one authoritative outbox operation establishes event E and an entitled destination receipt. Lose adapter response, replay same bound identity and resolve original receipt with effect count one. Negative changed destination/scoped projection must not acknowledge E for original target; no cross-route prefix advancement. Free session correlation only, retain unconfirmed progress; emit publication and consumer receipt coordinates separately.

## End-to-end schedule R100-V08-1

[Implementation schedule V08](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v08) · [Step 2](../../tests/integration/operational_interfaces.contract.md#end-to-end-schedule-r100-v08-2) · [Step 3](../../tests/integration/sdk_compatibility.contract.md#end-to-end-schedule-r100-v08-3). Documentary acceptance only; not executed.

V08 setup: one original authorized destination event E at source cut C, scoped operation O and destination D. Freeze independent source transaction and destination receipt expectations; new connection correlation is deliberately separate, and alternate D2 shares same display transport label only. Scenario NotRun.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-V08-1 bind source cut C, outbox event E, exact O and destination identity independently of shared labels. Establish documented expected logical-event count separate from transport deliveries and authorized receipt generation. A control that never observes destination binding cannot prove denial of D2; classify Incomplete rather than success from no event output alone.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Wire after samueldb-stream/src/publisher.rs owns delivery projection and samueldb-query/src/federation.rs can verify scoped source completion where invoked; keep protocols separately qualified. Stage independent E/O/source-cut/destination identities and effect ledger, then capture delivery/replay and fresh receipt authority. Interchange review consumes logical outbox event, delivery attempt and downstream proof as distinct evidence; missing authorized routing or settlement witness blocks completion.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R100-V08-1: stable E/O/D permits original receipt resolution, not cross-destination settlement or repeated logical event on exact replay. Reached D2 prefix advancement without separate authorized target proof is Fail; missing independent source effect or destination-binding witness is Incomplete. Keep immutable source/delivery ledger and close old correlations, rerun exact scoped destination fixture rather than forwarding real delivery.

## Master clause reconciliation R117 M44-010

[Pinned master clause M44-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2882-L2882) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m44-010). Reviewed-partial; design only, runtime NotRun.

Outbox/governance test owner compares authorized audit record of ACK progress with independently counted logical publisher effect after transport duplication. Exact audit proof must retain scoped operation and ordered delivery checkpoint without certifying a second destination effect. A separately projected redacted audit identity cannot be used as private transaction idempotency key; verify proof scope/control and fragment omission separately from archive hash.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later independent qualified outbox/receipt and federated source flows. Source/receiver owners must demonstrate original scoped effect, destination authority and source completion where claimed; a later duplicate attempt does not prove exactly-once delivery. Missing proof leaves progress uncertain and blocks cross-target settlement, never re-applying under new identity. Requalify transport/route or retention/receipt versions under exact source/destination scope.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Acquire exact admitted delivery through samueldb-stream/src/publisher.rs and separately prove source completion via samueldb-query/src/federation.rs when relevant. A test ACK or transport fixture cannot write actual event routing, settle foreign destination or authorize repeated effects. Missing scoped delivery/progress or required source certificate stops ordinary completed verdict and preserves original unresolved delivery identity.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR13 fixture: one logical outbox event E for original scoped O→D, then lose acknowledgement, redeliver and resolve. Independent oracle one logical effect with potentially multiple transport attempts; altered target D2 cannot settle original prefix. Preserve exact route/destination scope and invocation/disposition counters, no hidden receipt payload in fixture artifacts. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L70: Dependency and authority boundary R129 | Review section |
| Does not own | L70: Dependency and authority boundary R129 | Review section |
| Requirements | L6: literal candidate | Review context |
| Invariants | L26: literal candidate | Review context |
| Dependencies | L46: Build prerequisites and handoff R111 | Review section |
| Data model | L14: literal candidate | Review context |
| Interfaces | L16: Implementation handoff R087 | Review section |
| Behaviour | L20: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/outbox_interchange_and_federation.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L54: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L52: Failure decisions R115 | Review section |
| Recovery | L52: Failure decisions R115 | Review section |
| Serialization | L50: literal candidate | Review context |
| Compatibility | L64: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/outbox_interchange_and_federation.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-197A3FC37CCF40E7FF0B-440AC05233 | 5 | evidence_group |
| TEST-197A3FC37CCF40E7FF0B-A171155531 | 40 | evidence_group |
| TEST-197A3FC37CCF40E7FF0B-3F958F8C0E | 76 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L17–22, Implementation handoff R087; L21: Create one outbox event for logical O bound to destination D and immutable cut. Replay exact scoped delivery after response loss; count one logical event even if delivery attempts increase. Offer different D2 with same cursor and verify no cross-destination advancement. Emit distinct source-cut, logical event, delivery and receipt IDs. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L71–76, Dependency and authority boundary R129; L75: Acquire exact admitted delivery through samueldb-stream/src/publisher.rs and separately prove source completion via samueldb-query/src/federation.rs when relevant. A test ACK or transport fixture cannot write actual event routing, settle foreign destination or authorize repeated effects. Missing scoped delivery/progress or required source certificate stops ordinary completed verdict and preserves original unresolved delivery identity.; existing IDs TEST-197A3FC37CCF40E7FF0B-3F958F8C0E | Review applicability and completeness |
| Failure/recovery | L53–58, Failure decisions R115; L57: R100-V08-1: stable E/O/D permits original receipt resolution, not cross-destination settlement or repeated logical event on exact replay. Reached D2 prefix advancement without separate authorized target proof is Fail; missing independent source effect or destination-binding witness is Incomplete. Keep immutable source/delivery ledger and close old correlations, rerun exact scoped destination fixture rather than forwarding real delivery. | Review applicability and completeness |
| Acceptance evidence | L77–83, Implementation evidence packet R134; L81: WR13 fixture: one logical outbox event E for original scoped O→D, then lose acknowledgement, redeliver and resolve. Independent oracle one logical effect with potentially multiple transport attempts; altered target D2 cannot settle original prefix. Preserve exact route/destination scope and invocation/disposition counters, no hidden receipt payload in fixture artifacts. NotRun.; existing IDs TEST-197A3FC37CCF40E7FF0B-3F958F8C0E | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Outbox, interchange and federation integration harness compares owner effect receipts, typed envelopes and separate forward admission evidence.

Controlling and related design paths: [245-p085-outbox-recovery-retention.md](../../docs/implementation/245-p085-outbox-recovery-retention.md) · [246-p086-versioned-interchange.md](../../docs/implementation/246-p086-versioned-interchange.md) · [247-p087-federated-predicate-pushdown.md](../../docs/implementation/247-p087-federated-predicate-pushdown.md).

### Normative behaviour and paired acceptance

**REQ-197A3FC37CCF40E7FF0B-R154-01.** An outbox retry after lost acknowledgement MUST preserve bound effect identity and distinguish redelivery from second authority effect.

**TEST-197A3FC37CCF40E7FF0B-R154-01 (NotRun; verifies REQ-197A3FC37CCF40E7FF0B-R154-01).** NotRun: Record effect O and lose publisher ACK after receiver accepts; replay O. Assert authoritative effect count one, receipt identity unchanged, any redelivery separately evidenced.

**REQ-197A3FC37CCF40E7FF0B-R154-02.** Changed destination scope MUST undergo fresh forwarding admission instead of inheriting original outbox publication.

**TEST-197A3FC37CCF40E7FF0B-R154-02 (NotRun; verifies REQ-197A3FC37CCF40E7FF0B-R154-02).** NotRun: After valid publication to D1 request forwarding same envelope to D2 without scope; assert no D2 sends or new authority effect.

### Applicability and remaining decisions

Typed portability and predicate pushdown retain separate feature gates; synthetic destination.

**Open before D4:** Actual cross-provider receipt/route evidence and typed interchange remain untested.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Carry original effect identity, exact interchange version and remote predicate proof separately. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [245-p085-outbox-recovery-retention.md](../../docs/implementation/245-p085-outbox-recovery-retention.md) · [246-p086-versioned-interchange.md](../../docs/implementation/246-p086-versioned-interchange.md) · [247-p087-federated-predicate-pushdown.md](../../docs/implementation/247-p087-federated-predicate-pushdown.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [420-r089-paired-interface-consistency-review.md](../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [offline_reconnect_disposition.contract.md](../fault/offline_reconnect_disposition.contract.md) · [428-r097-complete-acceptance-inventory.md](../../docs/implementation/428-r097-complete-acceptance-inventory.md) · [431-r100-end-to-end-schedules-round-three.md](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md).

**REQ-197A3FC37CCF40E7FF0B-R193-01.** Outbox retry MUST NOT fabricate a new owner commit; pushed predicate semantics must match the declared local exact oracle.

**TEST-197A3FC37CCF40E7FF0B-R193-01 (NotRun; verifies REQ-197A3FC37CCF40E7FF0B-R193-01).** Two source rows 1 and 2, predicate >1; expected [2]. Retry original outbox effect with lost acknowledgement, verify one owner receipt; unsupported version or non-equivalent remote predicate yields refusal/no completeness claim. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P085–P087 outbox retention, interchange codec and federated pushdown..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

CLIENT-EXCHANGE0 exact independent source page fixture, no outbox or interchange claim. New independently proposed verification-only attachment: existing source tests/integration/outbox_interchange_and_federation.rs as one private child module of crates/samueldb-client/src/foreign_source.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector client-exchange0-reference (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/outbox_interchange_and_federation.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-client/Cargo.toml.contract.md) · [foreign_source.contract.md](../../crates/samueldb-client/src/foreign_source.contract.md) · [353-r052-durable-client-compatibility.md](../../docs/implementation/353-r052-durable-client-compatibility.md).

**REQ-197A3FC37CCF40E7FF0B-R196-01.** Matching source scope and exact ordinal/terminal marker MUST remain independent of real delivered rows and externally committed effect.

**TEST-197A3FC37CCF40E7FF0B-R196-01 (NotRun; verifies REQ-197A3FC37CCF40E7FF0B-R196-01).** NotRun: CE0-05 complete C p0 then C p1 with complete marker produces candidate complete boundary. Swap projection digest on p1 or omit final complete marker; no complete result, same original C candidate close disposition. Independent tuple/expected ordinal and marker table, zero effect dispatch. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** actual outbox, interchange and remote federation held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/outbox_interchange_and_federation.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-OUTBOX_INTERCHANGE_AND_FEDERATION. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-197A3FC37CCF40E7FF0B-R197-01.** Preserve exact approved role tests/integration/outbox_interchange_and_federation.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-197A3FC37CCF40E7FF0B-R197-01 (NotRun; verifies REQ-197A3FC37CCF40E7FF0B-R197-01).** RV197-APPROVAL: compare exact tests/integration/outbox_interchange_and_federation.contract.md membership and scope VERIFY-OUTBOX_INTERCHANGE_AND_FEDERATION with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected local implementation evidence

Implemented exact private child. actual exact_projection_and_complete_terminal_are_both_required compares scope, ordinal, projection, complete terminal, closed continuation; local selected evidence passed; no outbox or effect dispatch.
