---
document_id: "SDB-DOC-FFC44010DD2A7590A2C4"
title: "Rust contract: crates/samueldb-schema/src/compatibility.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 149
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-schema/src/compatibility.rs"
contract_level: 4
design_path: "crates/samueldb-schema/src/compatibility.contract.md"
implementation_path: "crates/samueldb-schema/src/compatibility.rs"
parent_contract: "docs/implementation/crates/schema.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-FFC44010DD2A7590A2C4-813FFB0E44","REQ-FFC44010DD2A7590A2C4-6D2BA34116","REQ-FFC44010DD2A7590A2C4-R149-01","REQ-FFC44010DD2A7590A2C4-R149-02"]
test_ids: ["TEST-FFC44010DD2A7590A2C4-A2E94225D0","TEST-FFC44010DD2A7590A2C4-FEAEA5B23F","TEST-FFC44010DD2A7590A2C4-765BC025D7","TEST-FFC44010DD2A7590A2C4-R149-01","TEST-FFC44010DD2A7590A2C4-R149-02"]
referenced_requirement_ids: ["F14","F15","F36"]
prior_document_sha256: "d10a7d016a03e419559027925387f097dc0d671a7776741eb9019d9d0d59a4d2"
source_revision: "Rev145"
coverage_status: "R149 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "889041fd3dd289f9cb6a324f0d3555222bbb990fc00582738b04ef366db36ad8"
paired_requirement_tests: [{"requirement":"REQ-FFC44010DD2A7590A2C4-R149-01","test":"TEST-FFC44010DD2A7590A2C4-R149-01","status":"NotRun"},{"requirement":"REQ-FFC44010DD2A7590A2C4-R149-02","test":"TEST-FFC44010DD2A7590A2C4-R149-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-schema/src/compatibility.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-schema/src/compatibility.rs` · **Owner:** [schema authority](../../../docs/implementation/crates/schema.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F15](../../../docs/implementation/features/F15.md), [F36](../../../docs/implementation/features/F36.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Requested and actually qualified capabilities/encodings → version intersection and effective support

This file operates inside the schema boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

## Pinned catalog and schema compatibility (R080)

Check old-reader/new-data and new-reader/old-data separately under frozen projection, comparator and missing-value semantics. Nullable addition can allow an unchanged stable-ID projection while refusing strict full-record decode; byte decodability is not general compatibility.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input Profile, PinnedSchema and CandidateOperation; output exact admissible operation or explicit Unsupported. Match immutable schema semantics first; D1C/G1-V do not admit descriptor ALTER or DROP merely because a wider migration profile exists. Release temporary resolution state before refusal, do not delegate to generic migration automatically. Fixture: CreateRelation with initial immutable layout passes; same object ALTER ADD field refuses first profile.

## Paired interface R089 · Q05

[Integration rule Q05](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q05) · [Counterpart](../../../crates/samueldb-catalog/src/dependency.contract.md).

Q05 · Consumer of catalog/dependency. Check supplied closure belongs to same pinned schema object and mode before compatibility comparison. An unchanged output shape does not neutralize a changed CHECK or comparison revision; no implicit migration or activation. Fixture: unchanged dependency closure permits a compatible physical improvement, but replaced write default or missing required dependency refuses prior prepared eligibility.

## Implementation acceptance R095-QUERY-07

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B07 unchanged descriptor is not qualified evolution. Admit synthetic D1C replay/read using original matching schema. Submit an ALTER ADD nullable same-type column as control: ordinary full-row semantics still refuse unqualified evolution with no writer/cutover effect. Record qualified mandatory mode and absence of activation; a wider optional migration parser cannot override D1C.

## End-to-end schedule R100-Q03-2

[Implementation schedule Q03](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q03) · [Step 1](../../../crates/samueldb-catalog/src/dependency.contract.md#end-to-end-schedule-r100-q03-1) · [Step 3](../../../crates/samueldb-query/src/language/sql/validation.contract.md#end-to-end-schedule-r100-q03-3). Documentary acceptance only; not executed.

Q03 role 2. Compare same captured shape/role/context and independent allowable physical change; matching c1 permits continued bind, changed semantic CHECK or c2 refuses irrespective of display shape. Release provisional validation leases on mismatch; compatibility returns typed decision, not an activation, migration or new write schema.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Observe exact source/target descriptor and ordered semantic dependency IDs, comparison revision, requested capability and unchanged catalog decision count. Independent oracle checks stable ID/role/revision correspondence for physical-only change versus same-shaped semantic CHECK or comparator replacement. Reusing accepted compatibility after semantic change or activating unsupported D1C evolution on probe success blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build compatibility as scoped classification on caller-bound schema versions, role identities and allowed exact semantics from core/types, not a negotiation/session manager. Return a proposal or typed refusal before any visible metadata change, with effect qualification owned by catalog/transaction. Similar names or shape alone cannot excuse missing comparator/constraint proof; schema must not query providers or auto-transition to wider migration mode.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Unchanged stable dependency closure with an acknowledged physical-only improvement can admit prior bound semantics. Same projected shape with a changed comparator/default/CHECK yields incompatibility before query/effect dispatch; discard compatibility scratch and retain original catalog. Retry by explicit rebind under new qualified profile or retain independently valid original read, never coerce old semantic plan into replacement.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/217-p033-document-schema-evolution.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Treat additive compatible layout as a version-bound relation with documented absence/default mapping, not inherent permission to reinterpret kept legacy documents. Compare required stable role/type and constraints on both sides at a frozen contract, then return compatibility evidence to owner. Unqualified exact transform, incompatible Null/Missing semantics or unknown required closure prevents silent reader fallback and leaves original version unchanged.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V typed admission needs exact descriptor/type agreement; generalized schema compatibility transitions are later scoped. Require coherent same-instance descriptor/type witness and invalid incompatible schema/no data access controls. If optional compatibility/upgrade proof unavailable, reject unsupported transition and keep existing metadata; no implicit field coercion, rewrite or published new schema based on visible shape similarity.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use caller-supplied source/target versioned descriptors and exact semantic-role evidence through schema's permitted core/types/error interfaces. Compatibility classification is a pure witness, not an activation; catalog/transaction owns actual state changes. No direct provider or frontend dependency to reinterpret ambiguous type difference, and stale semantic proof blocks rather than coerce or upgrade by visible shape.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Pin old descriptor with semantic CHECK revision c1; compare same-shape descriptor and physically equivalent strategy versus same display fields but changed c2. Independent exact dependency comparison permits only unchanged semantics; documented rollback/migration is not triggered by mere incompatibility. Retain typed classifier result, expected cut/scope and zero write/activation effects on either pure compatibility probe.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-006

**Descriptor alter not needed for size.**

- **Input and exact expected result:** Under immutable G1-V typed Integer field, 2^64−1 and 2^64+1 belong to same admitted type despite magnitude crossing one machine word. Their exact difference is 2 and neither requires changing schema to a wider declared host type
- **Scope, failure and reviewer evidence:** If one value exceeds admitted resource or canonical frame bound, refuse value rather than change descriptor or truncate. Keep field ID/descriptor, exact representable results and resource decision separate; no implicit migration.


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
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L1: Rust contract: crates/samueldb-schema/src/compatibility.rs | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L106: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L1: Rust contract: crates/samueldb-schema/src/compatibility.rs | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-FFC44010DD2A7590A2C4-813FFB0E44 | 12 | requirement_group |
| REQ-FFC44010DD2A7590A2C4-6D2BA34116 | 17 | requirement_group |
| TEST-FFC44010DD2A7590A2C4-A2E94225D0 | 22 | evidence_group |
| TEST-FFC44010DD2A7590A2C4-FEAEA5B23F | 55 | evidence_group |
| TEST-FFC44010DD2A7590A2C4-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Classify directional source/target descriptor and consumer compatibility using scoped stable IDs, semantic versions, comparator/null/default/rule dependencies, profile and requested operation. Return exact qualified support/obligations or refusal; not activation, migration execution or generic wire negotiation.

Controlling and related design paths: [schema.md](../../../docs/implementation/crates/schema.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [329-r049-schema-and-interchange-contract.md](../../../docs/implementation/329-r049-schema-and-interchange-contract.md) · [260-p060-sdl-schema-migration-dsl.md](../../../docs/implementation/260-p060-sdl-schema-migration-dsl.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [evolution.contract.md](evolution.contract.md) · [schema_version.contract.md](schema_version.contract.md) · [type_version.contract.md](../../samueldb-types/src/type_version.contract.md) · [compatibility.contract.md](../../samueldb-encoding/src/compatibility.contract.md).

### Normative behaviour and paired verification

**REQ-FFC44010DD2A7590A2C4-R149-01.** MUST compare old-reader/new-data and new-reader/old-data separately with pinned source/target IDs, role and exact semantic dependency closure. Equal visible projection or decodable byte shape does not prove compatibility when comparator, default, CHECK, nullable role, field identity or dependency changed.

**TEST-FFC44010DD2A7590A2C4-R149-01 (NotRun; verifies REQ-FFC44010DD2A7590A2C4-R149-01).** NotRun: separate qualified evolution profile old field ID 77 Text bytes comparator c1 and target same label/type but comparator c2. An unchanged stable-ID projection with frozen same comparator and a physical-only storage improvement may qualify; target c2 refuses old ordering proof even if identical encoded rows. Check both directions independently and observe zero mutation.

**REQ-FFC44010DD2A7590A2C4-R149-02.** MUST preserve name-based and stable-ID consumer obligations under R049; an authorized alias requires the exact prior target identity and compatible shape, not just spelling. Refuse unknown required capability or missing explicit conversion; compatibility witness does not enable immutable G1-V/D1C ALTER/DROP.

**TEST-FFC44010DD2A7590A2C4-R149-02 (NotRun; verifies REQ-FFC44010DD2A7590A2C4-R149-02).** NotRun: eligible later rename total→amount retaining ID 12; old registered name consumer requires total alias to 12 and unchanged role. No alias fails old name obligation, alias to 27 fails identity, approved alias to 12 may qualify after checking full shape. ID client uses its own declared compatibility evidence. Ask G1-V ALTER after compatibility passes: Unsupported and no catalog switch.

### Applicability and open decisions

No type coercion, codec version assignment, catalog mutation or migration scheduling. Uses already qualified scope, comparator and descriptor evidence. Non-schema capability negotiation stays with its owners.

**Open before D4:** Exact compatibility result enum and consumer obligation format, explicit profile matrix, no-fallback proof and paired owner tests remain unapproved/NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
