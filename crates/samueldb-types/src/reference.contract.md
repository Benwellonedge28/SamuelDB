---
document_id: "SDB-DOC-8F71E83917E2DB581A1F"
title: "Rust contract: crates/samueldb-types/src/reference.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/reference.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/reference.contract.md"
implementation_path: "crates/samueldb-types/src/reference.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8F71E83917E2DB581A1F-813FFB0E44","REQ-8F71E83917E2DB581A1F-6D2BA34116","REQ-8F71E83917E2DB581A1F-R148-01","REQ-8F71E83917E2DB581A1F-R148-02","REQ-8F71E83917E2DB581A1F-R165-01","REQ-8F71E83917E2DB581A1F-R193-01","REQ-8F71E83917E2DB581A1F-R196-01","REQ-8F71E83917E2DB581A1F-R197-01","REQ-8F71E83917E2DB581A1F-R235-01"]
test_ids: ["TEST-8F71E83917E2DB581A1F-A2E94225D0","TEST-8F71E83917E2DB581A1F-1559B87472","TEST-8F71E83917E2DB581A1F-988B5DEC8E","TEST-8F71E83917E2DB581A1F-R148-01","TEST-8F71E83917E2DB581A1F-R148-02","TEST-8F71E83917E2DB581A1F-R165-01","TEST-8F71E83917E2DB581A1F-R193-01","TEST-8F71E83917E2DB581A1F-R196-01","TEST-8F71E83917E2DB581A1F-R197-01","TEST-8F71E83917E2DB581A1F-R235-01"]
referenced_requirement_ids: ["F08","F43","F68","P099"]
prior_document_sha256: "e9cc016abdbcfab6e2485e41fbd13859a4df17713643d49d2ceb6d89471b7380"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3451d6c7faee0f48291cb2f9d8096a70d906b181d817fc40c60fdd6824ee94bf"
paired_requirement_tests: [{"requirement":"REQ-8F71E83917E2DB581A1F-R148-01","test":"TEST-8F71E83917E2DB581A1F-R148-01","status":"NotRun"},{"requirement":"REQ-8F71E83917E2DB581A1F-R148-02","test":"TEST-8F71E83917E2DB581A1F-R148-02","status":"NotRun"},{"requirement":"REQ-8F71E83917E2DB581A1F-R165-01","test":"TEST-8F71E83917E2DB581A1F-R165-01","status":"NotRun"},{"requirement":"REQ-8F71E83917E2DB581A1F-R193-01","test":"TEST-8F71E83917E2DB581A1F-R193-01","status":"NotRun"},{"requirement":"REQ-8F71E83917E2DB581A1F-R196-01","test":"TEST-8F71E83917E2DB581A1F-R196-01","status":"NotRun"},{"requirement":"REQ-8F71E83917E2DB581A1F-R197-01","test":"TEST-8F71E83917E2DB581A1F-R197-01","status":"NotRun"},{"requirement":"REQ-8F71E83917E2DB581A1F-R235-01","test":"TEST-8F71E83917E2DB581A1F-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Select domain/identity representation and equality/owner-resolution interface; opaque display remains non-authorizing."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["REF-CARRIER1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-types/src/reference.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/reference.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F43](../../../docs/implementation/features/F43.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Versioned authorized input digests, profile and result snapshot → comparable reference/evidence

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Capture exactness/coverage, hash typed ordering/multiplicity and keep signer proof separate from semantic replay

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Incomparable or Incomplete when authorized inputs missing

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Different ordered outputs distinguished; duplicate-preserving permitted bag comparison
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed values, shape and ownership (R081)

Freeze evidence domain, ordered result shape, typed profile, authorized input cut and declared coverage when issuing a comparison reference. Compare digests only once these dimensions agree and ignore transport chunking. Fixture: identical digest from a partial scan and a proven complete scan is not parity; a valid signature over an incomplete reference authenticates evidence but does not establish completeness.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-026](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-026), [M08-033](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-033), [M11-017](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-017).

For M08 logical database references, distinct from comparison evidence references, payload carries target class, scoped stable logical identity and required context; reference bytes are not host addresses, resolved row data or capabilities. Resolve at the permitted graph/record snapshot with current authorization; dangling reference admissibility is explicit profile policy. Fixture equal target bytes under another tenant or object class do not resolve.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindLogicalReference takes registered target class, tenant/store incarnation and logical target ID with qualified relationship policy. Validate origin identity first and resolve visibility at the requested scoped cut; use explicit dangling eligibility only where registered. Fixture equal bytes from another tenant or store incarnation never resolve to the same target; a validly encoded pointer-like string grants no address traversal.

## Paired interface R092 · N12

[Integration rule N12](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n12) · [Counterpart](../../../crates/samueldb-model/src/graph/mod.contract.md).

N12 → crates/samueldb-model/src/graph/mod.contract.md. ResolveGraphScopedLink takes registered reference role, graph/node identity and pinned authorized cut, binds same-store/tenant typed target, and returns a logical reference witness without traversal proof. Fixture same node bytes in another graph fail and a valid looking struct never opens a graph provider.

## Implementation acceptance R095-MODEL-13

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

For a registered graph reference with canonical logical target r in tenant A at pinned cut, retain type and identity only, then require owner scope to dereference. Same ID bytes r in tenant B or a later unauthorized incarnation cannot resolve by matching names. Fixture ordinary authorized dangling link accepted only where policy explicitly qualifies; denied access never yields an authorized Missing witness.

## End-to-end schedule R101-N08-1

[Implementation schedule N08](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n08) · [Step 2](../../../crates/samueldb-model/src/spatial/mod.contract.md#end-to-end-schedule-r101-n08-2) · [Step 3](../../../crates/samueldb-model/src/spatial/topology.contract.md#end-to-end-schedule-r101-n08-3). Documentary acceptance only; not executed.

N08 role 1/3 · Bind logical edge and endpoint references A=(0,0), C=(4,2) at one authorized graph/topology cut with registered planar domain. Same raw endpoint ID from a different graph, scope or incarnation fails before geometry work. Return scoped logical witness, never a connection to physical storage or an edit right.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R101-N08 record scoped logical witnesses for endpoint identities A and C, graph/store incarnation and pinned cut, independently validated against the declared graph fixture rather than display/coordinate equality. A raw same-byte endpoint from another graph must refuse before geometry dispatch and cannot establish dangling success or publish authority. Retained wrong-scope witness blocks reference admission.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Take authenticated scope/incarnation, registered target class and exact logical reference identity; validate identity domain separately from actual target resolution at owner cut. Hand checked logical reference to model/catalog caller, never a host pointer, storage lookup authority or historical access token. Missing target scope/proof is not permitted danglingness unless the exact relationship profile expressly qualifies it.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A well-formed logical link may resolve at its authorized declared cut; an explicitly qualified dangling-reference case is distinct from foreign scope or unavailable evidence. Denied or expired reference cannot become a dangling success or verified absence. Release private resolver state without cross-scope probes; retry only using current authorization and permitted temporal basis, not a same-name target or a host pointer interpretation.

## Master clause reconciliation R119 M08-026

[Pinned master clause M08-026](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L316-L316) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m08-026). Reviewed-partial; design only, runtime NotRun.

Resolve the scoped logical target reference using typed domain, logical identity and approved graph/model scope rather than physical location. A restore can relocate an object without changing admitted logical reference, but a fresh store incarnation with reused identity values requires an explicit qualified adoption mapping. A dangling reference is not permission to search by display name; only the declared model contract can accept it as a distinct state.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified graph/relationship models: registered stable scoped logical target and authority evidence are required before reference resolution. Wrong scope/recorded cut or unavailable target proof cannot become authorized dangling reference, identity remap or traversal. Exit with exact typed endpoint/visibility refusal under [121 sdl g1 identity and policy](../../../docs/implementation/121-sdl-g1-identity-and-policy.md); persistence of arbitrary reference carriers and graph writes do not follow from endpoint qualification.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Types may consume scoped core/registry identity evidence to bind logical reference domain; resolution of authorized target at a model/catalog cut remains with caller and its owner. Avoid types→model/catalog/storage to dereference or infer dangling admissibility. Identifier-shaped bytes without exact authorized target binding cannot authorize dereference or be downgraded to verified Missing; only the admitted policy can permit unresolved references.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-REF-SCOPE: qualified logical graph reference to node raw identity N under tenant A, store I resolves only within admitted relationship domain/cut. Same raw bytes from B or restored incarnation J do not become valid by label match. Keep independently listed allowed scope/role and observed resolution/provider counters, proving zero foreign lookup attempts; an authorized dangling policy remains distinct from denied existence.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-TIM-017 · LogicalReference](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-017)
- [TYPE-EXT-018 · ScopedGraphReference](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-018)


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
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L105: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8F71E83917E2DB581A1F-813FFB0E44 | 12 | requirement_group |
| REQ-8F71E83917E2DB581A1F-6D2BA34116 | 17 | requirement_group |
| TEST-8F71E83917E2DB581A1F-A2E94225D0 | 22 | evidence_group |
| TEST-8F71E83917E2DB581A1F-1559B87472 | 61 | evidence_group |
| TEST-8F71E83917E2DB581A1F-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume registered logical reference target class, checked scope/incarnation, target object/key identity and caller relationship policy/cut; return a bounded identifier/evidence value or refusal. Evidence reference does not resolve target or prove semantic replay.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [M08-composite-and-temporal-types.md](../../../docs/implementation/master-subdesigns/M08-composite-and-temporal-types.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md) · [type_id.contract.md](type_id.contract.md) · [type_version.contract.md](type_version.contract.md) · [model.md](../../../docs/implementation/crates/model.md) · [catalog.md](../../../docs/implementation/crates/catalog.md).

### Normative behaviour and paired verification

**REQ-8F71E83917E2DB581A1F-R148-01.** MUST preserve target kind and scope in a logical reference, never host address or label matching. Existence checks and dangling-policy decisions remain with authorized model/catalog caller at the pinned cut.

**TEST-8F71E83917E2DB581A1F-R148-01 (NotRun; verifies REQ-8F71E83917E2DB581A1F-R148-01).** Under qualified graph reference to node key K at store I/tenant A, same raw K at store J or tenant B does not qualify. Pass dangling reference only with separately permitted declared relation policy; without it no validated transfer and no unauthorized lookups.

**REQ-8F71E83917E2DB581A1F-R148-02.** MUST distinguish authorization refusal, missing evidence and incomparable target contexts from verified absent object; ordered evidence comparisons preserve multiplicity and exactness/coverage, signer proof alone does not establish semantic equivalence.

**TEST-8F71E83917E2DB581A1F-R148-02 (NotRun; verifies REQ-8F71E83917E2DB581A1F-R148-02).** Compare scoped evidence sequence [K1,K2,K1] against [K1,K2] under duplicate-preserving role and missing coverage against complete equal digest; neither proves equivalent. Independent reference counts/digest basis retained, no storage/provider callbacks.

### Applicability and open decisions

Optional references/graph/replay profiles not available merely by G1-V scalar support. Types does not dereference, authorize relationships, own signatures or publish results.

**Open before D4:** Qualified target/cut/coverage evidence vocabulary and resolution policy must be reconciled with model/catalog; exact metadata/opaque transport needs separate codec review.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 165 — Parallel owner-contract reconciliation

Scope is documentary only. Preserve the existing dependency graph, active typed Rust cell, exact scalar owner semantics, all prior modes and companion IDs. This does not enable SQL0, SDL0 or any optional numerical profile.

Controlling design references: [98-sql0-binding-and-exact-predicates.md](../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [106-sdl0-grammar-and-type-rules.md](../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../docs/implementation/107-sdl-universal-ir-and-authority.md).

**REQ-8F71E83917E2DB581A1F-R165-01.** A reference-shaped input MUST remain bound to explicit type and scope evidence independent of matching opaque text. An unsupported reference parameter in the first scalar profile MUST NOT default to text or authorize a lookup.

**TEST-8F71E83917E2DB581A1F-R165-01 (NotRun; verifies REQ-8F71E83917E2DB581A1F-R165-01).** NotRun: Supply an opaque reference and equal textual display for a scalar text slot; reject foreign reference or unsupported type before any owner read, while a true text value remains text only.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Represent an opaque typed reference as an identity with explicit target domain and originating context/version. Structural identity is not existence, resolution, authorization or equality with text; any comparison/resolution semantic comes from a named qualified owner. Keep absent identity and explicit invalid identity distinct; retain provenance without escalating access to the referred object.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [107-sdl-universal-ir-and-authority.md](../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-8F71E83917E2DB581A1F-R193-01.** A reference MUST preserve its domain and origin independently of display identity and require owner evidence before claiming resolved target semantics.

**TEST-8F71E83917E2DB581A1F-R193-01 (NotRun; verifies REQ-8F71E83917E2DB581A1F-R193-01).** References under two separately qualified target domains use raw identity 9 yet must not be silently unified. Matching Text("9") does not authorize conversion or lookup; absent origin evidence produces unsupported/refusal. No owner read through this type constructor.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Select domain/identity representation and equality/owner-resolution interface; opaque display remains non-authorizing..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

REF-CARRIER1 proposes selector types-ref-carrier1. Private bound LogicalReference fixture carrier: exact tuple scope/tenant/store-incarnation/origin-descriptor+edition/target-class/target-ID, opaque nonzero 16-byte fixture identities, independently admitted complete local registration binding. No pointer/address or implied target existence. Construct validate presence, nonzero representation and exact scope/class/edition; private immutable inline metadata copy. SameIdentity under admitted compatible scope/class/edition compares exact tenant/incarnation/target coordinate; return structural bool, not resolved semantic equality. Foreign scope/incarnation refuses, distinct target IDs compare false. Borrowed accessor returns exact typed coordinates only under current admitted purpose. No dereference, graph traversal, foreign constraint/dangling policy, public codec or Text conversion. Positive construction/copy/identity only.

Independent default-off Types local cell selects g1-v baseline nine roles lib,optional,record,scalar,type_descriptor,type_id,type_version,validation,value plus exact named one leaf. No DOC1-TYPED or collection-local1 selector co-selection, no public Value variant. Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none; inherited 46 roles, Types10=56 exact source roles. Native existing x86_64-unknown-linux-gnu edition2021 lib, no dev/build/proc-macro/external/target additions. Independently admitted immutable local synthetic fixture source/registration via Core/Registry; no live registry or public format. Existing original Resource grant via Core reexport, checked measured fallible backing and charged owned copy; scope/profile/stop/current grant before inspection, final complete local transfer recheck. Keep source unchanged, cleanup before refund, unresolved custody retained. No unsafe or mathematical cap; runtime and actual graph NotRun.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md).

**REQ-8F71E83917E2DB581A1F-R196-01.** REF-CARRIER1 MUST create and compare exact bound structural reference identity without resolving target.

**TEST-8F71E83917E2DB581A1F-R196-01 (NotRun; verifies REQ-8F71E83917E2DB581A1F-R196-01).** RT01 same fixture scope/class/edition and target9 same identity, target10 false; foreign tenant/incarnation refused before target access, missing origin refuses. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-types/src/reference.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): REF-CARRIER1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8F71E83917E2DB581A1F-R197-01.** Preserve exact approved role crates/samueldb-types/src/reference.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-8F71E83917E2DB581A1F-R197-01 (NotRun; verifies REQ-8F71E83917E2DB581A1F-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-types/src/reference.contract.md membership and scope REF-CARRIER1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R235 actual selected local owner integration

Implement private LogicalReference with original caller-admitted registration borrowed and copied opaque nonzero exact scope/tenant/incarnation/origin+edition/class/purpose/target coordinates. Check current outer checkpoint and exact matching registration before access, copy or identity comparison; distinct target false, foreign origin/scope/tenant/incarnation refuses, no target existence/dereference, public codec or wire. Isolated RT01 verifies same/other target and foreign binding/missing origin refusal. Local synthetic registration remains caller-provided evidence, not installed live Registry or new authority.

REQ-8F71E83917E2DB581A1F-R235-01 / TEST-8F71E83917E2DB581A1F-R235-01 — runtime observation remains separate from this contract.
