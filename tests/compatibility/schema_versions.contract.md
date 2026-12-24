---
document_id: "SDB-DOC-8B8D71C14540A5E61176"
title: "Rust contract: tests/compatibility/schema_versions.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "tests/compatibility/schema_versions.rs"
contract_level: 5
design_path: "tests/compatibility/schema_versions.contract.md"
implementation_path: "tests/compatibility/schema_versions.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8B8D71C14540A5E61176-813FFB0E44","REQ-8B8D71C14540A5E61176-6D2BA34116","REQ-8B8D71C14540A5E61176-R149-01","REQ-8B8D71C14540A5E61176-R149-02","REQ-8B8D71C14540A5E61176-R193-01","REQ-8B8D71C14540A5E61176-R195-01","REQ-8B8D71C14540A5E61176-R196-01"]
test_ids: ["TEST-8B8D71C14540A5E61176-A2E94225D0","TEST-8B8D71C14540A5E61176-8B424E012D","TEST-8B8D71C14540A5E61176-988B5DEC8E","TEST-8B8D71C14540A5E61176-R149-01","TEST-8B8D71C14540A5E61176-R149-02","TEST-8B8D71C14540A5E61176-R193-01","TEST-8B8D71C14540A5E61176-R195-01","TEST-8B8D71C14540A5E61176-R196-01"]
referenced_requirement_ids: ["F14","F27","F56","P099"]
prior_document_sha256: "84dba4b2db93064e672a13f6149078466ff679fa7d901bf740fbc0fa4d873be7"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dd7e7fda8dc8bfca0a0c9bef2fba09bbdfcb45f88f25df25ce1493964d147bd9"
paired_requirement_tests: [{"requirement":"REQ-8B8D71C14540A5E61176-R149-01","test":"TEST-8B8D71C14540A5E61176-R149-01","status":"NotRun"},{"requirement":"REQ-8B8D71C14540A5E61176-R149-02","test":"TEST-8B8D71C14540A5E61176-R149-02","status":"NotRun"},{"requirement":"REQ-8B8D71C14540A5E61176-R193-01","test":"TEST-8B8D71C14540A5E61176-R193-01","status":"NotRun"},{"requirement":"REQ-8B8D71C14540A5E61176-R195-01","test":"TEST-8B8D71C14540A5E61176-R195-01","status":"NotRun"},{"requirement":"REQ-8B8D71C14540A5E61176-R196-01","test":"TEST-8B8D71C14540A5E61176-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified catalog evolution and exact schema version/compatibility registry."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"P0 evolution, migration and collation registry"}
approved_design_scopes: ["VERIFY-EMBEDDED-g1-v: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/compatibility/schema_versions.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/compatibility/schema_versions.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../docs/implementation/features/F14.md), [F27](../../docs/implementation/features/F27.md), [F56](../../docs/implementation/features/F56.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Old schema and catalog evolution fixture: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Rename preserves identity, stale expected epoch refuses, checked incompatible collation prevents false read equality.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped compatibility and fault schedules (R082)

Register field F under name n and pin E. Rename to m at E+1; assert unchanged field identity, E still interprets n, and new access uses admitted alias lifecycle. Create an independent field resembling the old name; an old prepared binding must not resolve to the replacement identity.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M32-012](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m32-012), [M36-011](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m36-011).

Keep schema planner output inert and catalog-generation-bound. In two-step model, approve mapping S1→S2 and then advance catalog to S3 before the transaction authority checks preconditions. The stale mapping is not published, while a pinned S1 read still interprets stable field IDs under its original descriptor. Schema cannot fabricate a commit receipt.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Use D1C V3 with its primary identity and D1C-N02 variant naming absent field. Validate structural acceptance fixture independently, then prove semantic schema rejection before ordinary ready or request binding; no inferred primary. Emit byte/semantic decision stages separately and never use fixture framing validity as a catalog qualification.

## Paired interface R090 · E02

[Integration rule E02](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e02) · [Counterpart](../../fuzz/fuzz_targets/schema_parse.contract.md).

E02 authority half paired with schema_parse: normalized proposal preserves fields 0x21,0x22 and primary ID 0x21 while changing names. Apply only against exact expected catalog epoch, then an old authorized snapshot still binds old display mapping. With same names and valid structure but stale expected epoch, no publication; referent 0x23 cannot be inferred by display name. Emit parse, candidate mapping, decision and observed cut separately.

## Implementation acceptance R095-TESTS-06

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B06 setup: fields stable IDs A/B, bind active plan to A at epoch G7 and stage rename display a→z before G8. At publish gate inject current authorization withdrawal; no G8 rename or field replacement. Reauthorize separately and qualify amended plan against unchanged predecessor. Emit before/after field IDs and old-reader mapping, then release draft-owned descriptor references.

## End-to-end schedule R099-V07-2

[Implementation schedule V07](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v07) · [Step 1](../../fuzz/fuzz_targets/schema_parse.contract.md#end-to-end-schedule-r099-v07-1) · [Step 3](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#end-to-end-schedule-r099-v07-3). Documentary acceptance only; not executed.

V07 fault hook: stage valid rename of A at catalog G7, then publish competing generation G8 before stale plan approval attempts commit. Matched names cannot authorize the G7 expected-epoch transition; release stale draft and preserve current descriptor. Positive rebind explicitly authorized version then verify expected lineage and old pin semantics.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R099-V07-2 bind source/target schema and adapter fingerprints plus current authority epoch transcript. Compare independently pinned old A, current G8 field identity and refused G7 patch after actual G8 publication; final catalog must not silently apply stale rename. Without verified competing-publication and expected-epoch checks mark Incomplete rather than an inferred no-op.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build after samueldb-schema/src/schema_version.rs and samueldb-schema/src/evolution.rs produce immutable identity/version evidence, and samueldb-catalog/src/metadata.rs can provide coherent epoch attribution. Load old and current mapping/rename fixtures before running pinned old and fresh read cases; editor/migration and codec compatibility reviewers consume separate typed epoch snapshots. Missing actual catalog-generation switch or old-view witness blocks the compatibility claim rather than changing schema authority.

## Failure decisions R113

[Effect, cleanup and retry rules](../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R099-V07-2: stale G7 rename against committed G8 should refuse while current descriptor stays intact. Reached generation-crossing publish or unstable field identity is Fail, whereas unobserved competing commit/CAS makes case Incomplete. Preserve old pin and synthetic descriptor/version transcript; rerun re-created isolated G7→G8 schedule, not an accidental retry on already migrated fixture.

## Master clause reconciliation R120 M49-009

[Pinned master clause M49-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2967-L2967) · [Reconciliation register](../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m49-009). Reviewed-partial; design only, runtime NotRun.

CI compatibility row covers explicitly declared old/new schema-reader and writer pairs using same-target stable field identities, permitted old snapshot interpretation and required unknown-feature refusal. A skipped unsupported pair remains reported and never converted to passing; independent incompatible fixture retains display names but swaps stable field IDs. Check expected accept/refuse and zero source writes in read-only compatibility control.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Base G1-V immutable catalog behavior differs from later exact migration, version-aware reads and qualified compatibility. Schema/catalog owners must corroborate stable identities, old-cut semantics and expected epoch at proposed change. Missing migration owner or compatibility proof refuses version transition, not reassigning ID from label. Requalify affected reader/writer pairs for changed comparator, type or schema profile; do not widen pilot.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Observe schema and migration versioning via samueldb-schema/src/schema_version.rs and actual catalog generation in samueldb-catalog/src/metadata.rs, under separately authorized typed operation. Harness cannot patch old/new catalog to force parity or substitute name match for stable ID. Missing expected-epoch/predecessor witness yields Incomplete and no migration qualification, while reached stale request must refuse without state advance.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP08 schema epoch worksheet: start stable identity F with old display name n at G7, activate authorized rename m at G8, retain historical pin and introduce separately scoped newer field resembling n. Independently assert old binding still F under exact old evidence, new authorized binding uses only admitted identities, and stale G7 patch cannot alter G8. Retain schema digests, CAS outcome and evidence proving old pin actually used. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L1: Rust contract: tests/compatibility/schema_versions.rs | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L71: literal candidate | Review context |
| Compatibility | L1: Rust contract: tests/compatibility/schema_versions.rs | Review section |
| Observability | L61: Implementation sign-off evidence R104 | Review section |
| Testing | L1: Rust contract: tests/compatibility/schema_versions.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8B8D71C14540A5E61176-813FFB0E44 | 12 | requirement_group |
| REQ-8B8D71C14540A5E61176-6D2BA34116 | 17 | requirement_group |
| TEST-8B8D71C14540A5E61176-A2E94225D0 | 22 | evidence_group |
| TEST-8B8D71C14540A5E61176-8B424E012D | 61 | evidence_group |
| TEST-8B8D71C14540A5E61176-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Independent compatibility fixture supplies old/new immutable descriptors, stable object/field IDs, exact typed comparator obligations and authorized profile. It records directional readability/writability/evolution evidence, not a new catalog epoch or migration authority.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../docs/implementation/71-d1c-catalog-records.md) · [02-core-api-identities.md](../../docs/implementation/02-core-api-identities.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [compatibility.contract.md](../../crates/samueldb-schema/src/compatibility.contract.md) · [evolution.contract.md](../../crates/samueldb-schema/src/evolution.contract.md) · [version.contract.md](../../crates/samueldb-catalog/src/version.contract.md).

### Normative behaviour and paired verification

**REQ-8B8D71C14540A5E61176-R149-01.** MUST exercise compatibility in both directions under explicit qualified edition and preserve stable identity independently from display-name change. G1-V/D1C minimal immutable descriptors cannot perform online rename/evolution; later profiled evolution must publish through owner and preserve pinned old snapshots.

**TEST-8B8D71C14540A5E61176-R149-01 (NotRun; verifies REQ-8B8D71C14540A5E61176-R149-01).** In G1-V attempt rename or add-column on existing object: unsupported, epoch unchanged. In separately qualified evolution fixture, rename field name x→y under same field ID, prove old snapshot resolves x and successor y with same ID; colliding name rejected, no display-name merge.

**REQ-8B8D71C14540A5E61176-R149-02.** MUST reject stale expected epoch, incompatible exact key comparator/collation, incompatible required type/nullability/arity and unproved reverse compatibility. A decode/shape match cannot certify semantics or mutation permission.

**TEST-8B8D71C14540A5E61176-R149-02 (NotRun; verifies REQ-8B8D71C14540A5E61176-R149-02).** Propose descriptor v2 reading v1 with explicit compatibility proof, then attempt unapproved v2 writer into v1 and exact UTF-8 comparator→casefold change for keys A/a. Reject both required changes; preserve prior descriptor and data. Capture disposition by direction and old/new catalog bytes separately in qualified durable case.

### Applicability and open decisions

Schema owns proposal/compatibility; Catalog owns authoritative object identity and versions; transaction owner publishes. Testkit does not run unauthorized migrations.

**Open before D4:** Exact supported future evolution modes and migration/replay compatibility must be approved independently. No runtime tests executed.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

Snapshot logical object and field IDs separately from names and compare across schema epoch changes. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F14.md](../../docs/implementation/features/F14.md) · [F27.md](../../docs/implementation/features/F27.md) · [F56.md](../../docs/implementation/features/F56.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [416-r085-first-implementation-handoff.md](../../docs/implementation/416-r085-first-implementation-handoff.md).

**REQ-8B8D71C14540A5E61176-R193-01.** A rename MUST preserve logical IDs, and stale epoch may not be accepted as current.

**TEST-8B8D71C14540A5E61176-R193-01 (NotRun; verifies REQ-8B8D71C14540A5E61176-R193-01).** At epoch 7 field id 2 name x; rename to y in epoch 8. Expected ID 2 unchanged; stale epoch 7 mutation refuses without new revision. Unknown collation semantics cannot silently compare old and new. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified catalog evolution and exact schema version/compatibility registry..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Only immutable first-profile schema compatibility; no catalogue ALTER/evolution. Bind object and field IDs, selected descriptor and original epoch; owner structural equality and scope match distinct from new-publication authority. Test expected field list independently. New explicit verification target proposal in existing samueldb-example-embedded manifest: target schema_versions, exact relative path ../../tests/compatibility/schema_versions.rs, existing selector g1-v defaults off; use only exact corresponding host normal and test graph from current root/host records (dev testkit and encoding, zero build, no extra owner edges), explicit selected test name; unrelated automatic discovery and mixed profiles excluded. Test invokes public owner and separately frozen oracle; no private-state access. Root/host manifest amendment for this exact target must be explicitly approved.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [compatibility.contract.md](../../crates/samueldb-schema/src/compatibility.contract.md) · [catalog.contract.md](../../crates/samueldb-catalog/src/catalog.contract.md).

**REQ-8B8D71C14540A5E61176-R195-01.** Exact same immutable descriptor and epoch MUST permit qualified row validation; altered descriptor/nullability or foreign identity shall not become compatible because field labels match.

**TEST-8B8D71C14540A5E61176-R195-01 (NotRun; verifies REQ-8B8D71C14540A5E61176-R195-01).** NotRun: create items id2 with field id1 Integer PK and id2 nullable Decimal; validate (7,Null) under current descriptor. Compare original descriptor with separate same-label field id3 or nonnullable second field; no identical-descriptor proof, no mutation from rejected candidate. ALTER ADD field remains Unsupported without evolution. Capture exact owner identity, field layout and no new epoch.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** P0 evolution, migration and collation registry.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion tests/compatibility/schema_versions.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): VERIFY-EMBEDDED-g1-v. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8B8D71C14540A5E61176-R196-01.** Preserve exact approved role tests/compatibility/schema_versions.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-8B8D71C14540A5E61176-R196-01 (NotRun; verifies REQ-8B8D71C14540A5E61176-R196-01).** RV196-APPROVAL: compare exact tests/compatibility/schema_versions.contract.md membership and scope VERIFY-EMBEDDED-g1-v with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Actual integrated G1-V acceptance source

The registered explicit host test invokes actual Core, Registry, Security, Model, Types, Schema, Transaction and volatile Memory owners: create relation at F1/E1 with exact Integer primary and nullable Decimal, original (7, Null) row at F2/E1, compare exact layout against same-identity different field ID and narrowed nullability, refuse malformed current-row write and unsupported ALTER, abort without mutation, then read original F2 value. Actual test and strict compiler/Clippy evidence in separate register. This is selected immutable fixture evidence, not schema evolution, production or hosted qualification.
