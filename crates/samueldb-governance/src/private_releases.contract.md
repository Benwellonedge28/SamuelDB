---
document_id: "SDB-DOC-D62E3764017CDA6077D7"
title: "Rust contract: crates/samueldb-governance/src/private_releases.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-governance/src/private_releases.rs"
contract_level: 4
design_path: "crates/samueldb-governance/src/private_releases.contract.md"
implementation_path: "crates/samueldb-governance/src/private_releases.rs"
parent_contract: "docs/implementation/crates/governance.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D62E3764017CDA6077D7-813FFB0E44","REQ-D62E3764017CDA6077D7-6D2BA34116","REQ-D62E3764017CDA6077D7-R153-01","REQ-D62E3764017CDA6077D7-R153-02","REQ-D62E3764017CDA6077D7-R193-01","REQ-D62E3764017CDA6077D7-R196-01","REQ-D62E3764017CDA6077D7-R197-01","REQ-D62E3764017CDA6077D7-R234-01"]
test_ids: ["TEST-D62E3764017CDA6077D7-A2E94225D0","TEST-D62E3764017CDA6077D7-FEAEA5B23F","TEST-D62E3764017CDA6077D7-765BC025D7","TEST-D62E3764017CDA6077D7-R153-01","TEST-D62E3764017CDA6077D7-R153-02","TEST-D62E3764017CDA6077D7-R193-01","TEST-D62E3764017CDA6077D7-R196-01","TEST-D62E3764017CDA6077D7-R197-01","TEST-D62E3764017CDA6077D7-R234-01"]
referenced_requirement_ids: ["F71"]
prior_document_sha256: "9616f054c9bd81aa255fc0932a5f0c4243ec3e0fa19c3d901231192a0818d35f"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "56362c17f266f274847eedda8d0bad94bb96aacc8d397152e52ffde34ea58e6f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D62E3764017CDA6077D7-813FFB0E44","REQ-D62E3764017CDA6077D7-6D2BA34116"],"dependency":["TEST-D62E3764017CDA6077D7-765BC025D7"],"verification":["TEST-D62E3764017CDA6077D7-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-D62E3764017CDA6077D7-R153-01","test":"TEST-D62E3764017CDA6077D7-R153-01","status":"NotRun"},{"requirement":"REQ-D62E3764017CDA6077D7-R153-02","test":"TEST-D62E3764017CDA6077D7-R153-02","status":"NotRun"},{"requirement":"REQ-D62E3764017CDA6077D7-R193-01","test":"TEST-D62E3764017CDA6077D7-R193-01","status":"NotRun"},{"requirement":"REQ-D62E3764017CDA6077D7-R196-01","test":"TEST-D62E3764017CDA6077D7-R196-01","status":"NotRun"},{"requirement":"REQ-D62E3764017CDA6077D7-R197-01","test":"TEST-D62E3764017CDA6077D7-R197-01","status":"NotRun"},{"requirement":"REQ-D62E3764017CDA6077D7-R234-01","test":"TEST-D62E3764017CDA6077D7-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Privacy mechanism and budget policy, exact release-intent and atomic owner publication protocol."}
r196_review: {"disposition":"GOV1-RELEASE-RESOLVE scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["GOV1-RELEASE-RESOLVE: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-governance/src/private_releases.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-governance/src/private_releases.rs` · **Owner:** [governance authority](../../../docs/implementation/crates/governance.md) · **Origin:** [35-advanced-features-work-packages](../../../docs/implementation/35-advanced-features-work-packages.md).  
**Feature obligations:** [F71](../../../docs/implementation/features/F71.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved bounded statistical template, privacy domain and budget → single recorded sanitized release

This file operates inside the governance boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate policy and charge one durable release; same digest retries same result, never infer anonymous guarantee

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PolicyDenied or Unsupported at missing budget/proof

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Parallel releases don't overspend and canceled unknown not sampled twice
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Attribute provenance and reclassification (R079)

Outward disposition may expose only approved coarse reason and authorized aggregate status. Do not reveal historical label, private fact value or one-record completeness through profile not qualified for that disclosure.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ResolveRelease(template identity, privacy domain/cut, operation ID, authority budget state) → existing release, new admitted operation, or refusal.** Resolve existing operation before considering fresh reservation, and compare template/cut digests. A lost publication response recovers its original authorized recorded release, not sample twice; if disposition remains uncertain no independently reserved replacement is attempted.

## Paired interface R093 · U05

[Integration rule U05](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u05) · [Counterpart](../../../crates/samueldb-security/src/privacy.contract.md).

**U05 consumer ← Security Privacy (crates/samueldb-security/src/privacy.rs).** Recheck exact template, audience, domain, current policy and original operation disposition before any privacy-budget reservation. Duplicate retry returns same authorized release when known, not fresh sampling or another spend; losing audience eligibility suppresses release while preserving owner accounting and discarding private staging.

## Implementation acceptance R094-OPS-21

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**GOV-A02.** In isolated model fixture set privacy allowance to one template reservation. Accept one operation A, then interrupt delivery and present same A and distinct B under identical reservation size. Authorized lookup of A can recover same output when recorded without another reservation; B cannot spend while allowance is exhausted/held. Record budget and private buffer counts, no hidden row count.

## End-to-end schedule R102-O04-2

[Implementation schedule O04](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#o04) · [Step 1](../../../crates/samueldb-security/src/lib.contract.md#end-to-end-schedule-r102-o04-1) · [Step 3](../../../crates/samueldb-observability/src/lib.contract.md#end-to-end-schedule-r102-o04-3). Documentary acceptance only; not executed.

**O04 · Resolve or reserve once.** Resolve exact original operation under current qualified audience evidence first, then reserve at most one eligible private release in fixture. Interrupted delivery followed by exact authorized lookup may recover same recorded release without resample or budget decrement. Changed purpose or unmatched operation must not reuse original evidence; free private buffers on denied delivery.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Privacy budget sign-off.** Observe actual qualified budget-owner ledger and separately measure intended sink publication counts scoped to exact operation/cut/template. Interrupt after one authorized recorded release before delivery, then retry same identity and verify zero further spend/sampling. Different or unauthorized audience observes no release or private budget details; cleanup does not undo recorded spend.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Validate approved release template, privacy domain/cut and scoped purpose before resolving original operation or reserving transactional budget with owner. Give only permitted recorded output to release sink after separate current disclosure check. Missing budget proof or unresolved existing effect blocks a new sample; do not reuse other audience evidence, retry by resampling, or claim unpublished result has not spent budget.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

**Failure decisions:** Denied purpose/insufficient budget before admission reserves no release and emits no private output; retry only under authorized valid template and sufficient budget. Ambiguous delivery after original qualified recording preserves budget spend and resolves original release rather than sampling again. A revoked output scope can block delivery of recorded result without refunding or changing the owner decision.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/crates/governance.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Version a qualified release by exact bounded template, privacy domain/cut and recipient policy, and record spend and sanitized result together under its originating release identity. A query with changed population, precision or audience is not an authorized reread of that release. Require separate qualified admission for changes; do not recompute lost previously recorded output or leak budget via denial detail.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Privacy-accounted durable release is optional and not an implication of G1-V, general durable storage or ordinary scoped export. Need exact qualified template/domain/cut, atomic budget settlement, loss/duplicate recovery and approved disclosure with real owner evidence. Keep release disabled until independently proven; do not resample to emulate retry or advertise differential-privacy guarantees from labels.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

**Dependency guard:** Governance owns release rules/intent over core/types/security/error, not transaction, storage or key-provider internals. Atomic release accounting and durable disposition come from authorized owning interface/evidence, not locally minted receipt. If no qualified owner admission exists with exact budget and scope, disable release without reserving an alternate consumer-controlled path.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Privacy accounting worksheet.** Approved synthetic exact template/cut and single-unit budget authorize one recorded release without exporting source data. Drop its response, resolve same original identity, then attempt separate release within exhausted budget. Independent budget and sink-owner records show one spend, no second sampled value and lawful projection only where current. Preserve scoped accounting proof without raw sample rows.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D62E3764017CDA6077D7-813FFB0E44 | 12 | requirement_group |
| REQ-D62E3764017CDA6077D7-6D2BA34116 | 17 | requirement_group |
| TEST-D62E3764017CDA6077D7-A2E94225D0 | 22 | evidence_group |
| TEST-D62E3764017CDA6077D7-FEAEA5B23F | 55 | evidence_group |
| TEST-D62E3764017CDA6077D7-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/governance.md](../../../docs/implementation/crates/governance.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: **ResolveRelease(template identity, privacy domain/cut, operation ID, authority budget state) → existing release, new admitted operation, or refusal.** Resolve existing operation before considering fresh reservation, and compare template/cut digests. A lost publication response recovers its original authorized recorded release, not sample twice; if disposition remains uncertain no independently reserved replacement is attempted. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate policy and charge one durable release; same digest retries same result, never infer anonymous guarantee; existing IDs REQ-D62E3764017CDA6077D7-813FFB0E44, REQ-D62E3764017CDA6077D7-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R126; L90: **Dependency guard:** Governance owns release rules/intent over core/types/security/error, not transaction, storage or key-provider internals. Atomic release accounting and durable disposition come from authorized owning interface/evidence, not locally minted receipt. If no qualified owner admission exists with exact budget and scope, disable release without reserving an alternate consumer-controlled path.; existing IDs TEST-D62E3764017CDA6077D7-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R112; L72: **Failure decisions:** Denied purpose/insufficient budget before admission reserves no release and emits no private output; retry only under authorized valid template and sufficient budget. Ambiguous delivery after original qualified recording preserves budget spend and resolves original release rather than sampling again. A revoked output scope can block delivery of recorded result without refunding or changing the owner decision. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: **Privacy accounting worksheet.** Approved synthetic exact template/cut and single-unit budget authorize one recorded release without exporting source data. Drop its response, resolve same original identity, then attempt separate release within exhausted budget. Independent budget and sink-owner records show one spend, no second sampled value and lawful projection only where current. Preserve scoped accounting proof without raw sample rows.; existing IDs TEST-D62E3764017CDA6077D7-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D62E3764017CDA6077D7-813FFB0E44, REQ-D62E3764017CDA6077D7-6D2BA34116 and existing verification identifiers TEST-D62E3764017CDA6077D7-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

ResolveRelease binds privacy domain/cut, template, operation identity and authority budget state; returns existing record, new admission or refusal.

Controlling and related design paths: [privacy.contract.md](../../samueldb-security/src/privacy.contract.md) · [evidence_scope.contract.md](evidence_scope.contract.md).

### Normative behaviour and paired acceptance

**REQ-D62E3764017CDA6077D7-R153-01.** An unknown release outcome MUST resolve original identity before fresh budget reservation.

**TEST-D62E3764017CDA6077D7-R153-01 (NotRun; verifies REQ-D62E3764017CDA6077D7-R153-01).** NotRun: Lose response after authorized release recording; retry same operation. Assert original result recovered, no second privacy debit/sample.

**REQ-D62E3764017CDA6077D7-R153-02.** An operation identity MUST NOT be reused with different template or source cut.

**TEST-D62E3764017CDA6077D7-R153-02 (NotRun; verifies REQ-D62E3764017CDA6077D7-R153-02).** NotRun: Retry recorded operation with altered cut digest; assert conflict and no new reservation or result.

### Applicability and remaining decisions

Authority budget and privacy domain are explicit; no discretionary activation or sampling authorization arises from documentation.

**Open before D4:** Privacy mechanism, approved budget policy and atomic evidence protocol remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Bind a private release intent to immutable source cut, approved transformation/recipient scope and original reservation identity. A locally complete candidate awaiting terminal receipt is not a fresh release opportunity; uncertain publication holds original reservation/evidence until resolution.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [evidence_scope.contract.md](evidence_scope.contract.md) · [privacy.contract.md](../../samueldb-security/src/privacy.contract.md).

**REQ-D62E3764017CDA6077D7-R193-01.** After lost publication reply a second release may not acquire a replacement budget without original terminal resolution.

**TEST-D62E3764017CDA6077D7-R193-01 (NotRun; verifies REQ-D62E3764017CDA6077D7-R193-01).** Reserve 3 units under intent I, lose release reply; request same visible result under new I2. No second reservation or release inferred; resolve I first and account original reservation once.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Privacy mechanism and budget policy, exact release-intent and atomic owner publication protocol..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own exact immutable DP0 intent and observed owner receipt disposition matching. Same op differing domain/audience/template/epoch/mechanism/parameter/template/group/budget digest fields conflicts. Pending/Unavailable remains unresolved (no reserve/sample), known committed with exact spend/result/terminal refs returns authorized private historical reference only, aborted historical no automatic retry. Missing only can propose original reservation when independent observed current scope and qualified mechanism/composition/budget fact match; never performs reservation/math or releases data. Distinguish current disclosure from historical accounting.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [34-privacy-preserving-aggregates.md](../../../docs/implementation/34-privacy-preserving-aggregates.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md).

**REQ-D62E3764017CDA6077D7-R196-01.** GOV1 resolver MUST never propose fresh spend/re-sampling after uncertain or known prior outcome and must bind all scope/template/parameter identities.

**TEST-D62E3764017CDA6077D7-R196-01 (NotRun; verifies REQ-D62E3764017CDA6077D7-R196-01).** GOV1-R: Pending exact K ⇒ resolve original; K changed group digest conflicts; Known committed K with spend S/result R/terminal T + matching scope ⇒ historical reference only and no new reserve. Missing plus exact current qualified facts ⇒ CandidateReserve(K), missing composition basis refuses.

**Design handoff disposition:** GOV1-RELEASE-RESOLVE scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-governance/src/private_releases.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): GOV1-RELEASE-RESOLVE. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D62E3764017CDA6077D7-R197-01.** Preserve exact approved role crates/samueldb-governance/src/private_releases.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D62E3764017CDA6077D7-R197-01 (NotRun; verifies REQ-D62E3764017CDA6077D7-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-governance/src/private_releases.contract.md membership and scope GOV1-RELEASE-RESOLVE with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Original private release-intent resolver

**REQ-D62E3764017CDA6077D7-R234-01.** Compare complete prior intent before any fresh reservation proposal; changed original conflict. Unavailable unresolved; matching pending preserves opaque reservation, known committed/aborted exposes only private references under current exact eligible scope, no replay or sampling. Only true Missing with independent matching qualified mechanism, composition and budget authority facts yields opaque original plan. No actual spend, privacy or publication.

**TEST-D62E3764017CDA6077D7-R234-01 (NotRun; verifies REQ-D62E3764017CDA6077D7-R234-01).** Exact pending, changed group digest, unavailable, known committed/aborted, missing/qualified only; compile-negative reserve proposal.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
