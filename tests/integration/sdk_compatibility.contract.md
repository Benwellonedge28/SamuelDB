---
document_id: "SDB-DOC-73316AD317505DACC76E"
title: "Contract: tests/integration/sdk_compatibility.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "tests/integration/sdk_compatibility.rs"
contract_level: 5
design_path: "tests/integration/sdk_compatibility.contract.md"
implementation_path: "tests/integration/sdk_compatibility.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-73316AD317505DACC76E-R154-01","REQ-73316AD317505DACC76E-R154-02","REQ-73316AD317505DACC76E-R193-01","REQ-73316AD317505DACC76E-R197-01","REQ-73316AD317505DACC76E-R198-01","REQ-73316AD317505DACC76E-R237-01"]
test_ids: ["TEST-73316AD317505DACC76E-440AC05233","TEST-73316AD317505DACC76E-7380118847","TEST-73316AD317505DACC76E-1AC4DDC351","TEST-73316AD317505DACC76E-R154-01","TEST-73316AD317505DACC76E-R154-02","TEST-73316AD317505DACC76E-R193-01","TEST-73316AD317505DACC76E-R197-01","TEST-73316AD317505DACC76E-R198-01","TEST-73316AD317505DACC76E-R237-01"]
referenced_requirement_ids: ["P061","P062","P063","P064","P065","P066","P099"]
prior_document_sha256: "2392fc1c4d4989c30a401bbe97c8a9d8defd2f6b75a3c8f60faabfad73234196"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7b24588cec05556fd4fbcf7ee8da416d5968c041c68cce6a3fdafb6f2c9bc999"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-73316AD317505DACC76E-1AC4DDC351"],"verification":["TEST-73316AD317505DACC76E-1AC4DDC351"]}}
paired_requirement_tests: [{"requirement":"REQ-73316AD317505DACC76E-R154-01","test":"TEST-73316AD317505DACC76E-R154-01","status":"NotRun"},{"requirement":"REQ-73316AD317505DACC76E-R154-02","test":"TEST-73316AD317505DACC76E-R154-02","status":"NotRun"},{"requirement":"REQ-73316AD317505DACC76E-R193-01","test":"TEST-73316AD317505DACC76E-R193-01","status":"NotRun"},{"requirement":"REQ-73316AD317505DACC76E-R197-01","test":"TEST-73316AD317505DACC76E-R197-01","status":"NotRun"},{"requirement":"REQ-73316AD317505DACC76E-R198-01","test":"TEST-73316AD317505DACC76E-R198-01","status":"NotRun"},{"requirement":"REQ-73316AD317505DACC76E-R237-01","test":"TEST-73316AD317505DACC76E-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P061–P066 exact SDK/transport profile, language host qualifications and retirement rule."}
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of exact native local Rust SDK public wrapper and separately selected same-owner compatibility verification target; no remote/W1/durable/cross-language SDK claim."}
approved_design_scopes: ["RSDK-LOCAL1-VERIFY: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/sdk_compatibility.rs

**Proposed test source, design only.** Owner: testkit. [P061](../../docs/implementation/289-p061-rust-sdk-lifecycle.md) · [P062](../../docs/implementation/290-p062-python-exact-api.md) · [P063](../../docs/implementation/291-p063-js-typescript-exact-api.md) · [P064](../../docs/implementation/292-p064-java-exact-api.md) · [P065](../../docs/implementation/293-p065-go-exact-api.md) · [P066](../../docs/implementation/294-p066-c-compatible-process-protocol.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Frozen prepared invocations across catalog changes (R072)

Bind 7 and 8 concurrently, reserve in reverse order and verify each reads its own value. A same-signature CHECK revision changed after Bind prevents executing the staged write. Race Deallocate with reservations, and resolve original committed lost reply after Deallocate under current receipt permission. Assert zero new statements are sent.

## Generation-bound cancellation and effect resolution (R075)

Reuse transport request ID on new session generation and send delayed cancel from old generation; no effect on new work. Race cancel before handoff (zero engine calls) and after handoff (single cooperative signal); complete original durable commit despite cancel ACK and Resolve it once. Keep grant until worker drain.

## Service drain and separate restart readiness (R078)

Hold admitted write while listener withdraws; stale health success arrives and new request refuses before handoff. Original write commits but its terminal frame truncates. Qualified restart resolves once; prior provider ownership still present blocks new writer. Old session callback cannot address new session.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M50-013](../../docs/implementation/414-r083-master-clause-contract-audit.md#m50-013).

Matrix labels each old/new build and requested profile independently for read-only decode, read dispatch, mutation and receipt resolution. An older reader may refuse unknown required tags but must not report success at a weaker negotiated guarantee. Compare exact tagged dispositions without requiring wire compatibility where the policy disallows it.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M27-001](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m27-001), [M53-003](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-003).

Exercise the same scoped generic fixture through Rust embedded and separately qualified remote entry points. A profile offered by one endpoint but unsupported by the other yields no interoperability proof; compare typed values, stable scope and authority dispositions, not only displayed rows.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Compare SDK one qualified version with old consumer on a precise codec and receipt matrix. A replay-proof shape recognized only by new SDK must produce explicit refusal in old adapter rather than success with receipt field omitted. Emit build/features/target and exact semantic result observations separately from compilation.

## Paired interface R091 · L02

[Integration rule L02](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l02) · [Counterpart](../../tests/compatibility/driver_protocol.contract.md).

L02 caller half: old/new SDKs consume Q only under independent exact carrier qualification. Any floating convenience adapter collapsing those adjacent values refuses or exposes an approved alternate exact carrier; control retains both values. Record exact client build, active feature/target and distinct typed outcome evidence.

## Implementation acceptance R097-TESTS-15

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D15 positive: authorized supported client resolves definitive abort and unknown outcome as distinct scoped values under admitted profile. Negative client supporting row decoding only or unsupported terminal discriminant refuses receipt projection instead of converting unknown to success or abort. Profile negotiation withholds unsupported functions, cleanup frees connection-local handles only; durable outcome authority unchanged.

## End-to-end schedule R100-V08-3

[Implementation schedule V08](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v08) · [Step 1](../../tests/integration/outbox_interchange_and_federation.contract.md#end-to-end-schedule-r100-v08-1) · [Step 2](../../tests/integration/operational_interfaces.contract.md#end-to-end-schedule-r100-v08-2). Documentary acceptance only; not executed.

V08 independent observable: in admitted adapter version, distinguish original destination receipt, logical subscription delivery attempts and one committed effect. Refused Resolve under different destination cannot increment source prefix or rewrite original disposition. Older unsupported carrier must indicate capability refusal rather than collapse original Unknown into NotSent. Measure effect count and acknowledgement progression independently. Scenario NotRun.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-V08-3 attach exact SDK/protocol/carrier version and independently corroborated one committed destination effect, visible transport delivery attempts and receipt/ack authority. Different destination Resolve cannot advance prefix or reinterpret Unknown as NotSent. Missing acknowledgement or capability-refusal observation is Incomplete rather than successful replay semantics by status code.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build against qualified public facade sdks/rust/src/lib.rs and compatible typed transport from samueldb-protocol/src/negotiation.rs and samueldb-protocol/src/codec.rs. Select exact client/build/feature matrix before exercising scoped terminal and exact carrier fixtures. Release documentation consumes adapter-specific proof, not transitive compiler success; missing carrier or unsupported older SDK descriptor blocks that pair rather than down-converting outcomes.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R100-V08-3: wrong destination Resolve must not move source prefix or convert original Unknown into NotSent. Reached incorrect attribution, extra committed effect or unauthorized receipt projection is Fail; missing actual ack/target witness is Incomplete, unsupported adapter explicit. Preserve scoping/digest and expected fixture identities without credentials, release short-lived correlations only, then rerun identical SDK/protocol matrix on fresh authorized scoped sessions.

## Master clause reconciliation R119 M40-014

[Pinned master clause M40-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2815-L2815) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m40-014). Reviewed-partial; design only, runtime NotRun.

Under a separately qualified tagged exact SDK carrier, compare independently specified serialization/rebinding of Integer 2^53+1, Rational 1/3 and explicit Null in a single finite fixture. Decompose canonical payload equality, typed domain identity and authorized decode separately. Older adapter missing one required exact carrier refuses before silently narrowing or omitting it; user-visible display equality is not serialization parity.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SDK/protocol/carrier matrix, distinct from native core and old-reader byte compatibility. SDK/driver owner must demonstrate exact values and preserved typed outcomes per client/version/target under current authorized semantics. Missing carrier or resolver leaves pair unsupported/refused, not narrowed or guessed NotSent. Requalify every affected pair after SDK/ABI/profile changes rather than inherit latest passing client.

## Dependency and authority boundary R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Adapter consumes typed negotiation through samueldb-protocol/src/negotiation.rs and exact codec through samueldb-protocol/src/codec.rs, with outcome resolution owned separately by samueldb-client/src/transaction.rs using authority proof. Test SDK cannot fabricate receipt from transport ID or open a native provider to bypass version/profile mismatch. Deliberately missing exact carrier must refuse without dispatch/effect and be logged separately from parser success.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ20 carrier worksheet: freeze exact SDK/driver/build tuple and independent positive Integer 9007199254740993, Rational 1/3 and authorized Unknown versus definitely aborted outcome. Unsupported old carrier refuses before narrowing, dropping variant or generating NotSent. Preserve negotiated active versions and raw canonical typed comparisons in synthetic fixtures, and separate compile success from interacting scoped semantics. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-008

**Decimal scale equality.**

- **Input and exact expected result:** Later qualified exact SDK: for E=10^30, Decimal(1200,E−2) and Decimal(12,E) normalize to same coefficient/exponent and canonical value, independently counting two trailing decimal zeros. If separately admitted scale metadata requests a specific presentation it remains distinct, not recovered from CV1 canonical bytes.
- **Scope, failure and reviewer evidence:** SDK refusing unrepresentable exponent or presentation remains distinct from mathematical inequality and must never narrow to native floating. Retain approved client/carrier profile, exact normalized pair and independently checked scope/metadata, not a throughput result. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L86: Dependency and authority boundary R126 | Review section |
| Does not own | L86: Dependency and authority boundary R126 | Review section |
| Requirements | L20: P099 · Contract-level requirement audit (R083) | Review section |
| Invariants | L24: literal candidate | Review context |
| Dependencies | L62: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L32: Implementation handoff R087 | Review section |
| Behaviour | L36: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/sdk_compatibility.rs | Review section |
| Concurrency | L18: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L78: literal candidate | Review context |
| Resource safety | L14: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L68: Failure decisions R116 | Review section |
| Recovery | L68: Failure decisions R116 | Review section |
| Serialization | L24: literal candidate | Review context |
| Compatibility | L1: Contract: tests/integration/sdk_compatibility.rs | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/sdk_compatibility.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L20: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-73316AD317505DACC76E-440AC05233 | 5 | evidence_group |
| TEST-73316AD317505DACC76E-7380118847 | 56 | evidence_group |
| TEST-73316AD317505DACC76E-1AC4DDC351 | 92 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L33–38, Implementation handoff R087; L37: Compare SDK one qualified version with old consumer on a precise codec and receipt matrix. A replay-proof shape recognized only by new SDK must produce explicit refusal in old adapter rather than success with receipt field omitted. Emit build/features/target and exact semantic result observations separately from compilation. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L87–92, Dependency and authority boundary R126; L91: Adapter consumes typed negotiation through samueldb-protocol/src/negotiation.rs and exact codec through samueldb-protocol/src/codec.rs, with outcome resolution owned separately by samueldb-client/src/transaction.rs using authority proof. Test SDK cannot fabricate receipt from transport ID or open a native provider to bypass version/profile mismatch. Deliberately missing exact carrier must refuse without dispatch/effect and be logged separately from parser success.; existing IDs TEST-73316AD317505DACC76E-1AC4DDC351 | Review applicability and completeness |
| Failure/recovery | L69–74, Failure decisions R116; L73: R100-V08-3: wrong destination Resolve must not move source prefix or convert original Unknown into NotSent. Reached incorrect attribution, extra committed effect or unauthorized receipt projection is Fail; missing actual ack/target witness is Incomplete, unsupported adapter explicit. Preserve scoping/digest and expected fixture identities without credentials, release short-lived correlations only, then rerun identical SDK/protocol matrix on fresh authorized scoped sessions. | Review applicability and completeness |
| Acceptance evidence | L93–98, Implementation evidence packet R132; L97: VQ20 carrier worksheet: freeze exact SDK/driver/build tuple and independent positive Integer 9007199254740993, Rational 1/3 and authorized Unknown versus definitely aborted outcome. Unsupported old carrier refuses before narrowing, dropping variant or generating NotSent. Preserve negotiated active versions and raw canonical typed comparisons in synthetic fixtures, and separate compile success from interacting scoped semantics. NotRun.; existing IDs TEST-73316AD317505DACC76E-1AC4DDC351 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic old/new SDK, exact codec/version and receipt cases → separate compile, negotiation and semantic observations.

Controlling and related design paths: [negotiation.contract.md](../../crates/samueldb-protocol/src/negotiation.contract.md) · [codec.contract.md](../../crates/samueldb-protocol/src/codec.contract.md) · [transaction.contract.md](../../crates/samueldb-client/src/transaction.contract.md).

### Normative behaviour and paired acceptance

**REQ-73316AD317505DACC76E-R154-01.** MUST refuse replay-proof shape unsupported by old SDK rather than omit a required field and report success

**TEST-73316AD317505DACC76E-R154-01 (NotRun; verifies REQ-73316AD317505DACC76E-R154-01).** NotRun: New qualified SDK accepts documented replay shape; older adapter lacking field support must refuse before effect, not roundtrip weakened receipt.

**REQ-73316AD317505DACC76E-R154-02.** MUST keep original unknown outcome tied to scoped destination across adapter rollover

**TEST-73316AD317505DACC76E-R154-02 (NotRun; verifies REQ-73316AD317505DACC76E-R154-02).** NotRun: Resolve under wrong destination after lost ack; verify source prefix unchanged and original Unknown remains, not converted to NotSent or repeated effect.

### Applicability and remaining decisions

Offline SDK compatibility tests; no provider bypass or live connection/credentials.

**Open before D4:** Actual version matrix, exact carrier and independent scope/ack observer remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Compare exact tagged values and original operation state across independently qualified adapters; distinguish host activation from common wire agreement. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [289-p061-rust-sdk-lifecycle.md](../../docs/implementation/289-p061-rust-sdk-lifecycle.md) · [290-p062-python-exact-api.md](../../docs/implementation/290-p062-python-exact-api.md) · [291-p063-js-typescript-exact-api.md](../../docs/implementation/291-p063-js-typescript-exact-api.md) · [292-p064-java-exact-api.md](../../docs/implementation/292-p064-java-exact-api.md) · [293-p065-go-exact-api.md](../../docs/implementation/293-p065-go-exact-api.md) · [294-p066-c-compatible-process-protocol.md](../../docs/implementation/294-p066-c-compatible-process-protocol.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md).

**REQ-73316AD317505DACC76E-R193-01.** A client MUST NOT coerce exact big integer to IEEE floating value or silently map unresolved operation to success.

**TEST-73316AD317505DACC76E-R193-01 (NotRun; verifies REQ-73316AD317505DACC76E-R193-01).** Integer 9007199254740993 travels through each qualified Rust/Python/JS/Java/Go adapter preserving exact digits. Interrupted response must preserve original operation scope. C route only separately qualified process protocol; no Rust C ABI target. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P061–P066 exact SDK/transport profile, language host qualifications and retirement rule..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

### RSDK-LOCAL1-VERIFY exact local compatibility target
Run separately under rsdk-local1 and sdk-local-verify. This test source constructs two independent actual admitted G1-V private memory instances via approved transaction-owned adapter; native public Core route A and SDK wrapper route B, no test-only mutation/fabricated responses. Create KV service_sdk (nonnullable Integer key/value) separately in each, genuine Write commit frontier1, Put exact 9007199254740993 at key7 commit frontier2. Get exact key7 in fresh owner snapshot for both and assert actual complete Model Found integer matches independent canonical typed value, not float/display. Get absent8 yields actual NotFound, not null/denied. Keep owner grant error identity and result custody; compare observed native and SDK CommittedVolatile, frontier and scope separately (different store identities expected). End each read, dispose result, close owner through corresponding route; assert cleanup/close state successful and no held child grant. Keep first SDK writer active while attempting another; expect Busy; abort first and verify no staged effects, do not attempt unsupported concurrent write mode. Negative controls pass stale or wrong-scope owner handle where checked public API permits; otherwise compile-negative lifetime case (documented separately, no bypass); denied output not NotFound. Close during live read fences new admission, exact End followed by cleanup-only Close where allowed; no synthetic commit/abort. No remote or other language SDK comparison, no P062–066 or wire compatibility credit. This is actual library SDK wrapper parity through existing public APIs and test owns independent expected values only. Check static normal/verification role closure separately.
Separate explicit sdk_compatibility integration target declared once in sdks/rust/Cargo.toml: ../../tests/integration/sdk_compatibility.rs, required rsdk-local1 and distinct sdk-local-verify selection; normal SDK graph unchanged, exact dev-only host owner edges registry, resource, transaction, storage-memory, types, numeric, model, schema, security all g1-v defaults off (Core/Error already normal). Do not put provider/testkit normal SDK edge; no Testkit dependency needed; dev host reaches same complete 135 G1-V normal companion roles, plus SDK lib, test source =137 selected role paths. No external/build/proc macro or extra test target; no all-features. x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [289-p061-rust-sdk-lifecycle.md](../../docs/implementation/289-p061-rust-sdk-lifecycle.md) · [lib.contract.md](../../sdks/rust/src/lib.contract.md) · [Cargo.toml.contract.md](../../sdks/rust/Cargo.toml.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../crates/samueldb-model/src/model.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-73316AD317505DACC76E-R197-01.** SDK compatibility test MUST compare real native and SDK owner routes with independently expected exact typed outcomes and lifecycle evidence, not certify wire/cross-language compatibility.

**TEST-73316AD317505DACC76E-R197-01 (NotRun; verifies REQ-73316AD317505DACC76E-R197-01).** SK-01 exact wide Integer, SK-02 NotFound vs denial, SK-03 two owner commits, SK-04 stale scope/lifetime and second Busy, SK-05 End/close cleanup, SK-06 exact graph; all runtime NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of exact native local Rust SDK public wrapper and separately selected same-owner compatibility verification target; no remote/W1/durable/cross-language SDK claim..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion tests/integration/sdk_compatibility.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): RSDK-LOCAL1-VERIFY. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-73316AD317505DACC76E-R198-01.** Preserve exact approved role tests/integration/sdk_compatibility.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-73316AD317505DACC76E-R198-01 (NotRun; verifies REQ-73316AD317505DACC76E-R198-01).** RV198-APPROVAL: compare exact tests/integration/sdk_compatibility.contract.md membership and scope RSDK-LOCAL1-VERIFY with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Approved minimal local fixture host graph and selected implementation

Registered native SDK verification through actual two distinct owner stores, exact integer 9007199254740993 and key7, two true commits per owner F1/F2, authorized absence, second writer Busy with private staged key9 then Abort leaves key9 absent, foreign-grant refusal; Close while reader held fences new reads, then explicit End and final owner retirement both sides. No wire, remote, cross-language or durability claim.

**REQ-73316AD317505DACC76E-R237-01.** Preserve exact owner-approved local fixture scope, first-party host-only dependency correction, and fail-closed runtime boundary.

**TEST-73316AD317505DACC76E-R237-01 (NotRun contract register; verifies REQ-73316AD317505DACC76E-R237-01).** Independently reproduce the exact native selected fixture and graph checks; local evidence is recorded separately. No production or hosted activation follows.
