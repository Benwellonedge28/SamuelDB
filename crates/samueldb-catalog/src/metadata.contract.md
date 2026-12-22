---
document_id: "SDB-DOC-9C59313D1ED486229ECE"
title: "Rust contract: crates/samueldb-catalog/src/metadata.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 161
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-catalog/src/metadata.rs"
contract_level: 4
design_path: "crates/samueldb-catalog/src/metadata.contract.md"
implementation_path: "crates/samueldb-catalog/src/metadata.rs"
parent_contract: "docs/implementation/crates/catalog.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9C59313D1ED486229ECE-813FFB0E44","REQ-9C59313D1ED486229ECE-6D2BA34116","REQ-9C59313D1ED486229ECE-R149-01","REQ-9C59313D1ED486229ECE-R149-02","REQ-9C59313D1ED486229ECE-R161-01"]
test_ids: ["TEST-9C59313D1ED486229ECE-A2E94225D0","TEST-9C59313D1ED486229ECE-1559B87472","TEST-9C59313D1ED486229ECE-988B5DEC8E","TEST-9C59313D1ED486229ECE-R149-01","TEST-9C59313D1ED486229ECE-R149-02","TEST-9C59313D1ED486229ECE-R161-01"]
referenced_requirement_ids: ["F14","F73","P099"]
prior_document_sha256: "2ab8e47c76ace519c73f849137bd2a6d6f5cba59c1ae1a56ab63da4797d004b6"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "73da2d7c586ba01d3cc824a6750ef45a8ab535c5e13a91f82c5e168662af5f76"
paired_requirement_tests: [{"requirement":"REQ-9C59313D1ED486229ECE-R149-01","test":"TEST-9C59313D1ED486229ECE-R149-01","status":"NotRun"},{"requirement":"REQ-9C59313D1ED486229ECE-R149-02","test":"TEST-9C59313D1ED486229ECE-R149-02","status":"NotRun"},{"requirement":"REQ-9C59313D1ED486229ECE-R161-01","test":"TEST-9C59313D1ED486229ECE-R161-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-catalog/src/metadata.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-catalog/src/metadata.rs` · **Owner:** [catalog authority](../../../docs/implementation/crates/catalog.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F73](../../../docs/implementation/features/F73.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Pinned catalog read scope, stable identity and authorized projection → immutable descriptor metadata at that cut.

This file operates inside the catalog boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify scope, descriptor revision and projected roles at the same pinned catalog cut; evolution decisions and effects are separate authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StaleSchema or ConstraintViolation before change

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Rename preserves identity while incompatible schema/provider refuses silent retyping
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Pinned catalog and schema compatibility (R080)

Separate display metadata from the explicit semantic dependency set. Comment-only edits can change visible descriptor generation without invalidating comparator qualification, while a collation edition change must invalidate its dependent access paths even if bytes match.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-121](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-121).

Split descriptive metadata, validation dependencies and provider operational state. An authorized tag change may adjust visible documentation but cannot independently grant permissions, reinterpret key comparator semantics or publish a provider route. Test a metadata-only API updating comment versus attempting to change the referenced comparator under the same revision.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input BoundObjectAndVersion and qualified metadata projection; output immutable typed facts as of the same published root. Exclude hidden fields/objects rather than returning backing provider shape or storage path; after catalog changes old pin remains historical only. On lookup refusal release temporary metadata cursor. Fixture: renamed field can still resolve by historical ID; current read without historical pin cannot claim old-name authority.

## Paired interface R090 · C05

[Integration rule C05](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c05) · [Counterpart](../../../crates/samueldb-schema/src/schema_version.contract.md).

C05 producer for schema/schema_version. Under a valid read pin provide stable schema/object identity and semantic descriptor revision with catalog cut, retaining field order/nullability/default dependencies. Never claim version access based on same-name lookup at a later root. Fixture: historical pinned cut yields old exact revision; cleared pin cannot supply old revision via current metadata.

## Implementation acceptance R095-QUERY-04

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B04 scoped metadata at old cut. Two authorized pins observe the same object before and after a descriptor-allowed data-only change: expected catalog metadata is the same logical identity while live read cutoff differs. Control request metadata using an expired old pin; refuse instead of upgrading to current authorization/root. No descriptor paths or unauthorized alternatives escape output; retire metadata cursor on both paths.

## End-to-end schedule R102-N01-2

[Implementation schedule N01](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n01) · [Step 1](../../../crates/samueldb-catalog/src/namespace.contract.md#end-to-end-schedule-r102-n01-1) · [Step 3](../../../crates/samueldb-schema/src/schema_id.contract.md#end-to-end-schedule-r102-n01-3). Documentary acceptance only; not executed.

N01 role 2/3 · On N01's scoped prior generation, stage authorized metadata-only rename from orders to invoices for logical ObjectID O and schema identity S. Keep O/S and stable field IDs, and check normalized destination/alias would not collide. Inject a conflicting generation after staging: metadata proposal refuses without rooted descriptor replacement, and existing authorized old snapshot still resolves its old spelling.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Record exact O/S binding, stable field IDs and normalized name-role map before and after separately approved metadata rename. Independent pinned lookup sees orders in prior view and invoices at new view, same identity; conflicting occupied destination refuses without partial alias or metadata publication. Reassigning O/S or silently enabling rename in first immutable profiles blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Resolve metadata from authorized coherent catalog cut and scoped identity, then project only permitted descriptors/labels to caller. Catalog owns publication under validated decision, while pure scoped metadata reads and optional rename proposals carry no effect. Refuse current-name fallback for an expired pinned descriptor and stop on unavailable exact epoch; never reveal storage root disclosures or use a live provider path to invent an object view.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Qualified metadata-only rename may preserve stable identity under separately admitted owner decision. A collision on normalized destination or an old pin paired with new-view metadata blocks preparation/lookup, leaving old table names and aliases untouched. Release private descriptor projection; retry only freshly qualified owner request with valid name/revision, not silently reassign identity or enable rename in immutable D1C.

## Master clause reconciliation R118 M09-065

[Pinned master clause M09-065](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L448-L448) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m09-065). Reviewed-partial; design only, runtime NotRun.

Expose scoped catalog projection with its coherent root, catalog epoch and publication cut, not just a global descriptor version. Display rename and stable logical identity are independent under qualified rename; lookup privileges at one cut don't grant permission to resolve aliases or catalog authority at another. Model adapters consume descriptor evidence rather than binding an alternate catalog from similar field labels.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

G1-V relies on an authorized exact typed descriptor view under one coherent pinned root/cut, not catalog administration or rename. Runtime old/new pin contrast for LV2 and non-disclosure on expired scope block release when unverified. Metadata rebind/renames and namespace evolution remain optional, independently validated owner decisions; disabled paths preserve stable IDs and reject mutations rather than rewriting display names.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume coherent catalog root, scoped descriptor identity and validated owner decision evidence through existing catalog boundaries. Do not reach into storage snapshots or query plans to discover new metadata state. Catalog owns immutable metadata projection and proposal, not transaction authority; if old proof is missing, typed read/rename preparation refuses and cannot pivot to latest or resolve stable IDs by display aliases.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Under separately qualified metadata-only rename, keep ObjectID O, schema S and stable field IDs while owner changes orders to invoices. Independently compare pinned prior view and new catalog basis; successful rename affects alias only, collision with existing authorized destination must refuse instead of publishing both truncated aliases. Retain prior/new witness and mutation counter, no first D1C or G1-V ALTER support inferred.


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
| Data model | L27: Pinned catalog and schema compatibility (R080) | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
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
| REQ-9C59313D1ED486229ECE-813FFB0E44 | 12 | requirement_group |
| REQ-9C59313D1ED486229ECE-6D2BA34116 | 17 | requirement_group |
| TEST-9C59313D1ED486229ECE-A2E94225D0 | 22 | evidence_group |
| TEST-9C59313D1ED486229ECE-1559B87472 | 61 | evidence_group |
| TEST-9C59313D1ED486229ECE-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Input: BoundObjectAndVersion under authorized immutable pinned catalog cut and requested allowed projection; output: immutable metadata facts for that exact object/descriptor revision and permitted roles, retaining stable object/field IDs. Catalog owns metadata projection and proposal, not verification of provider layout, evolution application or policy authority.

Controlling and related design paths: [catalog.md](../../../docs/implementation/crates/catalog.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [catalog.contract.md](catalog.contract.md) · [namespace.contract.md](namespace.contract.md) · [object.contract.md](object.contract.md).

### Normative behaviour and paired verification

**REQ-9C59313D1ED486229ECE-R149-01.** MUST check scope, descriptor identity/revision and coherent cut before projecting metadata; use allowed roles and omit unauthorized facts, backing paths and hidden field/object bindings. A new descriptor revision is not interchangeable with an older historical pin even if field names agree.

**TEST-9C59313D1ED486229ECE-R149-01 (NotRun; verifies REQ-9C59313D1ED486229ECE-R149-01).** NotRun: capture old descriptor O revision R1 with fields f1/f2, supply projection authorized only f1, compare against independent role table; hidden f2, backing path, and unrelated object are absent. Supply mismatched R2 with same f1 label under old pin; refuse mixed cut before projection and leave caller pin held.

**REQ-9C59313D1ED486229ECE-R149-02.** MUST stage metadata-only rename only under separately qualified evolution owner decision, validate destination collision under existing name policy and preserve ObjectID/FieldID and compatible structural semantics. A collision or unsupported profile leaves both aliases and descriptors unchanged, without redirecting old readers.

**TEST-9C59313D1ED486229ECE-R149-02 (NotRun; verifies REQ-9C59313D1ED486229ECE-R149-02).** NotRun: in an admitted rename profile, stage orders→invoices with same O and field IDs; pin prior view then commit owner decision. Old eligible pin sees orders, new eligible pin sees invoices, identities unchanged. Then attempt rename to an existing qualified destination; zero new alias binding, old/new roots unchanged from before the refusal. G1-V/D1C repeat rename request and refuse as unsupported before staging.

### Applicability and open decisions

G1-V and D1C mode 2 have immutable descriptors and no metadata-only rename operation; authorized projection applies there. Rename tests belong solely to separately qualified evolution.

**Open before D4:** Open: exact metadata role allowlist/visibility proof, public diagnostic policy and actual projection/cursor cleanup observation under supported profiles.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Synthetic D1C-ID1 mode 3 only. No profile activation, new dependency edge or independent receipt authority. Prior profiles unchanged.

Controlling design references: [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [object.contract.md](object.contract.md).

**REQ-9C59313D1ED486229ECE-R161-01.** MUST project only authorized committed mode 3 metadata at the pinned catalog cut. Neither a barrier-qualified allocation without commit nor equal display name at a later cut confers visibility. No caller-visible candidate ID or private allocation record.

**TEST-9C59313D1ED486229ECE-R161-01 (NotRun; verifies REQ-9C59313D1ED486229ECE-R161-01).** NotRun: Reserve ID ...02 for t with no terminal outcome while another catalog reader enumerates main. It must not see t or identify its reservation; pinning later after a committed create cannot change the earlier page.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
