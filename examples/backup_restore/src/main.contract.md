---
document_id: "SDB-DOC-282F3EF6900E08FF8772"
title: "Rust contract: examples/backup_restore/src/main.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 238
status: "draft"
implementation_status: "not-started"
component: "examples/backup_restore/src/main.rs"
contract_level: 4
design_path: "examples/backup_restore/src/main.contract.md"
implementation_path: "examples/backup_restore/src/main.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-282F3EF6900E08FF8772-813FFB0E44","REQ-282F3EF6900E08FF8772-6D2BA34116","REQ-282F3EF6900E08FF8772-R154-01","REQ-282F3EF6900E08FF8772-R154-02","REQ-282F3EF6900E08FF8772-R162-01","REQ-282F3EF6900E08FF8772-R193-01","REQ-282F3EF6900E08FF8772-R194-01","REQ-282F3EF6900E08FF8772-R195-01","REQ-282F3EF6900E08FF8772-R238-01"]
test_ids: ["TEST-282F3EF6900E08FF8772-A2E94225D0","TEST-282F3EF6900E08FF8772-E3641F06A0","TEST-282F3EF6900E08FF8772-83E15902D6","TEST-282F3EF6900E08FF8772-R154-01","TEST-282F3EF6900E08FF8772-R154-02","TEST-282F3EF6900E08FF8772-R162-01","TEST-282F3EF6900E08FF8772-R193-01","TEST-282F3EF6900E08FF8772-R194-01","TEST-282F3EF6900E08FF8772-R195-01","TEST-282F3EF6900E08FF8772-R238-01"]
referenced_requirement_ids: ["F19","F64","F75"]
prior_document_sha256: "df85e094c35d0d397bf64eeafa9ae592b3fb48a13922030f280bf056e3293e55"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "63ffd56be18ac401b5adad18891abc9ddd8fbea5615c91f24fd0b5b49b300acb"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-282F3EF6900E08FF8772-813FFB0E44","REQ-282F3EF6900E08FF8772-6D2BA34116"],"dependency":["TEST-282F3EF6900E08FF8772-83E15902D6"],"verification":["TEST-282F3EF6900E08FF8772-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-282F3EF6900E08FF8772-R154-01","test":"TEST-282F3EF6900E08FF8772-R154-01","status":"NotRun"},{"requirement":"REQ-282F3EF6900E08FF8772-R154-02","test":"TEST-282F3EF6900E08FF8772-R154-02","status":"NotRun"},{"requirement":"REQ-282F3EF6900E08FF8772-R162-01","test":"TEST-282F3EF6900E08FF8772-R162-01","status":"NotRun"},{"requirement":"REQ-282F3EF6900E08FF8772-R193-01","test":"TEST-282F3EF6900E08FF8772-R193-01","status":"NotRun"},{"requirement":"REQ-282F3EF6900E08FF8772-R194-01","test":"TEST-282F3EF6900E08FF8772-R194-01","status":"NotRun"},{"requirement":"REQ-282F3EF6900E08FF8772-R195-01","test":"TEST-282F3EF6900E08FF8772-R195-01","status":"NotRun"},{"requirement":"REQ-282F3EF6900E08FF8772-R238-01","test":"TEST-282F3EF6900E08FF8772-R238-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified backup format, restore authority and target writer; no archive-derived activation."}
r194_review: {"disposition":"D4 scoped documentary handoff for inherited archive-id1 host only; runtime NotRun","remaining_gate":"Broader roles remain outside this scoped D4: Writer restoration, AP1, protected import and adoption require independently approved scope. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute."}
approved_design_scopes: ["archive-id1 host: D4 scoped; runtime NotRun"]
---

# Rust contract: examples/backup_restore/src/main.rs

**Status:** proposed design; source not included. **Target type:** Synthetic example.  
**Source:** `examples/backup_restore/src/main.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F19](../../../docs/implementation/features/F19.md), [F64](../../../docs/implementation/features/F64.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Offline isolated recovery and archive scope example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Enter staged target under fresh writer and verify bounds without modifying original snapshot.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Executable examples and independent proof boundaries (R081)

Create k=1 at verified cut C and change source to k=2. In an independently qualified operating mode, restore C into private staging with k=1 while source remains k=2. Missing required extent prevents target success. An independently verified staged target does not itself grant writable adoption.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

At verified cut C set A=2,B=3. Modify only A later to 5, then restore C into fresh isolated target; expected target sum 5 and live source sum 8. Suppress B extent in control; no verified-target result or ordinary writable ready label. Emit selected cut, independent verification outcome and separately qualified adoption status.

## Paired interface R091 · L08

[Integration rule L08](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#l08) · [Counterpart](../../../tests/integration/archive_format_parity.contract.md).

L08 operator half: show staged authorized clone with k=4 and entitled F under intact C. For repacked missing-F fixture never print verified recoverable, even if k=4 reads. Read-only verification is not adoption and old source remains unchanged. Do not show raw receipt keys.

## Implementation acceptance R097-TESTS-02

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D02 positive: pin C with k=3 and known authorized durable abort F, then change source to k=5. Reconstruct exact C into distinct isolated qualified target only after archive/coverage proof; independently compare k and F. Negative retains row bytes but omits required F evidence; print incomplete verification, not Ready. Release source pin only when authorized dependency handling completes; target adoption is a distinct optional proof.

## End-to-end schedule R101-V07-1

[Implementation schedule V07](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v07) · [Step 2](../../../tests/fault/replica_failure.contract.md#end-to-end-schedule-r101-v07-2) · [Step 3](../../../tests/integration/hardware_recovery.contract.md#end-to-end-schedule-r101-v07-3). Documentary acceptance only; not executed.

V07 setup: qualified synthetic backup cut C contains k=8 and independently authorized abort outcome F; source later k=9. Intact C target clone remains staged until independent coverage and target custody proven. Negative clone has same row but unverified eligible abort evidence. Explicitly label drill as documentary and restore does not mutate source. NotRun.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R101-V07-1 attach example target/qualification tuple, expected k=8 and entitled abort F at exact C, and untouched live source k=9. Negative verifiable row with unproved F must keep target staged, never claim restore-ready. Missing independent required-outcome or original-source observation means Incomplete and does not permit conversion of example output into restore proof.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build only when samueldb-backup/src/backup.rs and samueldb-backup/src/restore.rs publish separate scoped archive and staged-read surface under an independently selected eligible provider. Load exact older source cut and authorized expected outcomes before demonstrations; reader onboarding consumes staged/verified distinction, not an adoption grant. Missing provider, retained coverage or governable target-read projection must show unsupported/not wired; no hooks or source mutation.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R101-V07-1: exact cut C needs eligible F even when target k=8 correctly matches; missing F refusal keeps target staged. Reporting Ready after observed missing F is Fail. Missing custody/current-adoption observer is Incomplete; optional restore without qualified provider is Unsupported. Preserve archive, read-only source k=9 and isolated candidate evidence; rerun on separate target and recheck current authority before cleanup.

## Master clause reconciliation R120 M50-008

[Pinned master clause M50-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2988-L2988) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m50-008). Reviewed-partial; design only, runtime NotRun.

A tested restoration needs an independently verified exact source cut C, readable target values and retained original authorized outcome F where required; correct displayed rows alone cannot certify backup restorable. Separate intact and missing-F archive/control fixtures, retain source witness unchanged, distinguish staged verification from independently authorized adoption, and require future actual observed target and authority evidence rather than a documentary pass.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later B1/H1 example. Backup verification and restore owners must observe exact C/F rather than trust same rows at target, as in R101-V07-1. If archive/custody/adoption proof is missing, keep staged or label unsupported and never show normal writable Ready. Requalify changed format/source custody/provider and rerun an isolated clone; a successful documented walkthrough is not measured restore evidence.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use separately qualified public staging/read verification rooted in samueldb-backup/src/restore.rs and samueldb-backup/src/verification.rs; example reader requests authorized exact cut and reports verified read-only target only. Do not mutate provider manifests, restore via local fixture byte copies, or bypass adoption policy. Missing custody/cut/authority evidence keeps target staged or example Unsupported without touching source.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR01 fixture: later qualified C archive with authorized committed row k=8 and definite abort F, source later k=9. Independent oracle says staged complete target proves C/k=8/F without touching source. Missing F in same-row clone blocks verified restoration and Ready. Retain cut/manifest comparison, target-adoption status and source before/after identity separately; all simulated/example output is NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L83: literal candidate | Review context |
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
| REQ-282F3EF6900E08FF8772-813FFB0E44 | 12 | requirement_group |
| REQ-282F3EF6900E08FF8772-6D2BA34116 | 17 | requirement_group |
| TEST-282F3EF6900E08FF8772-A2E94225D0 | 22 | evidence_group |
| TEST-282F3EF6900E08FF8772-E3641F06A0 | 55 | evidence_group |
| TEST-282F3EF6900E08FF8772-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/core.md](../../../docs/implementation/crates/core.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: At verified cut C set A=2,B=3. Modify only A later to 5, then restore C into fresh isolated target; expected target sum 5 and live source sum 8. Suppress B extent in control; no verified-target result or ordinary writable ready label. Emit selected cut, independent verification outcome and separately qualified adoption status. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-282F3EF6900E08FF8772-813FFB0E44, REQ-282F3EF6900E08FF8772-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: Use separately qualified public staging/read verification rooted in samueldb-backup/src/restore.rs and samueldb-backup/src/verification.rs; example reader requests authorized exact cut and reports verified read-only target only. Do not mutate provider manifests, restore via local fixture byte copies, or bypass adoption policy. Missing custody/cut/authority evidence keeps target staged or example Unsupported without touching source.; existing IDs TEST-282F3EF6900E08FF8772-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R114; L72: R101-V07-1: exact cut C needs eligible F even when target k=8 correctly matches; missing F refusal keeps target staged. Reporting Ready after observed missing F is Fail. Missing custody/current-adoption observer is Incomplete; optional restore without qualified provider is Unsupported. Preserve archive, read-only source k=9 and isolated candidate evidence; rerun on separate target and recheck current authority before cleanup. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: WR01 fixture: later qualified C archive with authorized committed row k=8 and definite abort F, source later k=9. Independent oracle says staged complete target proves C/k=8/F without touching source. Missing F in same-row clone blocks verified restoration and Ready. Retain cut/manifest comparison, target-adoption status and source before/after identity separately; all simulated/example output is NotRun.; existing IDs TEST-282F3EF6900E08FF8772-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-282F3EF6900E08FF8772-813FFB0E44, REQ-282F3EF6900E08FF8772-6D2BA34116 and existing verification identifiers TEST-282F3EF6900E08FF8772-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic source cut and scoped archive fixture → isolated target verification result and separate adoption status.

Controlling and related design paths: [restore.contract.md](../../../crates/samueldb-backup/src/restore.contract.md) · [verification.contract.md](../../../crates/samueldb-backup/src/verification.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

### Normative behaviour and paired acceptance

**REQ-282F3EF6900E08FF8772-R154-01.** MUST demonstrate exact selected cut with isolated target while preserving live source

**TEST-282F3EF6900E08FF8772-R154-01 (NotRun; verifies REQ-282F3EF6900E08FF8772-R154-01).** NotRun: At cut C A=2,B=3, later source A=5; restore C to fresh target, assert target total 5, unchanged live source total 8.

**REQ-282F3EF6900E08FF8772-R154-02.** MUST withhold target verification and writable adoption when required archive coverage missing

**TEST-282F3EF6900E08FF8772-R154-02 (NotRun; verifies REQ-282F3EF6900E08FF8772-R154-02).** NotRun: Omit B extent yet produce matching total by wrong synthetic substitute; verify no authenticated success/Ready and staged target remains isolated.

### Applicability and remaining decisions

Offline example over public separately qualified recovery; no real deployment, direct byte copy or adoption policy bypass.

**Open before D4:** Restore coverage/custody and actual independent adoption observer remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Use existing host path and explicit separate archive-id1 cell. Source is an independently qualified synthetic mode3 owner, destination private and isolated. Invoke backup owner phase-specific public APIs to capture/publish qualified current archive, verify expected extent/cut and obtain read-only exact target inspection; report absent scope/coverage as unavailable. No direct crypto, writer promotion, external operations, import/mapping, or duplicate engine. Keep immutable source unchanged; no actual fixture run claimed.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [backup.md](../../../docs/implementation/crates/backup.md) · [backup_restore.contract.md](../../../tests/integration/backup_restore.contract.md).

**REQ-282F3EF6900E08FF8772-R162-01.** MUST report exact mode3 archive and read-only inspection outcomes separately from source serving Ready or structural bytes.

**TEST-282F3EF6900E08FF8772-R162-01 (NotRun; verifies REQ-282F3EF6900E08FF8772-R162-01).** Proposed NotRun: synthetic host receives a structurally complete archive but missing independent H/allocation proof; report unqualified inspection, no writer-ready result and no source modification.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Read-only verification and target restoration are separate steps, with a frozen origin descriptor and independently identified empty destination. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. The synthetic example is not evidence of a production guarantee.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [F19.md](../../../docs/implementation/features/F19.md) · [F64.md](../../../docs/implementation/features/F64.md) · [F75.md](../../../docs/implementation/features/F75.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [archive_format_parity.contract.md](../../../tests/integration/archive_format_parity.contract.md).

**REQ-282F3EF6900E08FF8772-R193-01.** A restore demonstration MUST not turn matching archive bytes into permission to replace the origin or open a destination writer.

**TEST-282F3EF6900E08FF8772-R193-01 (NotRun; verifies REQ-282F3EF6900E08FF8772-R193-01).** Use synthetic origin root A with rows [7,9] and empty target B; observe B's approved fresh-writer receipt before claiming restored rows. Run a target swap to A and require zero origin writer calls by independent trace; source remains byte-identical. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified backup format, restore authority and target writer; no archive-derived activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Selected profile is archive-id1 on d1c-id1, never g1-v; use only existing backup_restore binary and one separately declared backup_restore integration target. Host composes existing exact native public providers and backup owner ports; report captured immutable coverage and read-only isolated target inspection separately. In this selected branch neither target adoption nor a fresh writer is requested. Rev193 broad writer-ready scenario remains held outside this narrow read-only profile. Accept no protected/AP1/native format substitution or implicit conversion. Existing binary graph in the root and owner manifest is unchanged. Select only its exact named design profile with defaults off; normal target has no testkit/encoding dev-only reachability (the archive host also receives no direct digest implementation). No actual Cargo, toolchain, source or execution evidence is asserted.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-testkit/Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [backup_restore.contract.md](../../../tests/integration/backup_restore.contract.md) · [96-d1c-h1-fixtures-and-qualification.md](../../../docs/implementation/96-d1c-h1-fixtures-and-qualification.md) · [backup.md](../../../docs/implementation/crates/backup.md).

**REQ-282F3EF6900E08FF8772-R194-01.** Archive-id1 host MUST never infer target writer readiness or import authority from structural coverage or read-only target inspection.

**TEST-282F3EF6900E08FF8772-R194-01 (NotRun; verifies REQ-282F3EF6900E08FF8772-R194-01).** NotRun: selected mode3 fixture begins F0/E0/H1, reserves ID2, commits creation, reserves ID3, then aborts. Choose second reservation cutoff; expect F/E of preceding commit, H3, reservation as last included record and later Abort absent. Independently inventory full original cut and allocation ledger, read-only target rows and source unchanged. Missing reserve-only entry or sealed required suffix refuses target publication. No writer-ready, adoption, signature or restored live state claim.

**Design handoff disposition:** D4 scoped documentary handoff for inherited archive-id1 host only; runtime NotRun.

**Remaining gate:** Broader roles remain outside this scoped D4: Writer restoration, AP1, protected import and adoption require independently approved scope. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion examples/backup_restore/src/main.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): archive-id1 host. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-282F3EF6900E08FF8772-R195-01.** Preserve the approved role boundary for archive-id1 host; do not use its documented handoff to widen the component or assert execution.

**TEST-282F3EF6900E08FF8772-R195-01 (NotRun; verifies REQ-282F3EF6900E08FF8772-R195-01).** RV195-APPROVAL-main.contract.md: verify this exact role against Rev194 scope membership archive-id1 host; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 238 — synthetic archive fixture implementation candidate

REQ-282F3EF6900E08FF8772-R238-01: The independently selected host fixture MUST invoke the existing named archive, WAL and transaction owners on synthetic bytes: the independent Doc67/80 B1 reserve-only cut (2,009 bytes; F0/E0/H2), then separate exact linked genesis B1 and H1 (909/1,308 bytes) under the same explicitly declared synthetic StoreID, original header and exact independently frozen digests. H1 physical selection MUST stop at the actual reservation ordinal4, preserve F1/E1/H3 and exclude later Abort from the selected result despite full sealed suffix verification. The example MUST reject missing allocation, wrong expected cut and corrupt required suffix; report structural inspection separately from destination materialization and writer readiness. No target provider open, actual publication, production source capture or restore/adoption is implied.

TEST-282F3EF6900E08FF8772-R238-01 (NotRun documentary obligation): Run the actual selected synthetic binary and independently compare B1 raw digest, exact H1 header/prefix/footer/full extent and selected allocation locator; check replay state and full original source bytes unchanged; require omitted member, truncated suffix and wrong H refusal. Verify output distinctly reports HELD read-only target materialization and no writer authority. Actual evidence separate, not full host qualification.

Earlier full host graph and destination evidence requirements remain controlling and separate.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.
