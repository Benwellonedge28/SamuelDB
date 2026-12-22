---
document_id: "SDB-DOC-24D2AE750F8351CDC87A"
title: "Rust contract: crates/samueldb-catalog/src/namespace.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 149
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-catalog/src/namespace.rs"
contract_level: 4
design_path: "crates/samueldb-catalog/src/namespace.contract.md"
implementation_path: "crates/samueldb-catalog/src/namespace.rs"
parent_contract: "docs/implementation/crates/catalog.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-24D2AE750F8351CDC87A-813FFB0E44","REQ-24D2AE750F8351CDC87A-6D2BA34116","REQ-24D2AE750F8351CDC87A-R149-01","REQ-24D2AE750F8351CDC87A-R149-02"]
test_ids: ["TEST-24D2AE750F8351CDC87A-A2E94225D0","TEST-24D2AE750F8351CDC87A-1559B87472","TEST-24D2AE750F8351CDC87A-FCECD3959D","TEST-24D2AE750F8351CDC87A-R149-01","TEST-24D2AE750F8351CDC87A-R149-02"]
referenced_requirement_ids: ["F14","F73","P099"]
prior_document_sha256: "40644161352219bb45c391862b02c459c43aa682a32e937b86aeecbcc1176230"
source_revision: "Rev145"
coverage_status: "R149 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "31c5a120c3564a2ad214d21ce3ab7100a62b98fddd775b0cecc1ea1d6630d419"
paired_requirement_tests: [{"requirement":"REQ-24D2AE750F8351CDC87A-R149-01","test":"TEST-24D2AE750F8351CDC87A-R149-01","status":"NotRun"},{"requirement":"REQ-24D2AE750F8351CDC87A-R149-02","test":"TEST-24D2AE750F8351CDC87A-R149-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-catalog/src/namespace.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-catalog/src/namespace.rs` · **Owner:** [catalog authority](../../../docs/implementation/crates/catalog.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F73](../../../docs/implementation/features/F73.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Tenant, quotedness and UTF-8 identifier bytes → normalized namespace-scoped lookup key plus original display form.

This file operates inside the catalog boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
ASCII-fold unquoted SQL identifiers and keep quoted identifiers byte-sensitive, then test collisions inside the authorized namespace only.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject invalid names or collisions without leaking reserved or denied bindings from outside the caller scope.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Unquoted ORDERS and orders resolve alike, quoted Orders is distinct, and identical name bytes in tenant Beta never resolve from Alpha.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Pinned catalog and schema compatibility (R080)

Normalize before checking collision. In G2 unquoted ORDERS and quoted orders collide, but quoted Orders does not. A candidate alias cannot make one normalized key bind two IDs; do not apply these rules to document keys.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-120](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-120).

Resolve exact normalized scope key under the pinned catalog; require role-specific case and escaping rules only for the advertised interface. Two names normalizing identically within authorized namespace cannot both publish. A similarly rendered name from another tenant, profile or model is not authority to resolve against it.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ScopedLocalProfile and NamespaceRef; output exact current namespace binding. Check admitted profile and opaque host scope; then resolve only the configured namespace, and compare names by exact qualified representation. Reject unsupported namespace without enumerating alternatives, release lookup reservations. Fixture: known current namespace binds; SQL0 dynamic fully qualified source is rejected before catalog scan.

## Paired interface R090 · C06

[Integration rule C06](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c06) · [Counterpart](../../../crates/samueldb-query/src/language/sql/validation.contract.md).

C06 producer for query/language/sql/validation. Resolve identity by quotedness-qualified spelling only within the already authorized namespace; do not enumerate out-of-scope objects or substitute current schema. Fixture: in SQL0 unquoted T folds to t, while quoted uppercase T retains bytes; out-of-scope name returns no descriptor grant.

## Implementation acceptance R095-QUERY-01

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B01 qualified name replay. Admit SQL0 with authorized main namespace containing quoted display names T and t backed by distinct stable qualified IDs. Unquoted T folds to t, double-quoted T keeps T. Control deny use of T and verify it does not fall back to t or reveal denied identity. Record bound stable identity only inside its scope and retire temporary lookup lease on refusal.

## End-to-end schedule R102-N01-1

[Implementation schedule N01](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n01) · [Step 2](../../../crates/samueldb-catalog/src/metadata.contract.md#end-to-end-schedule-r102-n01-2) · [Step 3](../../../crates/samueldb-schema/src/schema_id.contract.md#end-to-end-schedule-r102-n01-3). Documentary acceptance only; not executed.

N01 role 1/3 · In the qualified G2 SQL name policy, resolve authorized tenant A unquoted ORDERS and quoted "orders" to the same normalized key, while quoted "Orders" retains distinct bytes. Freeze namespace/catalog generation before checking the binding; scoped B with same spelling is not a fallback. On denial or collision discard pending lookup basis, with no cross-tenant probe or name publication.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Under selected qualified G2 SQL-name policy record normalized lookup role, original display spelling, exact namespace scope and bound identity. Independent lexical map verifies authorized unquoted ORDERS and quoted "orders" reach normalized orders, while "Orders" retains exact distinct spelling where declared. Collision scope, unauthorized name fallback or current-cut substitution on prior pin blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Resolve only authorized names through supplied scoped catalog root, using qualified quotedness/name comparison rules and retaining stable IDs separately from display spelling. Return a frozen name binding to caller/query with no storage or write lease. Wrong namespace, incompatible spelling profile or absent authorization stops lookup before enumerating unrelated objects; never search extra namespaces or reuse raw path display as identity.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Exact authorized namespace and qualified case/quotedness permit normalized lookup at pinned cut. A tenant mismatch or same display spelling in inaccessible namespace yields scoped refusal, not fallback registry enumeration or false absent result. Retire temporary lookup state; retry only with valid bound namespace/cut and proper rights, not alternate spelling to recover hidden identity.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/97-sql0-dialect-and-entry.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Resolve SQL0's only admitted implicit namespace by bound lexical role: unquoted ASCII folding precedes scoped lookup, while quoted names retain exact bytes without normalization. A failed authorized lookup of quoted "T" cannot try unquoted t or another namespace; membership absence is scoped to qualified pinned catalog evidence. Keep original token spelling out of denial where it would disclose protected names.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

G1-V required only for one synthetic in-process main namespace and typed exact UTF-8 names under coherent catalog ownership. Require LV2 old/new read distinction plus runtime rejection of unsupported namespace and stale scope before lookup. SQL quote folding, aliases, custom namespaces and remote discovery remain separate gates; disabled behavior is exact admitted current namespace or typed refusal, never foreign namespace enumeration.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Catalog resolves scoped namespace roles using its allowed core/schema/types/error values under a supplied authoritative catalog pin. It must not import a particular SQL/SDL frontend just to interpret spellings; caller supplies qualified naming role before lookup. Unauthorized namespace or stale cut refuses exact resolution, without looking up global names, consulting provider layout, or promoting a similar display label.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Use G1-V single synthetic main namespace and two admissible differently spelled UTF-8 type names that first typed profile treats distinctly, plus unsupported namespace negative. Independent lookup table uses exact raw typed name spelling without SQL case-folding; approved main lookups bind same-root stable IDs, alternate namespace opens no lookup path. Record actual namespace and selected capability, no hidden SQL namespace discovery.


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
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L27: Pinned catalog and schema compatibility (R080) | Review section |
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
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L27: Pinned catalog and schema compatibility (R080) | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-24D2AE750F8351CDC87A-813FFB0E44 | 12 | requirement_group |
| REQ-24D2AE750F8351CDC87A-6D2BA34116 | 17 | requirement_group |
| TEST-24D2AE750F8351CDC87A-A2E94225D0 | 22 | evidence_group |
| TEST-24D2AE750F8351CDC87A-1559B87472 | 61 | evidence_group |
| TEST-24D2AE750F8351CDC87A-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Input: admitted store/tenant/incarnation + captured root + qualified naming role and exact UTF-8 identifier bytes; output: namespace-scoped lookup key and original display form, or scope-safe refusal. Catalog owns namespace uniqueness/name resolution; no SQL/SDL parser import or provider path interpretation.

Controlling and related design paths: [catalog.md](../../../docs/implementation/crates/catalog.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [catalog.contract.md](catalog.contract.md) · [object.contract.md](object.contract.md).

### Normative behaviour and paired verification

**REQ-24D2AE750F8351CDC87A-R149-01.** MUST use exact UTF-8 bytes for G1-V typed API and D1C mode 2 main namespace with no case folding or Unicode normalization; reject empty or U+0000 names, preserve original display, and apply checked resource bounds without silent shortening. Object names collide across Relation and KV within same tenant/main; field uniqueness is per object.

**TEST-24D2AE750F8351CDC87A-R149-01 (NotRun; verifies REQ-24D2AE750F8351CDC87A-R149-01).** NotRun: under main/T, create Orders then orders as distinct logical objects with distinct IDs; NFC é and decomposed e+combining acute remain distinct byte spellings where permitted. Attempt same exact Orders as KV with new ID; reject collision and no new epoch. Empty and NUL names refuse before stage.

**REQ-24D2AE750F8351CDC87A-R149-02.** MUST validate supplied qualified naming role and authorization before lookup; SQL ASCII-fold is confined to separately admitted SQL unquoted identifiers while quoted are byte-sensitive. No global enumeration or fallback namespace for denied/stale role; release lookup-owned scratch.

**TEST-24D2AE750F8351CDC87A-R149-02 (NotRun; verifies REQ-24D2AE750F8351CDC87A-R149-02).** NotRun: qualified SQL profile binds unquoted ORDERS and orders to same normalized key, quoted Orders remains distinct if permitted; foreign tenant Beta name bytes do not resolve from Alpha. G1-V rejects a requested dynamic SQL-qualified namespace even when main contains the disclosed spelling; zero foreign/alternate scans.

### Applicability and open decisions

G1-V and D1C typed main scope use exact names only; wider SQL naming qualification and namespace support remain separate. No localization or provider path semantics.

**Open before D4:** Open: concrete approved name resource policy, scope error redaction and profile-specific SQL frontend adapter evidence; no new name ceiling.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
