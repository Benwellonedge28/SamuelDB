---
document_id: "SDB-DOC-AC4CA99B08147EA72C05"
title: "Rust contract: crates/samueldb-core/src/version.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-core/src/version.rs"
contract_level: 4
design_path: "crates/samueldb-core/src/version.contract.md"
implementation_path: "crates/samueldb-core/src/version.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AC4CA99B08147EA72C05-813FFB0E44","REQ-AC4CA99B08147EA72C05-6D2BA34116","REQ-AC4CA99B08147EA72C05-R149-01","REQ-AC4CA99B08147EA72C05-R149-02","REQ-AC4CA99B08147EA72C05-R223-01"]
test_ids: ["TEST-AC4CA99B08147EA72C05-A2E94225D0","TEST-AC4CA99B08147EA72C05-8B424E012D","TEST-AC4CA99B08147EA72C05-A565AFE1CA","TEST-AC4CA99B08147EA72C05-R149-01","TEST-AC4CA99B08147EA72C05-R149-02","TEST-AC4CA99B08147EA72C05-R223-01"]
referenced_requirement_ids: ["F01","F04","F20","P099"]
prior_document_sha256: "b21d2ce65d8212639530f9330b228246923b6dcb68acfe0a5f24c64e592c596f"
source_revision: "Rev145"
coverage_status: "R149 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a6cc1e2ba7e783b0289999ad089d51073e466a8e19085449f44130b363793dc1"
paired_requirement_tests: [{"requirement":"REQ-AC4CA99B08147EA72C05-R149-01","test":"TEST-AC4CA99B08147EA72C05-R149-01","status":"NotRun"},{"requirement":"REQ-AC4CA99B08147EA72C05-R149-02","test":"TEST-AC4CA99B08147EA72C05-R149-02","status":"NotRun"},{"requirement":"REQ-AC4CA99B08147EA72C05-R223-01","test":"TEST-AC4CA99B08147EA72C05-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-core/src/version.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-core/src/version.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F04](../../../docs/implementation/features/F04.md), [F20](../../../docs/implementation/features/F20.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Requested and actually qualified capabilities/encodings → version intersection and effective support

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate mandatory and optional flags, verify scope/epochs before admitting operation

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported when required profile absent; no silent downgrade

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Unknown required flag refuses before state mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped database handles and truthful public outcomes (R080)

Keep package release, schema, format and negotiated capability editions separately typed; a newer package does not certify format readability or guarantee negotiation compatibility. Test same release with two different profile qualification bundles and a changed format edition with unchanged API release; neither can reuse the other’s admission evidence implicitly.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M04-010](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m04-010), [M05-051](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-051), [M05-053](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-053), [M05-054](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-054), [M56-013](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-013), [M56-023](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-023), [M57-028](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-028).

Bind independent logical edition, provider layout and persisted byte format before opening. A compiler upgrade with changed native struct layout cannot alter the on-disk meaning; version compatibility must be proven per registered read and write direction. Check identical fully qualified canonical fixture bytes across target/compiler tuples without claiming untested writer-profile portability.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ValidateCompatibilityTuple accepts separately identified API, on-disk format, qualified provider edition and requested read/write modes. Return evidence for only the known direction and profile; do not compare unrelated numeric version counters. Fixture read admission at exact prior format while write refuses due to absent parity; no byte rewrite or upgrade happens from a compatibility result.

## Paired interface R091 · M01

[Integration rule M01](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m01) · [Counterpart](../../../crates/samueldb-core/src/capability.contract.md).

M01 producer for core/src/capability: supply separately typed supported API, format, semantic and provider editions plus authorized compatibility directions. A newer application release does not provide future read/write authority just because numeric versions are ordered. Fixture one codec can inspect edition 1 and refuses writing edition 2 despite equal provider artifact name; evidence carries exact approved direction.

## Implementation acceptance R095-ROOT-05

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-05. Give a package build both known read-only format edition and the same numeric value for an unrelated schema version. A fully qualified request may inspect the matching format, but supplying schema ordinal as codec compatibility witness refuses. Change lock/target qualification under the same semantic edition; old runtime qualification is obsolete while the canonical value contract remains unchanged.

## End-to-end schedule R101-T01-1

[Implementation schedule T01](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t01) · [Step 2](../../../crates/samueldb-composition/src/profile/mod.contract.md#end-to-end-schedule-r101-t01-2) · [Step 3](../../../crates/samueldb-composition/src/builder.contract.md#end-to-end-schedule-r101-t01-3). Documentary acceptance only; not executed.

T01 · Step 1 of 3. Bind an explicit G1-V request and the control's exact qualified encoding version; no default capabilities are inferred. In the negative variant make a durability capability mandatory for that volatile request. Its absence refuses selection before any factory call. Record required and optional matches separately.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

In R101-T01 record the actual required/optional version sets and the selected intersection for the explicit G1-V request. Inspect independently whether the resolver rejects the added durability requirement before building an instance. Sign-off fails if selecting the same public version silently changes profile or drops an unsatisfied required flag; no durability calls may occur in either G1-V run.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Receive declared required/optional sets and exact source-supported versions from the API and profile negotiation owners. Resolve and hand composition only the version intersection for the unchanged named G1-V profile, preserving unsatisfied requirements as refusal rather than rewriting capability flags. No intersection or newly required durability stops construction before any provider call.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A version intersection satisfying all required constraints under the same explicit profile may be passed to composition. Empty intersection or unresolved required durability refuses, without factory calls or converting a requirement into optional absence. Drop private selection state and repeat only with a freshly selected compatible contract and independently qualified capabilities; public version equality is not proof.

## Master clause reconciliation R120 M39-037

[Pinned master clause M39-037](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2512-L2512) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-037). Reviewed-partial; design only, runtime NotRun.

Catalogue three separately scoped checks before open: supported mandatory format or profile requirements, the current negotiated view, and features that actually start. Comparing major/minor text alone cannot satisfy a mandatory flag or override an incompatible provider generation. Return exact refusal before any external service or writer is constructed.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V needs an exact version/capability intersection preserving all mandatory requirements. Later D1C versions must qualify provider generation and required persistence properties independently. Matching major/minor labels while dropping required durability or starting an unqualified service blocks release. Refuse that requested profile until a compatible exact tuple is independently established.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Core may carry typed version constraints, narrow capability evidence and typed error; storage format interpretation belongs to the admitted provider's owner. No direct dependency on concrete storage, codec or WAL to pretend core can rewrite a version. Required unknown flags stop open before effects; matching a display version is not enough proof.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

R135-CORE04: Select two release/build labels for the same admitted G1-V design and make an unsupported durable-version requirement on each. Independent compatibility worksheet must keep release label, profile qualification and any storage-format version distinct; a newer software label cannot certify durability. Record requested and effective identities and rejection before any disk-provider invocation.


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
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L1: Rust contract: crates/samueldb-core/src/version.rs | Review section |
| Observability | L61: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-AC4CA99B08147EA72C05-813FFB0E44 | 12 | requirement_group |
| REQ-AC4CA99B08147EA72C05-6D2BA34116 | 17 | requirement_group |
| TEST-AC4CA99B08147EA72C05-A2E94225D0 | 22 | evidence_group |
| TEST-AC4CA99B08147EA72C05-8B424E012D | 61 | evidence_group |
| TEST-AC4CA99B08147EA72C05-A565AFE1CA | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consumes separately typed API/release, requested profile/feature constraints, qualified registry/provider editions and applicable format/read/write compatibility evidence. Outputs admitted directional tuple or typed unsupported/refusal; representation of qualification, not migration/codec ownership.

Controlling and related design paths: [core.md](../../../docs/implementation/crates/core.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [349-r051-first-implementation-handoff.md](../../../docs/implementation/349-r051-first-implementation-handoff.md) · [capability.contract.md](capability.contract.md) · [database_descriptor.contract.md](database_descriptor.contract.md) · [format_version.contract.md](../../samueldb-encoding/src/format_version.contract.md).

### Normative behaviour and paired verification

**REQ-AC4CA99B08147EA72C05-R149-01.** MUST keep software release, API, profile qualification, schema/format and provider editions distinct. Required unknown or unqualified constraints fail before provider opens; a newer software release or parseable format cannot supply runtime or read/write compatibility evidence. G1-V has no persistent format admission.

**TEST-AC4CA99B08147EA72C05-R149-01 (NotRun; verifies REQ-AC4CA99B08147EA72C05-R149-01).** Request native durability with newer release label against otherwise eligible G1-V, then older label same G1-V. Both fail durability before any disk hook. Change API release with same qualified volatile provider; admission depends on actual version evidence, not monotonic label comparison.

**REQ-AC4CA99B08147EA72C05-R149-02.** MUST use explicit directional compatibility (e.g. readable prior format cannot automatically write it, current carrier cannot silently downgrade required semantics) and refuse absent required mapping or mixed stale evidence. Negotiating version cannot rewrite data or activate migration; optional absence is explicit.

**TEST-AC4CA99B08147EA72C05-R149-02 (NotRun; verifies REQ-AC4CA99B08147EA72C05-R149-02).** Later durable-profile conditional fixture: approved prior-format read proof exists but write proof absent. Request read-only accepted under eligible current profile; write-required refuses, zero rewrites or writer allocations. Unknown format/required feature gives unsupported; matching package label does not change it. G1-V same test requests persistent format and refuses.

### Applicability and open decisions

Format interpretation remains with qualified provider/encoding; registry approves versions. Core carries constraints, no direct storage/codec/WAL dependencies, no format ID allocation.

**Open before D4:** Actual version tuples, directional table, migration approval evidence and supported targets need profile qualification. No new versions or persistent data migration are admitted.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Rev223 — selected D1C-ID1 Core owner seam

**REQ-AC4CA99B08147EA72C05-R223-01.** DurableVersion is inert declaration requiring exact mode3, capability mask 7 and reservation bit. No numeric mode coercion or fallback; no physical format qualification from version fields.

**TEST-AC4CA99B08147EA72C05-R223-01 (verifies REQ-AC4CA99B08147EA72C05-R223-01).** Mode2 synthetic request refusal before provider initialize; exact mode3 still requires owner proof. Exact local execution evidence separate; full provider, release and production qualification remain NotRun.
