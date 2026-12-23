---
document_id: "SDB-DOC-843D2A9C5E45664DECF3"
title: "Contract: tests/integration/composition_profiles.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 220
status: "draft"
implementation_status: "not-started"
component: "tests/integration/composition_profiles.rs"
contract_level: 5
design_path: "tests/integration/composition_profiles.contract.md"
implementation_path: "tests/integration/composition_profiles.rs"
parent_contract: "docs/implementation/crates/composition.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-843D2A9C5E45664DECF3-R154-01","REQ-843D2A9C5E45664DECF3-R154-02","REQ-843D2A9C5E45664DECF3-R187-01","REQ-843D2A9C5E45664DECF3-R191-01","REQ-843D2A9C5E45664DECF3-R193-01","REQ-843D2A9C5E45664DECF3-R195-01","REQ-843D2A9C5E45664DECF3-R196-01","REQ-843D2A9C5E45664DECF3-R220-ORDER-01"]
test_ids: ["TEST-843D2A9C5E45664DECF3-0130EFD6BF","TEST-843D2A9C5E45664DECF3-12F1A6D3B7","TEST-843D2A9C5E45664DECF3-R154-01","TEST-843D2A9C5E45664DECF3-R154-02","TEST-843D2A9C5E45664DECF3-R187-01","TEST-843D2A9C5E45664DECF3-R191-01","TEST-843D2A9C5E45664DECF3-R193-01","TEST-843D2A9C5E45664DECF3-R195-01","TEST-843D2A9C5E45664DECF3-R196-01","TEST-843D2A9C5E45664DECF3-R220-ORDER-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "dd0ecbef890bdafee4843359fd2e514012a8b665fe3f181403aeb04d3d0dbefc"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "522e3f645f61a10fa424435642253dda9b7ecc40aa93b5cd3d4e0024bb847439"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-843D2A9C5E45664DECF3-12F1A6D3B7"],"verification":["TEST-843D2A9C5E45664DECF3-12F1A6D3B7"]}}
paired_requirement_tests: [{"requirement":"REQ-843D2A9C5E45664DECF3-R154-01","test":"TEST-843D2A9C5E45664DECF3-R154-01","status":"NotRun"},{"requirement":"REQ-843D2A9C5E45664DECF3-R154-02","test":"TEST-843D2A9C5E45664DECF3-R154-02","status":"NotRun"},{"requirement":"REQ-843D2A9C5E45664DECF3-R187-01","test":"TEST-843D2A9C5E45664DECF3-R187-01","status":"NotRun"},{"requirement":"REQ-843D2A9C5E45664DECF3-R191-01","test":"TEST-843D2A9C5E45664DECF3-R191-01","status":"NotRun"},{"requirement":"REQ-843D2A9C5E45664DECF3-R193-01","test":"TEST-843D2A9C5E45664DECF3-R193-01","status":"NotRun"},{"requirement":"REQ-843D2A9C5E45664DECF3-R195-01","test":"TEST-843D2A9C5E45664DECF3-R195-01","status":"NotRun"},{"requirement":"REQ-843D2A9C5E45664DECF3-R196-01","test":"TEST-843D2A9C5E45664DECF3-R196-01","status":"NotRun"},{"requirement":"REQ-843D2A9C5E45664DECF3-R220-ORDER-01","test":"TEST-843D2A9C5E45664DECF3-R220-ORDER-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Exact target selection and provider qualification; no runtime graphs currently observed."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"Server/durable composition and generic multi-profile graph"}
approved_design_scopes: ["VERIFY-EMBEDDED-q0-order1: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/composition_profiles.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: testkit. [Crate design](../../docs/implementation/crates/composition.md) and [Safe Rust policy](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
profile boundary schedules.

## Behavior and failure contract
Drive synthetic embedded and server-like wiring through existing ports with qualified and unqualified evidence. Assert scoped resource release across cancellation and wrong epochs.

## Required verification
Unqualified provider refuses before ordinary readiness; no time-based acceptance. Do not return success on an unsupported mode or when evidence is missing.

## Independent boundary fixtures (R080)

Use apparently healthy provider missing verified mandatory profile evidence: liveness remains distinct and admission closed. A delayed readiness response from an earlier generation cannot reopen. Cancellation refunds owned reservations exactly once without closing borrowed resources.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M50-002](../../docs/implementation/414-r083-master-clause-contract-audit.md#m50-002).

Reference readiness artifact keys evidence by build digest, platform, deployment/runtime profile and provider dependency closure. Supply valid volatile fixture results while targeting durable profile; readiness stays disabled even if startup health passes. Qualify the positive control with the same exact tuple and independently admitted required evidence rather than substituting a broader product claim.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M36-002](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m36-002), [M34-001](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m34-001), [M34-005](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m34-005), [M34-006](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m34-006), [M34-010](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m34-010), [M37-003](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m37-003), [M37-004](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m37-004), [M39-010](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-010).

Check proposed Rust workspace evidence by explicit member and target matrix. Actual verified compiler identity and reported effective edition must match approved target inputs; proposed 1.97-or-newer and edition 2021 are not availability claims. Separate format, check, lint and test verdicts by member/target; skipped or unsupported target cannot be advertised as workspace-wide pass. Check every exercised crate against both the positive owner and prohibited owner columns of the responsibility matrix; a permitted public dependency does not transfer authority. Use normalized resolved dependency edges for one exact build target, feature set and profile, not manifest label similarity. Under approved graph verify permitted owner direction; add a synthetic graph back-edge from pure value semantics to storage/query and require a cycle or ownership refusal. Runtime feature-disabled labels alone cannot clear forbidden build/dependency ownership.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Offer one valid volatile tuple and a proposed protected tuple with storage provider but missing pinned mutation authority. Protected readiness refuses while explicit volatile request can still be admitted independently. Match grants and status against exact build/target/profile; emit all attempted and blocked capabilities so absence cannot be interpreted as passed.

## Paired interface R090 · E05

[Integration rule E05](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e05) · [Counterpart](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md).

E05 admission half paired with safe_rust_gate: independently feed both synthetic matched or mismatched build/provider verdicts for explicit G1-V assembly. Qualified bundle may instantiate only the volatile engine; unverified dependency vetoes activation even if reported ready by configuration. A dormant optional network provider must stay untouched in all branches. Compare evidence tuple, granted capability set and call counts.

## Paired interface R093 · V06

[Integration rule V06](../../docs/implementation/424-r093-complete-cross-module-handoff.md#v06) · [Counterpart](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md).

V06 activation half: admitted minimal G1-V control may instantiate local volatile engine after matched release evidence; an otherwise identical request pointing at unverified optional profile closure refuses before provider construction. Verify no startup of network/storage on either fixture unless explicitly qualified and separately requested. Emit capability, closure, config-generation and construction counters independently; model reports cannot mint authority.

## Implementation acceptance R095-TESTS-14

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B14 setup: requested G1-V assembly has valid minimal closure, dormant optional service declaration and no network license/admission. Interrupt after capability report but before generation-specific activation, then advance config only. Old engine must not activate; dispose draft owned stages and require new proof from active generation. Positive acts in volatile mode with zero optional provider calls. Evidence includes report/authority generation and effective capability set.

## End-to-end schedule R099-V08-2

[Implementation schedule V08](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v08) · [Step 1](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#end-to-end-schedule-r099-v08-1) · [Step 3](../../tests/security/defensive_assurance.contract.md#end-to-end-schedule-r099-v08-3). Documentary acceptance only; not executed.

V08 fault hook: after positive minimal report, request assembly of optional profile with matching display label but missing reviewed target+dependency record, at activation boundary. Refuse construction; close owned draft resources without opening provider or network. Matching minimal control instantiates only qualified G1-V, no implicit service enablement.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R099-V08-2 sign-off includes actual target/dependency closure and independently observed activation attempt from positive minimal assembly and similar-labelled optional assembly. The optional request must not construct a provider or start a listener without target-specific approval. If G1-V sentinel or optional activation observer is absent, record Incomplete; report success only for exact admitted local tuple.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

After samueldb-core/src/database_builder.rs can create inert request and samueldb-composition/src/ports/provider_set.rs can bind exact synthetic port evidence, select holder/config profile before activation and test current generation at publication boundary. First-build readiness consumes only qualified minimal G1-V result or a named separate profile verdict. Missing profile/port verification or listener/provider sentinel blocks composite evidence without introducing startup fallback.

## Failure decisions R114

[Effect, cleanup and retry rules](../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R099-V08-2: same label with omitted optional closure must refuse construction and open nothing; reached provider/listener startup from this report is Fail. Missing construction or no-start sentinel is Incomplete, not covered by known positive G1-V assembly. Preserve exact selected profile/target and configuration digest; drain owned draft, then rerun matched independent tuple with approved evidence or explicit Unsupported.

## Master clause reconciliation R120 M50-017

[Pinned master clause M50-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2997-L2997) · [Reconciliation register](../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m50-017). Reviewed-partial; design only, runtime NotRun.

Deployment requirement preflight binds exact target/toolchain, provider capabilities, configuration authority and admitted security/durability semantics. A named memory-only provider cannot satisfy a deployment spec requiring crash-safe storage even if health reports Ready; qualified volatile control remains expressly local. Record documented requirement versus actual verified provider independently, with no hidden default network or downgrade on refusal.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

G1-V needs only its admitted minimal injected ports, not universal composition of D1C/W1 or optional providers. Assembly owner must confirm actual qualified dependency/profile tuple, config current generation and observed activation controls. Missing provider proof refuses that requested bundle with no starts; independently qualified minimal remains local/volatile. Requalify replacement wiring under updated config/closure before any newly claimed capability.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Assemble requested synthetic owner roles only via samueldb-core/src/database_builder.rs and admitted handoff by samueldb-composition/src/ports/provider_set.rs. Test result may inspect effective capabilities but cannot manually construct privileged port handles or mark provider reviewed through mock readiness. Missing exact profile/config generation/target evidence refuses construction and keeps unrelated named control only independently qualified.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP17 capability worksheet: minimal G1-V synthetic assembly can reach only allowed volatile profile; alternative matching label requires WAL or network provider not qualified. Expected Unsupported before any provider starts/grants, not fallback success. Freeze approved dependency/port tuple, expected activation generation and actual constructor counters separately from readily readable report metadata. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L52: literal candidate | Review context |
| Dependencies | L66: Build prerequisites and handoff R110 | Review section |
| Data model | L28: literal candidate | Review context |
| Interfaces | L5: Interface and authority | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L1: Contract: tests/integration/composition_profiles.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L56: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L72: Failure decisions R114 | Review section |
| Serialization | L28: literal candidate | Review context |
| Compatibility | L84: Release qualification relevance R124 | Review section |
| Observability | L60: Implementation sign-off evidence R105 | Review section |
| Testing | L1: Contract: tests/integration/composition_profiles.rs | Review section |
| Acceptance criteria | L48: Implementation acceptance R095-TESTS-14 | Review section |
| Traceability | L18: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-843D2A9C5E45664DECF3-0130EFD6BF | 60 | evidence_group |
| TEST-843D2A9C5E45664DECF3-12F1A6D3B7 | 96 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/composition.md](../../docs/implementation/crates/composition.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L31–36, Implementation handoff R085; L35: Offer one valid volatile tuple and a proposed protected tuple with storage provider but missing pinned mutation authority. Protected readiness refuses while explicit volatile request can still be admitted independently. Match grants and status against exact build/target/profile; emit all attempted and blocked capabilities so absence cannot be interpreted as passed. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L91–96, Dependency and authority boundary R128; L95: Assemble requested synthetic owner roles only via samueldb-core/src/database_builder.rs and admitted handoff by samueldb-composition/src/ports/provider_set.rs. Test result may inspect effective capabilities but cannot manually construct privileged port handles or mark provider reviewed through mock readiness. Missing exact profile/config generation/target evidence refuses construction and keeps unrelated named control only independently qualified.; existing IDs TEST-843D2A9C5E45664DECF3-12F1A6D3B7 | Review applicability and completeness |
| Failure/recovery | L73–78, Failure decisions R114; L77: R099-V08-2: same label with omitted optional closure must refuse construction and open nothing; reached provider/listener startup from this report is Fail. Missing construction or no-start sentinel is Incomplete, not covered by known positive G1-V assembly. Preserve exact selected profile/target and configuration digest; drain owned draft, then rerun matched independent tuple with approved evidence or explicit Unsupported. | Review applicability and completeness |
| Acceptance evidence | L97–103, Implementation evidence packet R133; L101: VP17 capability worksheet: minimal G1-V synthetic assembly can reach only allowed volatile profile; alternative matching label requires WAL or network provider not qualified. Expected Unsupported before any provider starts/grants, not fallback success. Freeze approved dependency/port tuple, expected activation generation and actual constructor counters separately from readily readable report metadata. NotRun.; existing IDs TEST-843D2A9C5E45664DECF3-12F1A6D3B7 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Composition profile harness invokes synthetic embedded/server wiring via qualified owner ports; measures readiness, generations, resource reservations.

Controlling and related design paths: [composition.md](../../docs/implementation/crates/composition.md).

### Normative behaviour and paired acceptance

**REQ-843D2A9C5E45664DECF3-R154-01.** Provider liveness MUST NOT imply readiness absent mandatory qualification evidence.

**TEST-843D2A9C5E45664DECF3-R154-01 (NotRun; verifies REQ-843D2A9C5E45664DECF3-R154-01).** NotRun: Set synthetic provider healthy with required evidence missing; assert readiness false and zero admitted work.

**REQ-843D2A9C5E45664DECF3-R154-02.** Delayed readiness from a stale generation MUST NOT reopen admission or close borrowed resource on cancellation.

**TEST-843D2A9C5E45664DECF3-R154-02 (NotRun; verifies REQ-843D2A9C5E45664DECF3-R154-02).** NotRun: Start generation A readiness check, advance to B and cancel A; deliver A response. Assert B unchanged, owned reservation refunded once, borrowed port remains open.

### Applicability and remaining decisions

Composition tests distinguish readiness evidence from real deployment activation.

**Open before D4:** Actual selected provider profile and resource isolation remain unverified.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 187 — Proposed Q0-ORDER1 owner handoff and resource isolation

The future ordered-cell test matrix keeps profile admission and observable reference execution separate. Baseline Q0, SQL0-Q0, SDL-Q0, GROUP0 and SQL-J1 fixtures retain their established outcomes. A successful typed ordered synthetic run qualifies no other profile or host. Record selected capability, original cut, exact ordered oracle, work/custody trace, terminal and cleanup separately. Ordinary profile refusals must occur without a scan or source-side effects.

Controlling design references: [07-query-runtime-and-indexes.md](../../docs/implementation/07-query-runtime-and-indexes.md) · [profile.contract.md](../../crates/samueldb-query/src/profile.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [resource_isolation.contract.md](resource_isolation.contract.md).

**REQ-843D2A9C5E45664DECF3-R187-01.** The composition acceptance matrix MUST preserve disabled and independent profile negative controls.

**TEST-843D2A9C5E45664DECF3-R187-01 (NotRun; verifies REQ-843D2A9C5E45664DECF3-R187-01).** O-19: enable only typed ordered candidate in the isolated fixture, submit supported typed request and separately SQL ORDER BY text; ordered control returns expected projection while existing SQL0-Q0 remains unsupported, without fallback.


## Revision 191 — Q0-ORDER1 consolidated design review and evidence crosswalk

For future O-series acceptance use independent original immutable fixtures and selected typed host scope. Capture separately eligibility, work and buffer adoption, source Exhausted and Drained, exact ordered projection with multiplicity, terminal custody and receiver delivery. A test may assert multiple owner-local requirements only with observed facts specific to each. An expected refusal can pass its own test, but cannot establish positive ordering or runtime readiness. No effect observation may be inferred from omitted logs.

Controlling design references: [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [07-query-runtime-and-indexes.md](../../docs/implementation/07-query-runtime-and-indexes.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md).

**REQ-843D2A9C5E45664DECF3-R191-01.** The future fixture harness MUST distinguish complete independent case evidence from prior or predicted outputs, preserving exact profile and granted scope.

**TEST-843D2A9C5E45664DECF3-R191-01 (NotRun; verifies REQ-843D2A9C5E45664DECF3-R191-01).** O-50: supply correct sorted labels but omit source drain or resource release evidence; value assertion may be observed but qualification held.


## Revision 193 — Remaining source-companion contract reconciliation

Record selected target graph, effective profile, and session identity before any interface dispatch. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [composition.md](../../docs/implementation/crates/composition.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md).

**REQ-843D2A9C5E45664DECF3-R193-01.** Unavailable durable capability MUST NOT silently substitute volatile composition or enable writer access.

**TEST-843D2A9C5E45664DECF3-R193-01 (NotRun; verifies REQ-843D2A9C5E45664DECF3-R193-01).** Request durable embedded profile with only volatile ports present and compare explicit refusal and zero writes; request separately qualified volatile read and require no server/network provider initialization. Cancel one admitted read and account for all grants. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Exact target selection and provider qualification; no runtime graphs currently observed..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Only previously approved Q0-ORDER1 host cell with sole original volatile Read, existing exact selector and owner graph. Positive ordered result and denied mixed profile request; do not infer independent Composition crate selection merely from filename. Compare accepted rank/permutation using manual stable sorting fixture; current scope and custody independent. New explicit verification target proposal in existing samueldb-example-embedded manifest: target composition_profiles, exact relative path ../../tests/integration/composition_profiles.rs, existing selector q0-order1 defaults off; use only exact corresponding host normal and test graph from current root/host records (dev testkit and encoding, zero build, no extra owner edges), explicit selected test name; unrelated automatic discovery and mixed profiles excluded. Test invokes public owner and separately frozen oracle; no private-state access. Root/host manifest amendment for this exact target must be explicitly approved.

Controlling design references: [composition.md](../../docs/implementation/crates/composition.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [sort.contract.md](../../crates/samueldb-query/src/execution/sort.contract.md) · [main.contract.md](../../examples/embedded/src/main.contract.md).

**REQ-843D2A9C5E45664DECF3-R195-01.** Ordered host composition MUST preserve one original source/read, never silently downgrade or select another feature/provider, and release result only after complete ordered stage and current gate.

**TEST-843D2A9C5E45664DECF3-R195-01 (NotRun; verifies REQ-843D2A9C5E45664DECF3-R195-01).** NotRun: original PK rows rank/value (9007199254740993,A),(Null,B),(9007199254740992,C),(-1,D),(Null,E),(9007199254740992,F),(0,G), expected D,G,C,F,A,B,E. Same fixed measured grant/scope with denied sorting or cancellation-before-gate => no result. Request durable or grouped selector alongside ordered cell => refusal before provider. Independently observe actual selected graph, original read and measured permutation/order, full EOF/drain and custody transfer.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** Server/durable composition and generic multi-profile graph.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion tests/integration/composition_profiles.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): VERIFY-EMBEDDED-q0-order1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [composition.md](../../docs/implementation/crates/composition.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-843D2A9C5E45664DECF3-R196-01.** Preserve exact approved role tests/integration/composition_profiles.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-843D2A9C5E45664DECF3-R196-01 (NotRun; verifies REQ-843D2A9C5E45664DECF3-R196-01).** RV196-APPROVAL: compare exact tests/integration/composition_profiles.contract.md membership and scope VERIFY-EMBEDDED-q0-order1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 220 — Separate native ORDER candidate

**REQ-843D2A9C5E45664DECF3-R220-ORDER-01.** Dedicated actual Q0-ORDER1 fixture uses real registered source and sole Core transfer gate. Exact 7-key null-last stable order over >2^53 values, false/selected predicate capacity, separate ranking and order permissions, matched hidden/absent refusal, mid-source/pre-transfer cancellation and transfer-won custody, later writer root before original transfer with no retarget.

**TEST-843D2A9C5E45664DECF3-R220-ORDER-01 (scoped executed evidence; full inherited acceptance remains NotRun; verifies REQ-843D2A9C5E45664DECF3-R220-ORDER-01).** Five actual named integration tests passed; 351 hidden/absent work/error/refund pairs. No claim wider query composition, timing, storage, hosted runtime or production.

Prior design and broad maturity remain unchanged.
