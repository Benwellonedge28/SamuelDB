---
document_id: "SDB-DOC-79051BD1F6E4510C2B9B"
title: "Rust contract: crates/samueldb-server/src/server.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-server/src/server.rs"
contract_level: 4
design_path: "crates/samueldb-server/src/server.contract.md"
implementation_path: "crates/samueldb-server/src/server.rs"
parent_contract: "docs/implementation/crates/server.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-79051BD1F6E4510C2B9B-813FFB0E44","REQ-79051BD1F6E4510C2B9B-6D2BA34116","REQ-79051BD1F6E4510C2B9B-R154-01","REQ-79051BD1F6E4510C2B9B-R154-02"]
test_ids: ["TEST-79051BD1F6E4510C2B9B-A2E94225D0","TEST-79051BD1F6E4510C2B9B-55116AEEF9","TEST-79051BD1F6E4510C2B9B-66BC268FF8","TEST-79051BD1F6E4510C2B9B-R154-01","TEST-79051BD1F6E4510C2B9B-R154-02"]
referenced_requirement_ids: ["F21","F24","F25","F26"]
prior_document_sha256: "b60f800f1234dee02d598e1d7e318943d84fb0703d09086dac1cd8518480429e"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "521dd88994e7ec1b261d0f0cff225fdc46b9c174c3639597b6d487578c95c53c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-79051BD1F6E4510C2B9B-813FFB0E44","REQ-79051BD1F6E4510C2B9B-6D2BA34116"],"dependency":["TEST-79051BD1F6E4510C2B9B-66BC268FF8"],"verification":["TEST-79051BD1F6E4510C2B9B-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-79051BD1F6E4510C2B9B-R154-01","test":"TEST-79051BD1F6E4510C2B9B-R154-01","status":"NotRun"},{"requirement":"REQ-79051BD1F6E4510C2B9B-R154-02","test":"TEST-79051BD1F6E4510C2B9B-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-server/src/server.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-server/src/server.rs` · **Owner:** [server authority](../../../docs/implementation/crates/server.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F26](../../../docs/implementation/features/F26.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved listener profile, recovered authorities and readiness gates → scoped service lifecycle status

This file operates inside the server boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify config and required capabilities, acquire authority, recover/check independently before Ready, then dispatch typed authorized requests; no degraded unqualified write enablement.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
NotReady; RecoveryBlocked; UnsupportedProfile; AuthorityLost.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Required log missing during startup leaves liveness distinguishable from readiness; write reaches neither executor nor WAL.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Service drain and separate restart readiness (R078)

Process phases Bootstrapping→Serving→Draining→TransportStopped distinguish clean stop from transport removal. Clean completion requires underlying provider release or exclusion evidence; process death or supervisor removal alone cannot reassign writer authority.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**GetReadyRoute(server lease, startup generation, current capability view) → authority route or unavailable.** Compare live lifecycle state before issuing route lease. A matching ready generation can enqueue admitted work; a cached ready route after drain begins cannot create new work. Release pending admission reservations independently of the storage owner's decision.

## Paired interface R089 · O09

[Integration rule O09](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o09) · [Counterpart](../../../crates/samueldb-server/src/shutdown.contract.md).

**O09 producer → Server Shutdown (crates/samueldb-server/src/shutdown.rs).** Provide generation-bound admission lifecycle and scoped count/lease evidence; keep resource and owner decision distinct. Begin transition blocks new admission in that generation before exposing its drain view. Cached ready view must not start work after closure.

## Implementation acceptance R097-OPS-34

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D34.** Ready route for generation G acquired by first authorized request can be pinned through admitted dispatch. Start drain before second attempt: cached ready view cannot grant another lease. Track zero new admissions after drain linearization and distinguish the first request's unresolved owner disposition from readiness state.

## End-to-end schedule R102-O02-2

[Implementation schedule O02](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#o02) · [Step 1](../../../crates/samueldb-server/src/lib.contract.md#end-to-end-schedule-r102-o02-1) · [Step 3](../../../crates/samueldb-error/src/error_category.contract.md#end-to-end-schedule-r102-o02-3). Documentary acceptance only; not executed.

**O02 · Gate ready route.** Publish route only after every required startup proof is live in generation G. Interrupt before final readiness evidence and require zero accepted work; once ready, allow one scoped route lease, then begin drain and reject subsequent admission from cached G evidence. Release route accounting without asserting any prior accepted owner decision.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Ready-to-drain sign-off.** Capture actual readiness/admission linearization and independently observe in-flight owner references. Cached route after drain cannot admit another request, while previously admitted work maintains its genuine resolved or unresolved status. Verify no response or health state at shutdown manufactures the owner's decision.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Compare live server generation and current readiness before accepting owner work, and use the admitted policy/profile to transfer bounded route lease to qualified runtime. On close/drain reject new admissions under that generation before retiring resources. Unknown owner disposition is still unresolved after transport/endpoint closure; do not activate a substitute store or treat drain as rollback.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Stale ready route or active drain rejects new admission without new work; release cached route leases. Existing accepted owner work may remain unresolved after deadline or transport close; do not claim abort or continue automatically on a replacement generation. Retry service startup/admission only under fresh qualified readiness and resolve old work through original owner independently.

## Master clause reconciliation R119 M28-010

[Pinned master clause M28-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1231-L1231) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m28-010). Reviewed-partial; design only, runtime NotRun.

A Monitoring Dashboard must consume scoped readiness/health and owner observations, not issue readiness itself. Leave unready or mixed-generation observations distinguishable from a coherent ready service; passive monitoring cannot query raw session authority or start recovery. Missing current observations never grants new admissions simply because a preceding dashboard sample was healthy.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

**Release relevance:** Hosted readiness/admission is independent of embedded G1-V and even of proving W1 decoder behavior. Require actual current lifecycle, recovery fixture, scoped transport and close/drain schedules before advertising service availability. If missing, remain unready and admit no work; requalify exact startup generation/profile and report unresolved owner effects truthfully.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Own ServiceState and phase coordination using existing recovery/config/platform/security/observability and engine owner inputs. No direct storage/WAL internals, client/CLI or registry generation bypass to decide authority or “repair” lifecycle. Absent current readiness or unresolved drain work blocks corresponding claims without replacing authoritative outcome.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

**Admission lifecycle worksheet.** At independently qualified hosted generation G admit one owner route, begin scoped drain and submit second request via cached ready view. Observe zero new admission after close point and actual first owner disposition unchanged or unresolved until owner confirms. Record readiness generation, owner decision/barrier and resource accounting separately; cached dashboard/health is not admissible authority.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R112 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L65: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-79051BD1F6E4510C2B9B-813FFB0E44 | 12 | requirement_group |
| REQ-79051BD1F6E4510C2B9B-6D2BA34116 | 17 | requirement_group |
| TEST-79051BD1F6E4510C2B9B-A2E94225D0 | 22 | evidence_group |
| TEST-79051BD1F6E4510C2B9B-55116AEEF9 | 55 | evidence_group |
| TEST-79051BD1F6E4510C2B9B-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/server.md](../../../docs/implementation/crates/server.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: **GetReadyRoute(server lease, startup generation, current capability view) → authority route or unavailable.** Compare live lifecycle state before issuing route lease. A matching ready generation can enqueue admitted work; a cached ready route after drain begins cannot create new work. Release pending admission reservations independently of the storage owner's decision. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Verify config and required capabilities, acquire authority, recover/check independently before Ready, then dispatch typed authorized requests; no degraded unqualified write enablement.; existing IDs REQ-79051BD1F6E4510C2B9B-813FFB0E44, REQ-79051BD1F6E4510C2B9B-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: **Dependency/authority guard:** Own ServiceState and phase coordination using existing recovery/config/platform/security/observability and engine owner inputs. No direct storage/WAL internals, client/CLI or registry generation bypass to decide authority or “repair” lifecycle. Absent current readiness or unresolved drain work blocks corresponding claims without replacing authoritative outcome.; existing IDs TEST-79051BD1F6E4510C2B9B-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: **Failure decisions:** Stale ready route or active drain rejects new admission without new work; release cached route leases. Existing accepted owner work may remain unresolved after deadline or transport close; do not claim abort or continue automatically on a replacement generation. Retry service startup/admission only under fresh qualified readiness and resolve old work through original owner independently. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: **Admission lifecycle worksheet.** At independently qualified hosted generation G admit one owner route, begin scoped drain and submit second request via cached ready view. Observe zero new admission after close point and actual first owner disposition unchanged or unresolved until owner confirms. Record readiness generation, owner decision/barrier and resource accounting separately; cached dashboard/health is not admissible authority.; existing IDs TEST-79051BD1F6E4510C2B9B-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-79051BD1F6E4510C2B9B-813FFB0E44, REQ-79051BD1F6E4510C2B9B-6D2BA34116 and existing verification identifiers TEST-79051BD1F6E4510C2B9B-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Selected provider/lifecycle authority with recovery gate produces service readiness independently of liveness.

Controlling and related design paths: [server.md](../../../docs/implementation/crates/server.md).

### Normative behaviour and paired acceptance

**REQ-79051BD1F6E4510C2B9B-R154-01.** MUST remain not ready until all required recovery and authority checks are independently qualified, with no degraded mutation enablement

**TEST-79051BD1F6E4510C2B9B-R154-01 (NotRun; verifies REQ-79051BD1F6E4510C2B9B-R154-01).** NotRun: omit one required log segment during startup and assert live-not-ready state with zero WAL append

**REQ-79051BD1F6E4510C2B9B-R154-02.** MUST withdraw ready admission when required authority is lost rather than continue under stale recovered state

**TEST-79051BD1F6E4510C2B9B-R154-02 (NotRun; verifies REQ-79051BD1F6E4510C2B9B-R154-02).** NotRun: revoke writer authority after Ready and request new write; assert NotReady or AuthorityLost with no mutation

### Applicability and remaining decisions

Only the existing server owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
