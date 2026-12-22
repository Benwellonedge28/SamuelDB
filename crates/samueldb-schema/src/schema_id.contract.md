---
document_id: "SDB-DOC-3C4EC3BDAD80FEBC0B5E"
title: "Rust contract: crates/samueldb-schema/src/schema_id.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 158
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-schema/src/schema_id.rs"
contract_level: 4
design_path: "crates/samueldb-schema/src/schema_id.contract.md"
implementation_path: "crates/samueldb-schema/src/schema_id.rs"
parent_contract: "docs/implementation/crates/schema.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3C4EC3BDAD80FEBC0B5E-813FFB0E44","REQ-3C4EC3BDAD80FEBC0B5E-6D2BA34116","REQ-3C4EC3BDAD80FEBC0B5E-R149-01","REQ-3C4EC3BDAD80FEBC0B5E-R149-02"]
test_ids: ["TEST-3C4EC3BDAD80FEBC0B5E-A2E94225D0","TEST-3C4EC3BDAD80FEBC0B5E-E3641F06A0","TEST-3C4EC3BDAD80FEBC0B5E-3C46EDE415","TEST-3C4EC3BDAD80FEBC0B5E-R149-01","TEST-3C4EC3BDAD80FEBC0B5E-R149-02"]
referenced_requirement_ids: ["F14","F15","F36"]
prior_document_sha256: "05a4bc1a7192539cdb955c8a30309731b3b83fc5a4a77da0eba2e302fd050bb5"
source_revision: "Rev145"
coverage_status: "R158 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "957b8accb1121663ce7244f5a67ac4cce1a3bd48e2dd8284b83afae446a96c47"
paired_requirement_tests: [{"requirement":"REQ-3C4EC3BDAD80FEBC0B5E-R149-01","test":"TEST-3C4EC3BDAD80FEBC0B5E-R149-01","status":"NotRun"},{"requirement":"REQ-3C4EC3BDAD80FEBC0B5E-R149-02","test":"TEST-3C4EC3BDAD80FEBC0B5E-R149-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-schema/src/schema_id.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-schema/src/schema_id.rs` · **Owner:** [schema authority](../../../docs/implementation/crates/schema.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F15](../../../docs/implementation/features/F15.md), [F36](../../../docs/implementation/features/F36.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed raw identity plus authority scope → stable scoped identifier or lookup

This file operates inside the schema boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate domain/length/canonical encoding and keep store incarnation separate; never derive authority from external name

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidIdentity, ScopedNotFound or Denied

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Same raw bytes from wrong namespace cannot validate as target ID
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Pinned catalog and schema compatibility (R080)

Keep SchemaID scoped and distinct from SchemaVersion and ObjectID. A matching byte representation under a different incarnation does not resolve. Updating a stale handle's display name does not rebind it.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ScopedSchemaRef and canonical identifier; output qualified stable SchemaID without data rights. Verify typed domain and scene/tenant scope before resolution, distinguish invalid representation from opaque denied lookup, and release provisional catalog access. Fixture: equal raw ID in different scopes cannot substitute; display name may be renamed without changing stable ID.

## Paired interface R093 · Q10

[Integration rule Q10](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q10) · [Counterpart](../../../crates/samueldb-schema/src/schema.contract.md).

Q10 producer for schema descriptor access. Return typed scoped schema identity after exact tag/namespace validation, with admitted source incarnation distinct from display labels. Fixture: stable approved ID maps within original scope; equal raw IDs under different store cannot share descriptor authorization.

## Implementation acceptance R095-QUERY-05

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B05 identical bytes are not same scope. Load admitted synthetic schema IDs with same local bytes in two separately provisioned scopes, and verify exact lookup returns its corresponding descriptor only within its own certificate. Reuse A's identity witness against B despite approved structural bytes; reject before catalog call. Preserve distinct typed scope in internal witness and dispose qualified preflight state.

## End-to-end schedule R102-N01-3

[Implementation schedule N01](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n01) · [Step 1](../../../crates/samueldb-catalog/src/namespace.contract.md#end-to-end-schedule-r102-n01-1) · [Step 2](../../../crates/samueldb-catalog/src/metadata.contract.md#end-to-end-schedule-r102-n01-2). Documentary acceptance only; not executed.

N01 role 3/3 · Recheck immutable S/O identity binding before attaching schema use to a snapshot. Under the successful rename resolve S via authorized invoices while pinned prior metadata can resolve orders; name reuse by a different ObjectID or scope cannot retarget older S. If catalog proof loses its CAS/scope, release candidate binding without manufacturing new SchemaID, history or publication.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Measure exact typed schema identity S/logical object O, authorized snapshot basis and pre/post metadata rename names separately. Independent pinned reference resolves prior orders and authorized new invoices to stable S/O, not names as durable identity or alternate scope authority. Reused name by different object/tenant accepted under old witness blocks signoff, even if descriptor displays equal fields.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Within allowed core/types/error boundaries validate typed canonical schema ID and outer owner scope supplied by caller. Construct identity witness privately, pass to owning schema binding only once domain and provenance agree, and attach no read/write/activation privilege. Incompatible tenant, stale incarnation or noncanonical tag refuses without calling catalog or matching fallback by human-readable name.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Only authorized typed SchemaID with canonical tag and same admitted incarnation/tenant supports identity binding; equal raw bytes in another tenant or unknown domain tag denies lookup. Drop provisional resolution state, no descriptor disclosure or authority inherited from matching spelling. Retry with genuine matching scoped ID or new independently authorized namespace resolution, never cross-incarnation alias guessing.

## Master clause reconciliation R120 M39-120

[Pinned master clause M39-120](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2619-L2619) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-120). Reviewed-partial; design only, runtime NotRun.

At schema lookup resolve role-qualified namespace context before attaching typed SchemaID to a catalog-facing request; keep display names separate from immutable identity. A namespace rename or alias offered at a newer catalog root cannot rewrite what a prior pinned schema handle proves. Missing scope/namespace association refuses without revealing other namespaces or granting cross-model aliases.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Required G1-V subset keeps scoped immutable schema roles independent from name display or raw forged IDs. Release blocker is measured LV2/LV8 scope isolation: stable valid schema binding in declared instance, stale old handle rejected after fresh reopen and no forbidden data access. General migration, descriptor export and cross-store identity require separate qualification; unavailable exact identity refuses before lookup.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Build exact scoped SchemaID under allowed core/types/error domain role and source scope evidence supplied by authorized caller, not by calling catalog or inferring from storage paths. Owning catalog resolves stable ID at bound epoch; schema cannot mint read/catalog access. Unqualified duplicate bytes across tenants, stale incarnation or caller-forged tag refuses instead of presentation-name fallback.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Measure typed role, stable logical schema/object association and declared read incarnation when opening local G1-V descriptor. A directly tested foreign-invocation or stale same-payload handle must refuse without a substituted stable reference. Independent fixture maps initial IDs to their exact authority scopes and forbids raw token manufacture. Keep observer-approved identity traces; generalized namespace movement or historical schema activation remain outside result.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L1: Rust contract: crates/samueldb-schema/src/schema_id.rs | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L27: Pinned catalog and schema compatibility (R080) | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3C4EC3BDAD80FEBC0B5E-813FFB0E44 | 12 | requirement_group |
| REQ-3C4EC3BDAD80FEBC0B5E-6D2BA34116 | 17 | requirement_group |
| TEST-3C4EC3BDAD80FEBC0B5E-A2E94225D0 | 22 | evidence_group |
| TEST-3C4EC3BDAD80FEBC0B5E-E3641F06A0 | 55 | evidence_group |
| TEST-3C4EC3BDAD80FEBC0B5E-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Validate typed SchemaID evidence from an authorized caller against its admitted store incarnation, tenant and identifier domain; yield a qualified immutable reference for owner-supplied descriptor evidence only. Catalog provides logical lookup; SchemaID is distinct from schema version, ObjectID and display name.

Controlling and related design paths: [schema.md](../../../docs/implementation/crates/schema.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [schema_version.contract.md](schema_version.contract.md) · [identity.contract.md](../../samueldb-core/src/identity.contract.md) · [catalog.md](../../../docs/implementation/crates/catalog.md).

### Normative behaviour and paired verification

**REQ-3C4EC3BDAD80FEBC0B5E-R149-01.** MUST reject mismatched identifier role, tenant or store incarnation before resolving a descriptor, even when raw bytes/spelling are identical. Treat identity syntax separately from scope authorization; the latter fails without disclosing whether the target exists. No forging an ID from raw storage offset, UUID text or name.

**TEST-3C4EC3BDAD80FEBC0B5E-R149-01 (NotRun; verifies REQ-3C4EC3BDAD80FEBC0B5E-R149-01).** NotRun: synthetic scoped SchemaID raw payload 0x...0042 belongs to store A tenant X. Submit same raw payload tagged ObjectID, same role under tenant Y, and same tenant under incarnation B; each refuses, no descriptor bytes disclosed or name fallback. A separately authorized reference to A/X with valid role may be checked only against supplied evidence.

**REQ-3C4EC3BDAD80FEBC0B5E-R149-02.** MUST preserve admitted stable ID across separately qualified rename where identity continuity is proven; equal version, string or byte pattern from another schema cannot confer continuity. Validation yields no namespace access or mutation approval, and drops provisional lookup state on failure.

**TEST-3C4EC3BDAD80FEBC0B5E-R149-02 (NotRun; verifies REQ-3C4EC3BDAD80FEBC0B5E-R149-02).** NotRun: rename old display name Orders to Orders2026 under separately qualified later owner witness for the same SchemaID; checked identity remains same. Drop and recreate same display name with new SchemaID; old scoped reference cannot bind to replacement. G1-V caller asking rename is unsupported regardless of identity syntax.

### Applicability and open decisions

Schema owns scoped identification checks, not ID generation, catalog lookup/publication, authorization issuance or canonical storage IDs. No extra wire representation introduced.

**Open before D4:** Exact role-tagged opaque handle representation, current scope proof carrier and redacted typed refusal remain open for implementation/owner tests.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

### First-profile schema identity applicability
Interpret the earlier R124 required stable schema binding and R149 scope checks according to the approved R156 schema contract: the initial G1-V immutable layout is proven by the catalog-issued typed parent ObjectID and coherent catalog descriptor/creation witness, not a separately issued SchemaID. This selected source module may perform typed identity/scope-role validation for that witness; no independent SchemaID mint, root lookup, public SchemaID authority token or ObjectID-to-SchemaID alias is required or permitted. Failing supplied owner scope or role refuses before descriptor access; do not infer authority from raw identity bytes. The existing standalone SchemaID R149-01/02 fixtures apply to separately qualified lineage modes and remain negative controls against bypass, not a requirement to issue one in G1-V. Scope and old/new descriptor behavior remain covered by schema R156, catalog LV2/LV8, and the existing core permit controls.

Controlling design references: [schema.contract.md](schema.contract.md) · [schema_version.contract.md](schema_version.contract.md) · [object_id.contract.md](../../samueldb-catalog/src/object_id.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.
