---
document_id: "SDB-DOC-85FFCED3E3473CC9C32D"
title: "Rust contract: crates/samueldb-storage-lsm/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-lsm/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-storage-lsm/src/lib.contract.md"
implementation_path: "crates/samueldb-storage-lsm/src/lib.rs"
parent_contract: "docs/implementation/crates/storage-lsm.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-85FFCED3E3473CC9C32D-813FFB0E44","REQ-85FFCED3E3473CC9C32D-6D2BA34116","REQ-85FFCED3E3473CC9C32D-R153-01","REQ-85FFCED3E3473CC9C32D-R153-02","REQ-85FFCED3E3473CC9C32D-R193-01","REQ-85FFCED3E3473CC9C32D-R195-01","REQ-85FFCED3E3473CC9C32D-R196-01"]
test_ids: ["TEST-85FFCED3E3473CC9C32D-A2E94225D0","TEST-85FFCED3E3473CC9C32D-E3641F06A0","TEST-85FFCED3E3473CC9C32D-83E15902D6","TEST-85FFCED3E3473CC9C32D-R153-01","TEST-85FFCED3E3473CC9C32D-R153-02","TEST-85FFCED3E3473CC9C32D-R193-01","TEST-85FFCED3E3473CC9C32D-R195-01","TEST-85FFCED3E3473CC9C32D-R196-01"]
referenced_requirement_ids: ["F48"]
prior_document_sha256: "2f63cd1a76474e2c5c2174b6034612fef24c94fb67c926dcf7919183489d626a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6c5c9b49431a3ec2e1f58d53d14ea47f2860eae2fe8ea0c27a552e7bcc217be9"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-85FFCED3E3473CC9C32D-813FFB0E44","REQ-85FFCED3E3473CC9C32D-6D2BA34116"],"dependency":["TEST-85FFCED3E3473CC9C32D-83E15902D6"],"verification":["TEST-85FFCED3E3473CC9C32D-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-85FFCED3E3473CC9C32D-R153-01","test":"TEST-85FFCED3E3473CC9C32D-R153-01","status":"NotRun"},{"requirement":"REQ-85FFCED3E3473CC9C32D-R153-02","test":"TEST-85FFCED3E3473CC9C32D-R153-02","status":"NotRun"},{"requirement":"REQ-85FFCED3E3473CC9C32D-R193-01","test":"TEST-85FFCED3E3473CC9C32D-R193-01","status":"NotRun"},{"requirement":"REQ-85FFCED3E3473CC9C32D-R195-01","test":"TEST-85FFCED3E3473CC9C32D-R195-01","status":"NotRun"},{"requirement":"REQ-85FFCED3E3473CC9C32D-R196-01","test":"TEST-85FFCED3E3473CC9C32D-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate LSM provider profile needs exact run/manifest/codec/overlap and retention proof plus selected authority; no baseline storage change."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["LSM-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-lsm/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-lsm/src/lib.rs` · **Owner:** [storage-lsm authority](../../../docs/implementation/crates/storage-lsm.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F48](../../../docs/implementation/features/F48.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the storage-lsm boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for storage-lsm; bind declared sibling modules (bloom, compaction, engine, manifest, memtable, run), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Provider façades preserve proof and format boundaries (R082)

Expose the nominated LsmProvider, SortedRun, CompactionPlan and RunManifest without a public unchecked install path. A plan describes candidates, and a validated run is still private until manifest publication succeeds against expected predecessor with qualified writer proof. A caller holding complete run metadata and a successful flush cannot invoke a façade shortcut to retire the input runs.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Export SortedRun, CompactionPlan and RunManifest without public APIs that promote an uninstalled run or bypass expected-root comparison. The provider must carry provenance from bounded verified inputs to any candidate returned for publication. Fixture direct construction of a compaction description cannot invoke an unchecked activation or input deletion; incomplete candidate permits inspection only.

## Paired interface R092 · P06

[Integration rule P06](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#p06) · [Counterpart](../../../crates/samueldb-recovery/src/scrub.contract.md).

P06 provider-facing consumer of recovery/src/scrub scoped observations through the existing composing owner: keep optional filter bypass distinct from repair/adoption for required sorted runs, and require exact root/generation and authorized verification before acting. Diagnostics cannot call a direct manifest shortcut or choose an old readable run. Fixture only filter invalid means exact required run lookup; required run corruption is scoped failure unless separately qualified repair proves replacement, with old pins frozen until resolution.

## Implementation acceptance R097-STORAGE-17

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate PLAN-NOT-RETIREMENT: present a valid CompactionPlan and verified SortedRun but omit exact owning manifest activation. Public façade may inspect candidate, yet authorizing retirement or durable effects from plan/run alone must be impossible. On valid activated replacement, old members still require independently verified pin closure; close cancelled candidate-owned borrower leases without reclaiming shared generations.

## End-to-end schedule R101-S04-3

[Implementation schedule S04](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#s04) · [Step 1](../../../crates/samueldb-storage-api/src/lib.contract.md#end-to-end-schedule-r101-s04-1) · [Step 2](../../../crates/samueldb-storage-memory/src/lib.contract.md#end-to-end-schedule-r101-s04-2). Documentary acceptance only; not executed.

S04 optional-provider contrast, phase 3: present independently named optional LSM provider interface and complete SortedRun candidate as a distinct control for scoped qualification, not fallback from earlier G1-V or a promise that LSM durability is enabled. Distinguish qualified provider use, private verified candidate and actual manifest authority. Fault tries to choose available LSM merely because G1-V durable request refused: no side effects or automatic route changes; close private plan handles without returning necessary adopted-run pins.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: test planned public LsmProvider façade with complete staged SortedRun and CompactionPlan while deliberately withholding qualified conditional publication. Independent expected member trace keeps previous inputs selected. No unchecked method may retire source or make verified run authoritative; accepting syntactically valid plan as installation receipt is blocker. Distinguish scoped provider open from runtime adoption and free only never-selected candidate resources.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: expose LsmProvider, sorted-run descriptions, compaction planning and manifest evidence only after sibling bounds and ownership seams are in place and StoragePort qualifies requested profile. Do not export raw eligible-to-delete or install shortcuts. A complete plan and verified candidate stay private to owner authority until successful current-root comparison; no assumed WAL or transaction authority from provider registration.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

With an authorized current manifest and complete protected table proof, an eligible read or maintenance operation may continue under its named profile. A stale manifest or unproved retirement floor cannot evict older tables or publish a new generation. Keep required history, release only private staged outputs, and re-evaluate the current manifest and holds before retry.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/234-p014-compaction-retention-proof.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

A verified SortedRun and a delivered scan result borrow different evidence: cached run verification does not carry the caller's current manifest membership, retention horizon or pin. Expose provider descriptors without public conversion to a current read/retire grant; the owning engine must qualify exact selected run identities and count its own borrower before serving. A previous comparison outcome can describe history but cannot release a new reader or requalify a compacted horizon.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: optional LSM façade can expose plans and verified immutable run metadata only under admitted StoragePort and profile; a callable planned interface is not runtime activation or retirement authorization. No required current-root proof means candidate install/refund inactive. Requalify exact owner publication and surviving pins independently before using replacement or reclaiming inputs.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: expose planned LSM provider and private-layout descriptions only via approved StoragePort/encoding/platform/resource/error seams. Do not re-export concrete native handles or add independent commit/retirement authority through public plan constructors. Missing complete run membership and conditional owner proof leaves checked candidates private; no automatic reclaim, current-read confirmation or durable promise from façade.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet LSM-PUBLIC-PHASES, NotRun: call facade with verified SortedRun, CompactionPlan and no proved conditional installation; independently assert current manifest stays unchanged and staged handle cannot manufacture maintenance/commit authority. Positive control separately receives matching acknowledged run selection. Reviewer records owned profile/disposition and original pin state; no implicit provider activation or source retirement from complete candidate alone.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L27: Provider façades preserve proof and format boundaries (R082) | Review section |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-85FFCED3E3473CC9C32D-813FFB0E44 | 12 | requirement_group |
| REQ-85FFCED3E3473CC9C32D-6D2BA34116 | 17 | requirement_group |
| TEST-85FFCED3E3473CC9C32D-A2E94225D0 | 22 | evidence_group |
| TEST-85FFCED3E3473CC9C32D-E3641F06A0 | 55 | evidence_group |
| TEST-85FFCED3E3473CC9C32D-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: Export SortedRun, CompactionPlan and RunManifest without public APIs that promote an uninstalled run or bypass expected-root comparison. The provider must carry provenance from bounded verified inputs to any candidate returned for publication. Fixture direct construction of a compaction description cannot invoke an unchecked activation or input deletion; incomplete candidate permits inspection only. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for storage-lsm; bind declared sibling modules (bloom, compaction, engine, manifest, memtable, run), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-85FFCED3E3473CC9C32D-813FFB0E44, REQ-85FFCED3E3473CC9C32D-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Dependency boundary: expose planned LSM provider and private-layout descriptions only via approved StoragePort/encoding/platform/resource/error seams. Do not re-export concrete native handles or add independent commit/retirement authority through public plan constructors. Missing complete run membership and conditional owner proof leaves checked candidates private; no automatic reclaim, current-read confirmation or durable promise from façade.; existing IDs TEST-85FFCED3E3473CC9C32D-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: With an authorized current manifest and complete protected table proof, an eligible read or maintenance operation may continue under its named profile. A stale manifest or unproved retirement floor cannot evict older tables or publish a new generation. Keep required history, release only private staged outputs, and re-evaluate the current manifest and holds before retry. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Worksheet LSM-PUBLIC-PHASES, NotRun: call facade with verified SortedRun, CompactionPlan and no proved conditional installation; independently assert current manifest stays unchanged and staged handle cannot manufacture maintenance/commit authority. Positive control separately receives matching acknowledged run selection. Reviewer records owned profile/disposition and original pin state; no implicit provider activation or source retirement from complete candidate alone.; existing IDs TEST-85FFCED3E3473CC9C32D-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-85FFCED3E3473CC9C32D-813FFB0E44, REQ-85FFCED3E3473CC9C32D-6D2BA34116 and existing verification identifiers TEST-85FFCED3E3473CC9C32D-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Side-effect-free LSM façade for engine/run/manifest and maintenance contracts.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [engine.contract.md](engine.contract.md) · [manifest.contract.md](manifest.contract.md) · [compaction.contract.md](compaction.contract.md).

### Normative behaviour and paired acceptance

**REQ-85FFCED3E3473CC9C32D-R153-01.** Façade MUST not expose unqualified maintenance as ready write capability.

**TEST-85FFCED3E3473CC9C32D-R153-01 (NotRun; verifies REQ-85FFCED3E3473CC9C32D-R153-01).** NotRun — Import LsmProvider with missing authorized run manifest; write path remains unsupported/unready.

**REQ-85FFCED3E3473CC9C32D-R153-02.** Façade MUST not reclaim history without qualified retirement floor and owner protections.

**TEST-85FFCED3E3473CC9C32D-R153-02 (NotRun; verifies REQ-85FFCED3E3473CC9C32D-R153-02).** NotRun — Call maintenance through facade with old manifest pin at cut 63; old run remains protected.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Facade exports qualified provider composition without automatically starting maintenance or creating a reclamation candidate. A read capability may consume a selected exact manifest but does not grant compaction authority. Unselected format/ordering remains refused and no substitute provider is selected by availability.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [engine.contract.md](engine.contract.md).

**REQ-85FFCED3E3473CC9C32D-R193-01.** LSM facade MUST NOT instantiate background compaction or retire objects on import/capability inspection, nor promote a read-only manifest lease to maintenance.

**TEST-85FFCED3E3473CC9C32D-R193-01 (NotRun; verifies REQ-85FFCED3E3473CC9C32D-R193-01).** Import namespace and inspect capability with valid read-only manifest. No background task, writer or reclamation handle. Request compaction using that lease alone; refuse before accessing candidate output.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate LSM provider profile needs exact run/manifest/codec/overlap and retention proof plus selected authority; no baseline storage change..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### LSM-V1 source closure
Six internal roles memtable/run/manifest/compaction/bloom/engine and lib.rs facade under explicit default-off isolated reference selector. Expose opaque verified synthetic run inventory, positive sorted freeze/seal, exact point read and private immutable compaction candidate; no unchecked manifests or real write/reclamation capability. Resource/Error only direct normal dependencies; no Storage API/Platform/Encoding/WAL or host I/O, absent selector no active provider. Scope uses fixed u64 synthetic keys and externally admitted versions—not generic typed storage/comparator, persistent manifest/CRC, transaction visibility or production compaction. Same-source private tests only.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [engine.contract.md](engine.contract.md) · [manifest.contract.md](manifest.contract.md).

**REQ-85FFCED3E3473CC9C32D-R195-01.** LSM-V1 facade MUST preserve verified pure candidate boundary and positive scoped operation without exposing real publisher or unsupported comparator/codec.

**TEST-85FFCED3E3473CC9C32D-R195-01 (NotRun; verifies REQ-85FFCED3E3473CC9C32D-R195-01).** LS-07: selected fixture freezes and reads LS-01/06, compacts LS-04; default namespace no provider effects, unverified run/frame cannot construct qualified manifest. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-lsm/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): LSM-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-85FFCED3E3473CC9C32D-R196-01.** Preserve exact approved role crates/samueldb-storage-lsm/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-85FFCED3E3473CC9C32D-R196-01 (NotRun; verifies REQ-85FFCED3E3473CC9C32D-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-lsm/src/lib.contract.md membership and scope LSM-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-85FFCED3E3473CC9C32D-R234-01.** Default-off LSM-V1 facade exposes exact private freeze/run/closed inventory/filter/read/compaction only. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-85FFCED3E3473CC9C32D-R234-01 (NotRun in design; verifies REQ-85FFCED3E3473CC9C32D-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
