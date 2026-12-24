---
document_id: "SDB-DOC-CB0189D547719E11BA3F"
title: "Rust contract: crates/samueldb-core/src/capability.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 10
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-core/src/capability.rs"
contract_level: 4
design_path: "crates/samueldb-core/src/capability.contract.md"
implementation_path: "crates/samueldb-core/src/capability.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CB0189D547719E11BA3F-813FFB0E44","REQ-CB0189D547719E11BA3F-6D2BA34116","REQ-CB0189D547719E11BA3F-R149-01","REQ-CB0189D547719E11BA3F-R149-02","REQ-CB0189D547719E11BA3F-R161-01","REQ-CB0189D547719E11BA3F-R164-01","REQ-CB0189D547719E11BA3F-R189-01","REQ-CB0189D547719E11BA3F-R216-01","REQ-CB0189D547719E11BA3F-R219-01","REQ-CB0189D547719E11BA3F-R220-GROUP-01","REQ-CB0189D547719E11BA3F-R220-ORDER-01","REQ-CB0189D547719E11BA3F-R221-JOIN-01","REQ-CB0189D547719E11BA3F-R221-K1-01","REQ-CB0189D547719E11BA3F-R223-01"]
test_ids: ["TEST-CB0189D547719E11BA3F-A2E94225D0","TEST-CB0189D547719E11BA3F-9FC8F8A341","TEST-CB0189D547719E11BA3F-FCECD3959D","TEST-CB0189D547719E11BA3F-R149-01","TEST-CB0189D547719E11BA3F-R149-02","TEST-CB0189D547719E11BA3F-R161-01","TEST-CB0189D547719E11BA3F-R164-01","TEST-CB0189D547719E11BA3F-R189-01","TEST-CB0189D547719E11BA3F-R216-01","TEST-CB0189D547719E11BA3F-R219-01","TEST-CB0189D547719E11BA3F-R220-GROUP-01","TEST-CB0189D547719E11BA3F-R220-ORDER-01","TEST-CB0189D547719E11BA3F-R221-JOIN-01","TEST-CB0189D547719E11BA3F-R221-K1-01","TEST-CB0189D547719E11BA3F-R223-01"]
referenced_requirement_ids: ["F01","F04","F20","P099"]
prior_document_sha256: "25067cb7af32e5500fae676b7d4d9827668b1e937f9c1c3e229f23bab54b5260"
source_revision: "Rev145"
coverage_status: "R216 owner-approved Q0 static qualification; selected owner tests Pass; whole-runtime/host qualification separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "22a0b7fb22b05ae4de0f64f27ff1a2353778b5f6d2b174f809f1fe0831325938"
paired_requirement_tests: [{"requirement":"REQ-CB0189D547719E11BA3F-R149-01","test":"TEST-CB0189D547719E11BA3F-R149-01","status":"NotRun"},{"requirement":"REQ-CB0189D547719E11BA3F-R149-02","test":"TEST-CB0189D547719E11BA3F-R149-02","status":"NotRun"},{"requirement":"REQ-CB0189D547719E11BA3F-R161-01","test":"TEST-CB0189D547719E11BA3F-R161-01","status":"NotRun"},{"requirement":"REQ-CB0189D547719E11BA3F-R164-01","test":"TEST-CB0189D547719E11BA3F-R164-01","status":"NotRun"},{"requirement":"REQ-CB0189D547719E11BA3F-R189-01","test":"TEST-CB0189D547719E11BA3F-R189-01","status":"NotRun"},{"requirement":"REQ-CB0189D547719E11BA3F-R216-01","test":"TEST-CB0189D547719E11BA3F-R216-01","status":"Pass"},{"requirement":"REQ-CB0189D547719E11BA3F-R219-01","test":"TEST-CB0189D547719E11BA3F-R219-01","status":"Pass"},{"requirement":"REQ-CB0189D547719E11BA3F-R220-GROUP-01","test":"TEST-CB0189D547719E11BA3F-R220-GROUP-01","status":"Pass"},{"requirement":"REQ-CB0189D547719E11BA3F-R220-ORDER-01","test":"TEST-CB0189D547719E11BA3F-R220-ORDER-01","status":"Pass"},{"requirement":"REQ-CB0189D547719E11BA3F-R221-JOIN-01","test":"TEST-CB0189D547719E11BA3F-R221-JOIN-01","status":"Pass"},{"requirement":"REQ-CB0189D547719E11BA3F-R221-K1-01","test":"TEST-CB0189D547719E11BA3F-R221-K1-01","status":"Pass"},{"requirement":"REQ-CB0189D547719E11BA3F-R223-01","test":"TEST-CB0189D547719E11BA3F-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-core/src/capability.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-core/src/capability.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F04](../../../docs/implementation/features/F04.md), [F20](../../../docs/implementation/features/F20.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Required/optional feature requests, admitted host and provider evidence yield effective capability versions and explicit optional absences.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Intersect requested versions and actual qualified behavior, and expose weaker operation semantics only after an explicit eligible request.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Missing mandatory feature refuses negotiation; absent optional feature cannot appear as supported or silently downgrade a required mode.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Request durable support and optional compression from memory-only storage; durability is refused and compression never inferred.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped database handles and truthful public outcomes (R080)

Resolve an entire requested guarantee bundle against one qualification snapshot before exposing the effective set. An unavailable optional capability yields an explicit absence without substituting a weaker value, while a missing required dependency invalidates the enclosing request. Verify optional networking absent on successful G1-V admission and durable-required failure even if the host has a writable file provider.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M04-011](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m04-011), [M05-020](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-020), [M05-023](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-023), [M05-040](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-040), [M05-041](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-041), [M56-022](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-022), [M57-031](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-031).

Resolve required role and edition against qualified registered capability witnesses; a new provider may bring a supported model meaning without a core rewrite only through registered extension seams and explicit qualification. Missing dispatch or comparer remains Unsupported, even if an old core can carry the value opaquely; a matching name is not semantic support.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: exact required guarantees, explicit optional requests and qualification snapshot. Output: accepted frozen bundle or typed refusal, including optional absence where authorized. Compute required dependency closure within the same bundle before constructing handles. If probing one capability would require a filesystem or network side effect absent from the injected profile, do not probe; return unsupported for a required capability. Verify G1-V plus optional SQL reports SQL absent while required SQL refuses the G1-V request before opening.

## Paired interface R091 · M01

[Integration rule M01](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m01) · [Counterpart](../../../crates/samueldb-core/src/version.contract.md).

M01 consumer of core/src/version: intersect version-specific evidence with the required logical guarantee, exact provider qualification and current policy as one coherent bundle. An inspection-only proof cannot satisfy mutable or durable mode; known version plus missing feature is explicit refusal, with no partial initialization. Fixture read-only compatible bundle succeeds independently while required writer admission refuses pre-effect.

## Implementation acceptance R095-ROOT-01

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-01. Inject one exact local volatile bundle offering typed scans but no SQL; an optional SDL request appears as absent, while requiring it refuses before activation. Candidate ledger must record matched bundle ID and zero operational provider calls on refusal. A second bundle that can parse SDL but has no same-scope storage/bind qualification must not be combined with first to claim support.

## End-to-end schedule R102-T01-1

[Implementation schedule T01](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t01) · [Step 2](../../../crates/samueldb-core/src/prelude.contract.md#end-to-end-schedule-r102-t01-2) · [Step 3](../../../crates/samueldb-composition/src/lib.contract.md#end-to-end-schedule-r102-t01-3). Documentary acceptance only; not executed.

T01 · Step 1 of 3. Give G1-V an exact CPU-only fixture with volatile embedded eligibility and no durability, network, or wire capability. Demand an unsupported required capability in the negative case; no admissible tuple or fallback results. The request names its exact profile, and the record classifies optional misses without granting any.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Compare T01 with an independently declared CPU-only capability matrix permitting exact volatile G1-V embedded operation and excluding durability, networking and wire service. The capability owner must show the admitted tuple, classified optional misses and refusal when the same unsupported feature becomes required. An admissible replacement tuple, synthesized capability or silent fallback blocks sign-off.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Use the host's exact requested profile and provider qualification owner's feature evidence to resolve required versus optional support before passing a qualified CPU-only G1-V tuple to composition. The tuple identifies volatile embedded support only. Unsatisfied durability, network or wire requirements stop response construction; unsupported optional discovery never adds a grant or implies fallback.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

An exact CPU-only volatile G1-V request with matching provider proofs can resolve to its admitted tuple and explicit optional misses. Newly required durability, wire or network without independent evidence refuses instead of returning G1-V as a substitute. Release private negotiation state without provider dispatch and retry only on an explicit qualified profile selection, not by dropping the requested requirement.

## Master clause reconciliation R120 M57-008

[Pinned master clause M57-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3141-L3141) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m57-008). Reviewed-partial; design only, runtime NotRun.

Advertised device facts are not compile-time assumptions or privileges. Carry mandatory exact owner/profile qualification separately from optional capabilities and reject missing required evidence before starting an engine or exposing a handle. Hardware substitutions cannot downgrade durability or precision, and spare capability must not turn into enabled networking or services.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

G1-V's first local admission requires exact match of its typed volatile capabilities, not an inferred durability service. Inject a mandatory unsupported capability and independently observe no engine or provider opening. Without that pre-effect refusal evidence, do not qualify the named target; leave optional host/network/storage claims unavailable pending their own profile gates.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Core can carry scoped capability evidence through the permitted registry, resource and error interfaces. Actual processor, memory and storage approval must be injected by the host/port owners; no direct dependency on platform or a provider implementation is introduced to infer support. Reject missing required qualification before any writer or backend opens.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-CAP-HANDOVER: On the same volatile handle test the applicable memory data path and deliberately request durability, streaming and SQL one at a time. Save a requested-versus-effective table including each typed refusal; instrument the relevant service factories and require no calls for unsupported requirements. Compile or export reachability needs separate build evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L59: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-CB0189D547719E11BA3F-813FFB0E44 | 12 | requirement_group |
| REQ-CB0189D547719E11BA3F-6D2BA34116 | 17 | requirement_group |
| TEST-CB0189D547719E11BA3F-A2E94225D0 | 22 | evidence_group |
| TEST-CB0189D547719E11BA3F-9FC8F8A341 | 61 | evidence_group |
| TEST-CB0189D547719E11BA3F-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consumes required guarantee bundle and explicitly optional requests, admitted scope/profile identity and one qualified registry/host/port evidence snapshot. Outputs exact effective supported feature versions plus explicit absences or typed whole-request refusal. Owns negotiation semantics, not registry approval, runtime readiness, provider construction, codec implementation or durability proof.

Controlling and related design paths: [core.md](../../../docs/implementation/crates/core.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [349-r051-first-implementation-handoff.md](../../../docs/implementation/349-r051-first-implementation-handoff.md) · [version.contract.md](version.contract.md) · [database.contract.md](database.contract.md) · [provider.contract.md](../../samueldb-registry/src/provider.contract.md) · [registry.contract.md](../../samueldb-registry/src/registry.contract.md).

### Normative behaviour and paired verification

**REQ-CB0189D547719E11BA3F-R149-01.** MUST resolve the transitive required-role closure of the entire bundle against a single current qualification snapshot before opening any service or exposing a handle. G1-V admits only explicitly selected in-process volatile reference behavior; unsupported required durability, network, SQL/SDL, exported retry identity or arbitrary composite support refuses, even if a provider claims those capabilities by label.

**TEST-CB0189D547719E11BA3F-R149-01 (NotRun; verifies REQ-CB0189D547719E11BA3F-R149-01).** Build synthetic registry snapshot R with the qualified volatile provider and unqualified file/network adapters. Request G1-V with mandatory durability or SQL separately; both refuse before any provider-open/root-allocation calls; then request explicitly volatile G1-V with optional SQL and optional network, observe admitted effective volatile set and explicit absence of both. Record requested/effective table and instrumented calls.

**REQ-CB0189D547719E11BA3F-R149-02.** MUST keep optional absence distinct from a weaker replacement and from a missing required dependency; only explicit eligible weaker request may narrow guarantees. If the provider qualification or capability snapshot generation changes before publication, do not splice old and new evidence; refuse/re-negotiate the complete request.

**TEST-CB0189D547719E11BA3F-R149-02 (NotRun; verifies REQ-CB0189D547719E11BA3F-R149-02).** Construct eligible snapshot R1, replace provider under the same display name in R2 without qualifying R2, then attempt R1 admission under R2. The old negotiation basis fails current-check and neither provider opens. Submit explicit eligible new volatile request only after qualification; prove no invented Ready or reused durability evidence.

### Applicability and open decisions

Registry owns provider qualification and resolution; the core only consumes approved evidence. No host, durable, transport or query implementation imports; no semantic cap on feature count, subject to explicit resource budget and checked closure.

**Open before D4:** Actual registry evidence representation, version negotiation schema, compile graph and runtime readiness proof remain subject to qualified implementation and review. Optional capabilities not promoted.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

In D1C-ID1, represent the explicit mode3 request, capability mask 7 declaration, required reservation feature and admitted owner evidence as separate facts. Core reports effective capability only for the exact selected cell, provider tuple and current instance scope; compile presence, structural format match, and physical provider readiness are distinct. A missing mandatory proof blocks the corresponding effective operation, never produces a weaker profile. Core has no direct physical/crypto owner imports.

Controlling design references: [database.contract.md](database.contract.md) · [negotiation.contract.md](../../samueldb-composition/src/profile/negotiation.contract.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-CB0189D547719E11BA3F-R161-01.** MUST distinguish declared required bits from effective current qualified mode3 capabilities.

**TEST-CB0189D547719E11BA3F-R161-01 (NotRun; verifies REQ-CB0189D547719E11BA3F-R161-01).** Proposed NotRun: mode3 metadata lists mask 7 and the reservation feature while matching provider qualification is absent; describe requested capability and unavailable effective capability, not Ready.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Separate opt-in G1-V typed reference query only; existing G1-V API and selectors are unchanged. Query admission MUST require explicit opt-in plus the selected existing G1-V local read capability; unsupported optional query cannot change or deny normal G1-V API behavior. No executable code or production activation.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-CB0189D547719E11BA3F-R164-01.** Query admission MUST require explicit opt-in plus the selected existing G1-V local read capability; unsupported optional query cannot change or deny normal G1-V API behavior.

**TEST-CB0189D547719E11BA3F-R164-01 (NotRun; verifies REQ-CB0189D547719E11BA3F-R164-01).** Open normal G1-V without opt-in: ordinary Scan still works; typed query request is Unsupported with no read lease allocation.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 189 — Proposed Q0-ORDER1 typed scope and host handoff

Requested Q0-ORDER1 and effective qualified capability are distinct. Require original admitted G1-V read plus the separately selected compatible local ordering cell and its existing qualified backing. Neither a feature label nor a completed document grants runtime readiness. Do not imply availability from baseline Q0, supported SQL syntax, GROUP0 or observed source availability.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../examples/embedded/Cargo.toml.contract.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-CB0189D547719E11BA3F-R189-01.** Core capability MUST keep requested ordered profile distinct from qualified runtime selection.

**TEST-CB0189D547719E11BA3F-R189-01 (NotRun; verifies REQ-CB0189D547719E11BA3F-R189-01).** O-37: proposed metadata advertises ordering but measured backing eligibility absent; no admitted ordered attempt.

## Revision 216 — TypedQuery selected capability without baseline widening

Samuel approved the Rev215 static Q0 binding direction. This amendment records the selected native owner implementation and narrow evidence; all unqualified broader runtime/hosting/cryptographic claims and older NotRun evidence remain distinct.

**REQ-CB0189D547719E11BA3F-R216-01.** Core MUST project TypedQuery only when q0-read-extension is explicitly compiled, the actual Registry view comes from a separately reviewed Q0-specialized binding, and the exact capability is present in required or optional requested lists. A missing selector or baseline binding MUST refuse required TypedQuery as Unsupported and leave optional absent. A Q0-specialized descriptor claim cannot directly construct EffectiveCapabilities or mint a Registry view. The inert projection MUST not establish live permission: original same-root/current view acquisition, adopted exact lease, child and final Q0 release gate are independent obligations. OrderedQuery, SQL, SDL, durable, network, protected and other unsupported modes do not become available. Ordinary capability support/optional order and checked original list work remain unchanged. No additional Core-to-Registry graph edge or fixed request-count ceiling.

**TEST-CB0189D547719E11BA3F-R216-01.** Actual Core capability tests required_refusal_and_optional_absence_preserve_original_order and q0_requires_specialized_review_and_explicit_selection each passed in isolated composition of the exact restored Rev215 baseline plus six owner changes with g1-v only and with q0-read-extension. Baseline required query refused both; reviewed specialized binding required query passed only with selected extension, optional result respected feature/request, no-query request remains absent, SQL/OrderedQuery absent, stale view cannot acquire after retirement. Default-off selected zero modules/tests and passed; final real query gate/host not inferred from these tests.

Prior document SHA-256 before this amendment: `4ac90f5f5a27951421cb31405f175835e60c25af3cb5fb88623236c165d7eb81`.


## Revision 219 — TypedQuery recognizes exact disjoint reviewed specializations

Owner-approved narrow native AGG0 integration, not hosted or production qualification. Existing design text and historical NotRun scopes retained.

**REQ-CB0189D547719E11BA3F-R219-01.** Core MUST preserve ordinary TypedQuery gating: explicit q0-read-extension, actual Registry view from Q0Reference or Q0AggregateReference separately reviewed binding, and explicit capability request. The inert is_q0_projection_reference and is_q0_aggregate_reference predicates report only disjoint exact descriptor class, never permission or runtime enablement. A class match is independently rechecked on original adapter binding before registering any query. Ordinary G1-V with no extension and any missing required/optional TypedQuery still refuses/omits it respectively. Optional SQL, SDL, OrderedQuery and unrelated capabilities remain unsupported. No new capability or graph edge.

**TEST-CB0189D547719E11BA3F-R219-01 (Pass for the named local controls only; verifies REQ-CB0189D547719E11BA3F-R219-01).** Actual aggregate_reference_is_selected_only_by_exact_review_and_explicit_typed_query passed in both ordinary g1-v and q0-read-extension: genuine registered aggregate descriptor class is distinct, no explicit request omits TypedQuery, required/optional selected only under original extension, other capability classes absent. Existing projection negotiation tests also pass.

Prior document SHA-256 before this amendment: `666e97d73577c4f3810c588df439f7d73671250ad76c5e5663aaf5ce38b09e1c`.


## Revision 220 — Existing TypedQuery selection recognizes separately reviewed GROUP0

Owner-approved narrow native GROUP0 static qualification only. Original contract body and historical readiness/NotRun scopes retained.

**REQ-CB0189D547719E11BA3F-R220-GROUP-01.** Core MUST project TypedQuery only when q0-read-extension is selected, existing actual Registry view comes from separately reviewed binding of the declared class, and exact TypedQuery capability was requested. is_q0_grouped_reference reports solely disjoint inert descriptor class, not permission, adapter availability, or request authorization. No automatic class activation from existing projection or global aggregate review; original adopted lease and concrete binding class match independently before registration. No additional public capability. SQL, SDL, OrderedQuery and other broader capabilities remain unsupported; the grouped/ordered named typed subsets do not widen them.

**TEST-CB0189D547719E11BA3F-R220-GROUP-01 (Pass for named local controls only; verifies REQ-CB0189D547719E11BA3F-R220-GROUP-01).** Actual grouped_reference_is_selected_only_by_exact_review_and_explicit_typed_query passed ordinary and selected feature cells: class flag disjoint, required TypedQuery unsupported and optional absent without compiled extension, both explicitly requested forms selected only under original extension, no-query request, SQL/SDL/OrderedQuery absent.


## Revision 220 — Existing TypedQuery selection recognizes separately reviewed Q0-ORDER1

Owner-approved narrow native Q0-ORDER1 static qualification only. Original contract body and historical readiness/NotRun scopes retained.

**REQ-CB0189D547719E11BA3F-R220-ORDER-01.** Core MUST project TypedQuery only when q0-read-extension is selected, existing actual Registry view comes from separately reviewed binding of the declared class, and exact TypedQuery capability was requested. is_q0_ordered_reference reports solely disjoint inert descriptor class, not permission, adapter availability, or request authorization. No automatic class activation from existing projection or global aggregate review; original adopted lease and concrete binding class match independently before registration. No additional public capability. SQL, SDL, OrderedQuery and other broader capabilities remain unsupported; the grouped/ordered named typed subsets do not widen them.

**TEST-CB0189D547719E11BA3F-R220-ORDER-01 (Pass for named local controls only; verifies REQ-CB0189D547719E11BA3F-R220-ORDER-01).** Actual ordered_reference_is_selected_only_by_exact_review_and_explicit_typed_query passed ordinary and selected feature cells: class flag disjoint, required TypedQuery unsupported and optional absent without compiled extension, both explicitly requested forms selected only under original extension, no-query request, SQL/SDL/OrderedQuery absent.

Prior document SHA-256 before both amendments: `d8e97c16ab1fa2319d32216efcbcc7b46ffe2cac84c6abd0a77a6a37cf8c0306`.


## Revision 221 — Exact existing TypedQuery selection for SQL-J1 only

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-CB0189D547719E11BA3F-R221-JOIN-01.** Core MUST project TypedQuery only from the original live registered specialized view, explicit existing capability request and compiled owning extension (q0-read-extension). is_q0_join_reference reports exact inert descriptor kind, never permission or a successful owner invocation. No new public capability or broader SQL/SDL/OrderedQuery support; ordinary G1-V and prior Q0 class/selection unchanged. Point cannot activate with Q0 extension alone. Exact adopted lease and concrete binding class checks remain mandatory.

**TEST-CB0189D547719E11BA3F-R221-JOIN-01 (Pass for named local owner controls only; verifies REQ-CB0189D547719E11BA3F-R221-JOIN-01).** Actual join_reference_is_selected_only_by_exact_review_and_explicit_typed_query passed ordinary g1-v, q0-read-extension, and k1-read-extension builds; no-query absent, qualified required/optional only under exact owning extension, unrelated capability absence and distinct class metadata.


## Revision 221 — Exact existing TypedQuery selection for SDL-K1 only

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-CB0189D547719E11BA3F-R221-K1-01.** Core MUST project TypedQuery only from the original live registered specialized view, explicit existing capability request and compiled owning extension (k1-read-extension). is_k1_point_reference reports exact inert descriptor kind, never permission or a successful owner invocation. No new public capability or broader SQL/SDL/OrderedQuery support; ordinary G1-V and prior Q0 class/selection unchanged. Point cannot activate with Q0 extension alone. Exact adopted lease and concrete binding class checks remain mandatory.

**TEST-CB0189D547719E11BA3F-R221-K1-01 (Pass for named local owner controls only; verifies REQ-CB0189D547719E11BA3F-R221-K1-01).** Actual point_reference_is_selected_only_by_exact_review_and_explicit_typed_query passed ordinary g1-v, q0-read-extension, and k1-read-extension builds; no-query absent, qualified required/optional only under exact owning extension, unrelated capability absence and distinct class metadata.

Prior document SHA-256 before this amendment: `bf9ce2d0e416660da0bf9372b8834904321772a93d815501bc64ff08d8711b7d`.


## Rev223 — selected D1C-ID1 Core owner seam

**REQ-CB0189D547719E11BA3F-R223-01.** DurableCapabilities separates inert declared DurableVersion from effective current qualification. Only original admitted database/attempt with live Core and registry state produces qualified observation; current owner separately checks actual physical fence and authorization, not guaranteed by this inert capability report.

**TEST-CB0189D547719E11BA3F-R223-01 (verifies REQ-CB0189D547719E11BA3F-R223-01).** Mode2/owner qualification refusal, live observation, unavailable after unresolved owner fence; no fallback. Exact local execution evidence separate; full provider, release and production qualification remain NotRun.
