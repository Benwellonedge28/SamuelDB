---
document_id: "SDB-DOC-F14D73A8CE42DD07DF5F"
title: "Rust contract: crates/samueldb-catalog/src/catalog.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 219
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-catalog/src/catalog.rs"
contract_level: 4
design_path: "crates/samueldb-catalog/src/catalog.contract.md"
implementation_path: "crates/samueldb-catalog/src/catalog.rs"
parent_contract: "docs/implementation/crates/catalog.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F14D73A8CE42DD07DF5F-813FFB0E44","REQ-F14D73A8CE42DD07DF5F-6D2BA34116","REQ-F14D73A8CE42DD07DF5F-R149-01","REQ-F14D73A8CE42DD07DF5F-R149-02","REQ-F14D73A8CE42DD07DF5F-R164-01","REQ-F14D73A8CE42DD07DF5F-R168-01","REQ-F14D73A8CE42DD07DF5F-R170-01","REQ-F14D73A8CE42DD07DF5F-R172-01","REQ-F14D73A8CE42DD07DF5F-R218-01","REQ-F14D73A8CE42DD07DF5F-R219-01"]
test_ids: ["TEST-F14D73A8CE42DD07DF5F-A2E94225D0","TEST-F14D73A8CE42DD07DF5F-1559B87472","TEST-F14D73A8CE42DD07DF5F-FCECD3959D","TEST-F14D73A8CE42DD07DF5F-R149-01","TEST-F14D73A8CE42DD07DF5F-R149-02","TEST-F14D73A8CE42DD07DF5F-R164-01","TEST-F14D73A8CE42DD07DF5F-R168-01","TEST-F14D73A8CE42DD07DF5F-R170-01","TEST-F14D73A8CE42DD07DF5F-R172-01","TEST-F14D73A8CE42DD07DF5F-R218-01","TEST-F14D73A8CE42DD07DF5F-R219-01"]
referenced_requirement_ids: ["F14","F73","P099"]
prior_document_sha256: "e57ee38c5b52eecde370129f32252994b754a1edd6437687dc051c43ce8f35cb"
source_revision: "Rev145"
coverage_status: "R172 GROUP0 typed Integer grouped design; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "af82d8296a12ac06cee5fbebeadbf68de2f0c2251829866a6c27c563d6260cfc"
paired_requirement_tests: [{"requirement":"REQ-F14D73A8CE42DD07DF5F-R149-01","test":"TEST-F14D73A8CE42DD07DF5F-R149-01","status":"NotRun"},{"requirement":"REQ-F14D73A8CE42DD07DF5F-R149-02","test":"TEST-F14D73A8CE42DD07DF5F-R149-02","status":"NotRun"},{"requirement":"REQ-F14D73A8CE42DD07DF5F-R164-01","test":"TEST-F14D73A8CE42DD07DF5F-R164-01","status":"NotRun"},{"requirement":"REQ-F14D73A8CE42DD07DF5F-R168-01","test":"TEST-F14D73A8CE42DD07DF5F-R168-01","status":"NotRun"},{"requirement":"REQ-F14D73A8CE42DD07DF5F-R170-01","test":"TEST-F14D73A8CE42DD07DF5F-R170-01","status":"NotRun"},{"requirement":"REQ-F14D73A8CE42DD07DF5F-R172-01","test":"TEST-F14D73A8CE42DD07DF5F-R172-01","status":"NotRun"},{"requirement":"REQ-F14D73A8CE42DD07DF5F-R218-01","test":"TEST-F14D73A8CE42DD07DF5F-R218-01","status":"NotRun"},{"requirement":"REQ-F14D73A8CE42DD07DF5F-R219-01","test":"TEST-F14D73A8CE42DD07DF5F-R219-01","status":"NotRun"}]
r218_prior_document_sha256: "c343dab25d3bdbda1d6a7b57a83a9176f02af25289da8d9eddd8e37e823ad381"
r219_prior_document_sha256: "76d49b278a1f171f713d9555453230708ffb7ff4363890c2a00efbf6fe1f139a"
---

# Rust contract: crates/samueldb-catalog/src/catalog.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-catalog/src/catalog.rs` · **Owner:** [catalog authority](../../../docs/implementation/crates/catalog.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F73](../../../docs/implementation/features/F73.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized tenant and commit coordinate → CatalogSnapshot with immutable object and descriptor bindings.

This file operates inside the catalog boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Resolve namespace and pinned catalog epoch before returning IDs, retaining prior descriptors until their qualified readers release pins.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Return scope-safe Denied or expired-snapshot refusal without probing another tenant or rebinding to latest.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A reader pinned before renaming Orders to invoices still resolves its entitled old binding, while a new reader uses invoices with the original ObjectID.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Pinned catalog and schema compatibility (R080)

Acquire descriptor root and retention pin from the same scope and cut, then recheck root eligibility. If retirement won, release and refuse without substituting head. An old name resolves only at the pinned eligible root and with current permission.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-119](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-119), [M57-038](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-038).

Tie catalog mutation to the owning transaction and expected immutable root. The initial established in-process profile may hold staged descriptors but publication must be atomic across name, object and dependency identities. Cancel the candidate after validation and prove no new descriptor lookup or provider readiness is visible at the next admitted cut.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input CoherentReadPin and ObjectRef; output descriptor tied to the same root, frontier and catalog epoch. Check pin/incarnation and scope before namespace/name or stable-ID resolution; never fall back to current catalog. Drop any sublease on failure but retain caller's valid read pin. Fixture: old pin reads existing relation; it cannot resolve a relation newly published after pin acquisition.

## Paired interface R092 · Q07

[Integration rule Q07](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q07) · [Counterpart](../../../crates/samueldb-catalog/src/object_id.contract.md).

Q07 consumer of catalog/object_id. Require typed scoped identity and same coherent pinned catalog root before lookup. Consult complete authorized catalog view, not storage path or peer identity cache, and return absent only under qualified authorized resolution. Fixture: existing user ID resolves at pinned cut; recycled display name under new ObjectID cannot rebind an earlier typed identity.

## Implementation acceptance R094-QUERY-01

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A01 root-cut split. At admitted store S pin reader R at epoch 0/root C0; under writer create typed K at epoch 1/root C1, then open R2. R remains pinned to C0 and resolves no K, R2 resolves K through its authorized catalog. Capture each (root,frontier,catalog epoch) as one immutable observation. Control: inject C0/epoch1 mixed token, require rejection before any descriptor-driven seek, with active reader pins otherwise unchanged.

## End-to-end schedule R098-Q02-3

[Implementation schedule Q02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q02) · [Step 1](../../../crates/samueldb-catalog/src/validation.contract.md#end-to-end-schedule-r098-q02-1) · [Step 2](../../../crates/samueldb-schema/src/validation.contract.md#end-to-end-schedule-r098-q02-2). Documentary acceptance only; not executed.

Q02/3 coherent publication input. Only after Q02 catalog and row compatibility and the separately required checkpoint/WAL/receipt authority have validated, accept descriptor lookup against one coherent pinned root/epoch/frontier; this seam does not make C independently promotable. Control well-formed row at position 4 equal to creation position blocks coherent readiness, not a repaired default row. Positive reader obtains read-only pinned view; refusal leaves active prior root unchanged.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Capture immutable root/cut/catalog witness only after all synthetic D1C checkpoint descriptor, row, receipt and governing replay authority checks, independently replay fixture where row follows descriptor creation. Row at equal creation position or mismatched catalog epoch blocks ordinary readiness regardless of structural hashes. Publishing mixed epoch/root or interpreting structural validation as writable promotion blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Use catalog-owned ID/name maps and schema/type descriptors under one authorized coherent cut; receive actual publication evidence through existing owner interaction instead of importing writer/provider implementation. Private descriptor/recovery state becomes a visible pinned view only after validated owner publication or verified recovery. Stale epoch, absent catalog proof or unsupported mandatory role refuses lookup/readiness without reconstructing metadata from rows.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

When pinned coherent root, frontier and catalog epoch agree, descriptor reads may see authorized metadata from that root even after newer root is published. A mixed root/epoch or unavailable descriptor proof refuses compatibility/readiness before any seek; dispose tentative lookup, preserve caller pin. Retry only with independently authorized valid view, not rebinding old pin to latest or reconstructing descriptor from visible row shapes.

## Master clause reconciliation R120 M39-121

[Pinned master clause M39-121](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2620-L2620) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-121). Reviewed-partial; design only, runtime NotRun.

Bind logical metadata projection and actual read frontier to the same authorized coherent root, avoiding a split state where old data is interpreted with newer descriptor semantics. Readers already pinned retain qualified older epoch evidence subject to current permission. A decoded or newly copied descriptor does not become active metadata from its bytes alone; publication requires validated recovery/owner decision.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V required for the coherent in-process typed catalog/Snapshot seam. Release blocks until LV2 shows genesis reader R0 cannot bind newly created items, a fresh reader binds exact layout at frontier 1/epoch 1, and no mixed root/counter is observable. Before evidence, keep G1-V selector gated, do not construct a shadow/latest catalog to accommodate an old read, and expose no D1C readiness from this volatile proof.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Catalog's direct core/schema/types/error edges build coherent catalog views from scoped immutable state plus an owner-issued decision, not a concrete WAL or storage-provider dependency. The serialized transaction/recovery owner supplies exact terminal/base evidence via existing admitted boundary. No public view switch or catalog epoch advance on uncertain outcome; hold prior authority and refuse unresolved metadata roles.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Record actual G1-V reader root/incarnation, data frontier and catalog epoch as a triple at pin acquisition, not three independently sampled counters. With synthetic genesis reader R0 and one admitted CreateRelation, independent state schedule expects triples (root0,0,0) and (root1,1,1); R0 cannot bind the new object while later R1 does. Retain expanded public operation trace plus protected root identity mapping. Reject evidence from a harness that replaces namespace state between reads without the actual owner publication boundary.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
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
| Recovery | L73: Failure decisions R114 | Review section |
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
| REQ-F14D73A8CE42DD07DF5F-813FFB0E44 | 12 | requirement_group |
| REQ-F14D73A8CE42DD07DF5F-6D2BA34116 | 17 | requirement_group |
| TEST-F14D73A8CE42DD07DF5F-A2E94225D0 | 22 | evidence_group |
| TEST-F14D73A8CE42DD07DF5F-1559B87472 | 61 | evidence_group |
| TEST-F14D73A8CE42DD07DF5F-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Input: authorized CoherentReadPin containing database/store incarnation, tenant and captured immutable descriptor root, data frontier and catalog epoch, plus exact scoped ObjectRef. Output: CatalogSnapshot/immutable descriptor witness or classified refusal for that same cut. Catalog owns logical ID/name maps; the coordinator/MVCC owner provides pin and decision proof. No independent publication or fallback to a latest root.

Controlling and related design paths: [catalog.md](../../../docs/implementation/crates/catalog.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [namespace.contract.md](namespace.contract.md) · [object_id.contract.md](object_id.contract.md).

### Normative behaviour and paired verification

**REQ-F14D73A8CE42DD07DF5F-R149-01.** MUST compare the complete scoped root/frontier/epoch basis before lookup, hold retention via the qualified pin through projection and recheck eligibility when acquiring a sublease. Resolve exact stable ID/name at that root under current authorization; an old pin cannot see a newly created object, and a newly acquired latest pin cannot substitute for an old pinned result.

**TEST-F14D73A8CE42DD07DF5F-R149-01 (NotRun; verifies REQ-F14D73A8CE42DD07DF5F-R149-01).** NotRun: independent G1-V genesis tuple (root0,0,0) for R0; writer stages one CreateRelation O; prior to switch newly staged O is absent to R0 and no mutation counter changes. After owner switch tuple (root1,1,1) resolves O only via fresh R1. Inject root0 with frontier/epoch 1: reject before name traversal and preserve R0 and all valid pins.

**REQ-F14D73A8CE42DD07DF5F-R149-02.** MUST distinguish permitted scoped absence from inaccessible/stale/expired evidence without probing another tenant, namespace, incarnation or newer catalog. Release only lookup-owned scratch and acquired sublease on failure; never release the caller pin or expose descriptor readiness merely because metadata bytes parse.

**TEST-F14D73A8CE42DD07DF5F-R149-02 (NotRun; verifies REQ-F14D73A8CE42DD07DF5F-R149-02).** NotRun: authorize tenant A and capture valid old root; attempt descriptor lookup with same display name in tenant B and then with retired root token. Neither returns projected metadata or global NotFound oracle; independent traversals show zero foreign seeks; caller A pin remains independently held after both failures. Separately under qualified rename profile old Orders remains available only at old eligible pin, new invoices at new eligible pin with identical ObjectID.

### Applicability and open decisions

G1-V supports one synthetic main scope, typed immutable creates and read pins, not online ALTER, network, WAL or durable receipts. D1C mode 2 restores immutable catalog records; rename fixture is applicable only to a separately qualified evolution profile.

**Open before D4:** Open: actual pin/sublease acquire-release implementation, scope error matrix and synchronization/retention proof under locked profile; all runtime acceptance NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 164 — Typed reference query and advisory index reconciliation

Separate opt-in G1-V typed reference query only; existing G1-V API and selectors are unchanged. Catalog MUST resolve the one relation to an exact committed object and schema identity at the pinned epoch; a mutable name lookup or latest epoch is not authority. No executable code or production activation.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-F14D73A8CE42DD07DF5F-R164-01.** Catalog MUST resolve the one relation to an exact committed object and schema identity at the pinned epoch; a mutable name lookup or latest epoch is not authority.

**TEST-F14D73A8CE42DD07DF5F-R164-01 (NotRun; verifies REQ-F14D73A8CE42DD07DF5F-R164-01).** Pinned E1 maps name T to object O1. Rename/recreate T as O2 in E2; a descriptor resolved against E2 cannot drive E1 data access.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

In SQL0-Q0, lookup for the one already authorized typed RelationID runs inside the owner’s retained original Catalog view; Query compares SQL tokens to a scoped spelling projection instead of requesting catalog-wide enumeration or arbitrary name lookup. Include the exact authorized field-use view, primary ordering capability, and stable shape identity. Preserve original exact UTF-8 for quoted names and apply ASCII folding only to the parser’s unquoted tokens, not to catalog contents; no fallback normalization or latest-epoch selection. Security scopes which name/role metadata may appear; Catalog supplies identity not rights. No new Catalog edge, schema store or generic SQL resolution API. This is existentially opaque to a caller without visibility: unknown and ungranted name do not convey a difference.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [97-sql0-dialect-and-entry.md](../../../docs/implementation/97-sql0-dialect-and-entry.md) · [98-sql0-binding-and-exact-predicates.md](../../../docs/implementation/98-sql0-binding-and-exact-predicates.md).

**REQ-F14D73A8CE42DD07DF5F-R168-01.** Catalog MUST use the already pinned relation/field descriptor without widening names or substituting newly published identity, and only project exact spelling/IDs for authorized role checks.

**TEST-F14D73A8CE42DD07DF5F-R168-01 (NotRun; verifies REQ-F14D73A8CE42DD07DF5F-R168-01).** NotRun: old items relation renamed after BeginRead; admitted old name at original cut may bind via that old scope; new spelling does not fall back to latest/wider catalog, and hidden field mismatch discloses nothing.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Proposed SQLJ1-local G1-V narrow reference-only candidate. Preserves broader legacy SQL-J1 and all prior SQL0/SDL0/Q0 cells. No graph expansion, activation or runtime claim.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [logical_plan.contract.md](../../samueldb-query/src/logical_plan.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-F14D73A8CE42DD07DF5F-R170-01.** MUST consume exactly two existing owner-issued scoped role descriptor capabilities on one borrowed read; compare their authorized lexical names after capabilities qualify. The binder cannot enumerate catalog, pick an alternate descriptor, rebind by same display name, or manufacture second-role authority from self-alias.

**TEST-F14D73A8CE42DD07DF5F-R170-01 (NotRun; verifies REQ-F14D73A8CE42DD07DF5F-R170-01).** NotRun: Provide qualified left role token and only its duplicate as right token. Deny despite same object being legal in principle. With two separately admitted role capabilities and distinct aliases, exact same-object binding is allowed.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

G1-V-GROUP0 / agg0-grouped, synthetic typed local serial design only. Existing AGG0 and native/SQL/SDL profiles remain unchanged; no format, dependency, or runtime activation.

Controlling design references: [aggregation.contract.md](../../samueldb-query/src/execution/aggregation.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [validation.contract.md](../../samueldb-query/src/validation.contract.md).

**REQ-F14D73A8CE42DD07DF5F-R172-01.** MUST pass only the already-authorized same-read exact Relation descriptor capability for GROUP0 glue; no name discovery, fallback to a later catalog root or allocation of schema/module identities for output grouping.

**TEST-F14D73A8CE42DD07DF5F-R172-01 (NotRun; verifies REQ-F14D73A8CE42DD07DF5F-R172-01).** NotRun: Probe a grouped request with a stale/fabricated descriptor whose display fields agree with the current relation. Refuse before traversal and leave catalog epoch, read pin and source unchanged.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 218 — exact local SQL0-Q0 owner binding

**REQ-F14D73A8CE42DD07DF5F-R218-01.** An explicit stable byte ID must be only an inert exact-reference selector. The original Read permit, captured epoch, exact instance/root and grant owner check precede the complete charged comparison walk. The method issues no IDs, lists no names, and neither authorizes nor publishes an object. It returns at most the one matching owner view to the already registered caller.

**TEST-F14D73A8CE42DD07DF5F-R218-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Direct exact stable-ID integration tests use mismatched ID/name and authorized ID. Full runtime source/qualification outside SQL0-Q0 remains NotRun.

No new package edges, Core gate, provider activation, runtime release, durable/wire format or general query compatibility is granted by this scoped safe-Rust candidate. Prior clauses and design maturity outside this exact profile remain unchanged.


## Revision 219 — static AGG0 owner interface and shared read lifecycle

**REQ-F14D73A8CE42DD07DF5F-R219-01.** The narrow aggregate owner exact-name lookup uses the retained original Read permit, captured epoch and exact root/ledger checks. It charges the complete existing name inventory walk rather than returning on the first matching name. At most one observed descriptor view may be returned to the admitted coordinator. The lookup issues no ObjectID, exposes no list of names, and provides neither policy authority nor source row visibility. Existing SQL exact-ID selection and ordinary native name lookup remain unchanged.

**TEST-F14D73A8CE42DD07DF5F-R219-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** AGG0 original-reader actual protected and missing relation refusal fixtures use the complete exact-name lookup; no claim of generic timing equivalence or broader catalog qualification. Targeted native Transaction clippy selected and ordinary passed; wider runtime acceptance remains NotRun.

This exact native volatile candidate changes no package edges, source formats, Core gate, external service, runtime activation or wider profile maturity. Earlier clauses remain authoritative outside this scoped refinement.
