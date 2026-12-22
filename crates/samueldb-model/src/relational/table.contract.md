---
document_id: "SDB-DOC-38A02E03E06427B5E0BC"
title: "Rust contract: crates/samueldb-model/src/relational/table.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 156
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/relational/table.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/relational/table.contract.md"
implementation_path: "crates/samueldb-model/src/relational/table.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-38A02E03E06427B5E0BC-813FFB0E44","REQ-38A02E03E06427B5E0BC-6D2BA34116","REQ-38A02E03E06427B5E0BC-R153-01","REQ-38A02E03E06427B5E0BC-R153-02","REQ-38A02E03E06427B5E0BC-R155-01","REQ-38A02E03E06427B5E0BC-R156-01"]
test_ids: ["TEST-38A02E03E06427B5E0BC-A2E94225D0","TEST-38A02E03E06427B5E0BC-9FC8F8A341","TEST-38A02E03E06427B5E0BC-462CB555EF","TEST-38A02E03E06427B5E0BC-R153-01","TEST-38A02E03E06427B5E0BC-R153-02","TEST-38A02E03E06427B5E0BC-R155-01","TEST-38A02E03E06427B5E0BC-R156-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "accdd22c31778d5cf7bbfddcf6eb5c887956477b53a5579b4e83f7d54973272f"
source_revision: "Rev145"
coverage_status: "R156 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ec9d8c46bbf4b694a1b5d38ce55c0f94f1180970716f7f89b8adaca925b1dfed"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-38A02E03E06427B5E0BC-813FFB0E44","REQ-38A02E03E06427B5E0BC-6D2BA34116"],"dependency":["TEST-38A02E03E06427B5E0BC-462CB555EF"],"verification":["TEST-38A02E03E06427B5E0BC-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-38A02E03E06427B5E0BC-R153-01","test":"TEST-38A02E03E06427B5E0BC-R153-01","status":"NotRun"},{"requirement":"REQ-38A02E03E06427B5E0BC-R153-02","test":"TEST-38A02E03E06427B5E0BC-R153-02","status":"NotRun"},{"requirement":"REQ-38A02E03E06427B5E0BC-R155-01","test":"TEST-38A02E03E06427B5E0BC-R155-01","status":"NotRun"},{"requirement":"REQ-38A02E03E06427B5E0BC-R156-01","test":"TEST-38A02E03E06427B5E0BC-R156-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-model/src/relational/table.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/relational/table.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized catalog table and snapshot → table handle with stable IDs and qualified key/constraint descriptors.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use the pinned metadata generation for materialization and route all mutations through ordinary transaction staging.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
A stale handle cannot silently reinterpret field or comparator changes and must be rebound or rejected.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A handle for a table renamed at epoch 9 still reads the authorized epoch-8 snapshot without switching identity.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

Bind stable TableID and catalog generation plus scoped snapshot evidence before returning a handle. A drop/recreate of identically named tables does not redirect the old handle; a schema-qualified compatible physical index replacement also does not create a new logical table. Check live mutation authority separately from a prior successful read.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-002](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-002), [M09-005](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-005).

Local relational bind qualifies the entire ordered primary-key descriptor, including component type, comparison and declared role, at the pinned table generation. Validate every key component before staging; a composite key (a,b) cannot be sought as (b,a), and a missing required component is not an implicitly NULL key. This does not qualify arbitrary secondary or remote keys.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindBaseRelation takes authorized logical ObjectID, exact descriptor generation and admitted key/type profile. Validate field order and key identity against that descriptor, keeping access path selection and storage provenance external. Fixture no primary-key rename can retarget table identity, and a view cannot be passed as a writable base relation merely because its columns match.

## Paired interface R090 · A11

[Integration rule A11](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a11) · [Counterpart](../../../../crates/samueldb-model/src/relational/column.contract.md).

A11 → crates/samueldb-model/src/relational/column.contract.md. BindTableShape takes exact base object ID, authoritative descriptor generation and permitted fields, returns stable FieldID-to-ordinal map with profile and scope pinned. Keep presentation aliases independent from shape identity; a renamed field keeps ID after a published rename, while dropped-and-recreated names are not the same fields.

## Implementation acceptance R097-MODEL-11

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

Admit scoped D1C TableID T with immutable field order [ID5 key Text,ID1 Decimal] and typed key Text("q"), binding exact descriptor. Attempt duplicate scoped object alias bound to another TableID T2 or changed generation before write; old token must not write T2. Verify valid field projection and zero branch/table effects on stale/foreign refusal.

## End-to-end schedule R101-N04-1

[Implementation schedule N04](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n04) · [Step 2](../../../../crates/samueldb-model/src/relational/column.contract.md#end-to-end-schedule-r101-n04-2) · [Step 3](../../../../crates/samueldb-model/src/relational/constraint.contract.md#end-to-end-schedule-r101-n04-3). Documentary acceptance only; not executed.

N04 role 1/3 · Freeze qualified table descriptor T@g4, fields [ID4 key Integer, ID9 nullable Integer with qualified CHECK], and the exact authorized scope. Request over same-name T replacement or profile with unsupported constraint evaluator refuses before row validation. Result a pinned descriptor basis only, not owner publication permission.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R101-N04 inspect immutable T@g4 with stable fields ID4=key Integer and ID9=nullable Integer against separately enumerated schema identities. Swap same-name table/generation or supply unsupported constraint evaluator; verify admission refusal before row stage and zero terminal evidence. Qualified table shape must not stand in for commit authority or enable the optional constraint profile.

## Build prerequisites and handoff R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Consume exact scoped base-table identity and authorized catalog/schema descriptor generation before binding model table shape and key domain. Check the logical object kind and field identity, then deliver table basis to qualified row/column caller without exposing physical layout or writer authority. Replacement under same name, released pin or absent constraint/profile qualification blocks binding rather than finding a plausible schema elsewhere.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

An authorized TableID and exact schema generation bind a typed base table; a same-name recreated table, schema drift or view of matching columns cannot supply that binding. Refuse before mutable row stage or writer effects and release local descriptor check. Retry with newly authorized current descriptor only if caller explicitly targets it, or retain old qualified read pin where still lawful; do not auto-retarget.

## Master clause reconciliation R121 M05-013

[Pinned master clause M05-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L100-L100) · [Reconciliation register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m05-013). Reviewed-partial; design only, runtime NotRun.

Use admitted catalog/resource policy to bound descriptor registration, names and retained catalog growth rather than a semantic fixed number of tables. Descriptor lifetime and physical node capacity may refuse another creation before publication; this is neither table-name collision nor evidence that model can never support more tables. Preserve qualified old readers and table IDs through supported descriptor evolution without granting a new physical storage authority.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Independently qualified D1C for typed object creation/reopen: table identity and field order/key semantics must match recovered descriptor and exact catalog frontier, and creation cannot be mixed with ordinary writes in the first durable subset. Wrong scope, mode or unsupported constraint refuses before writer staging. Exit requires synthetic authorized DDL plus reopen/typed row linkage and no stale alias retarget, under [d1c typed embedded profile](../../../../docs/implementation/70-d1c-typed-embedded-profile.md) and [d1c catalog records](../../../../docs/implementation/71-d1c-catalog-records.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Resolve authorized table basis from immutable catalog/schema identity and shared type bindings; model provides logical descriptor use, not D1C bootstrap or provider readiness. Store and writer proofs arrive from owner through caller rather than a direct model→storage/transaction dependency. If a same-name table was replaced or if writer capability is unknown, refuse binding instead of reopening another object or proving durability from typed rows.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-TABLE-BIND: synthetic admitted D1C table T has key FieldID6 Integer plus FieldID1 nullable Rational. Authorized generation resolves exact key identity and order; name T retired/recreated with different ObjectID cannot satisfy retained handle. Compare independent descriptor IDs and expected refusal, preserving prior pin where allowed and zero cross-table mutation/terminal effects.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Model façade, authority and relational binding (R082) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R112 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-38A02E03E06427B5E0BC-813FFB0E44 | 12 | requirement_group |
| REQ-38A02E03E06427B5E0BC-6D2BA34116 | 17 | requirement_group |
| TEST-38A02E03E06427B5E0BC-A2E94225D0 | 22 | evidence_group |
| TEST-38A02E03E06427B5E0BC-9FC8F8A341 | 61 | evidence_group |
| TEST-38A02E03E06427B5E0BC-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: BindBaseRelation takes authorized logical ObjectID, exact descriptor generation and admitted key/type profile. Validate field order and key identity against that descriptor, keeping access path selection and storage provenance external. Fixture no primary-key rename can retarget table identity, and a view cannot be passed as a writable base relation merely because its columns match. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Use the pinned metadata generation for materialization and route all mutations through ordinary transaction staging.; existing IDs REQ-38A02E03E06427B5E0BC-813FFB0E44, REQ-38A02E03E06427B5E0BC-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R130; L96: Resolve authorized table basis from immutable catalog/schema identity and shared type bindings; model provides logical descriptor use, not D1C bootstrap or provider readiness. Store and writer proofs arrive from owner through caller rather than a direct model→storage/transaction dependency. If a same-name table was replaced or if writer capability is unknown, refuse binding instead of reopening another object or proving durability from typed rows.; existing IDs TEST-38A02E03E06427B5E0BC-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: An authorized TableID and exact schema generation bind a typed base table; a same-name recreated table, schema drift or view of matching columns cannot supply that binding. Refuse before mutable row stage or writer effects and release local descriptor check. Retry with newly authorized current descriptor only if caller explicitly targets it, or retain old qualified read pin where still lawful; do not auto-retarget. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: V134-TABLE-BIND: synthetic admitted D1C table T has key FieldID6 Integer plus FieldID1 nullable Rational. Authorized generation resolves exact key identity and order; name T retired/recreated with different ObjectID cannot satisfy retained handle. Compare independent descriptor IDs and expected refusal, preserving prior pin where allowed and zero cross-table mutation/terminal effects.; existing IDs TEST-38A02E03E06427B5E0BC-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-38A02E03E06427B5E0BC-813FFB0E44, REQ-38A02E03E06427B5E0BC-6D2BA34116 and existing verification identifiers TEST-38A02E03E06427B5E0BC-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized catalog table handle and pinned metadata generation → table descriptor. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [70-d1c-typed-embedded-profile.md](../../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](../../../../docs/implementation/71-d1c-catalog-records.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [461-r130-complete-dependency-and-authority-register.md](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md) · [column.contract.md](column.contract.md).

### Normative behaviour and paired acceptance

**REQ-38A02E03E06427B5E0BC-R153-01.** MUST not switch stable identity or metadata generation through rename

**TEST-38A02E03E06427B5E0BC-R153-01 (NotRun; verifies REQ-38A02E03E06427B5E0BC-R153-01).** T1 named old at epoch 8, new at 9; admitted epoch8 read retains T1 old field order; recreated old label T2 cannot substitute. (NotRun).

**REQ-38A02E03E06427B5E0BC-R153-02.** MUST bind creation/reopen to exact catalog frontier and separate ordinary writes

**TEST-38A02E03E06427B5E0BC-R153-02 (NotRun; verifies REQ-38A02E03E06427B5E0BC-R153-02).** Attempt D1C catalog creation and ordinary row write together; refuse unqualified mixed route; reopening with wrong key semantics refuses. (NotRun).

### Applicability and remaining decisions

D1C typed table creation/reopen. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish authorized catalog table handle and pinned metadata generation under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 155 — G1-V semantic reconciliation

For G1-V TableID is the typed Relation role of the catalog-authoritative opaque ObjectID on a validated pinned view. A table wrapper never allocates a parallel identity or independently advances catalog epoch, and cannot bind a KV ObjectID even if name or payload bytes match. Preserve the exact ordered field descriptor and key comparator from that root; reject foreign incarnation and unavailable old pin before row access. Rename/drop/recreate and physical-index replacement examples are not G1-V activation.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [73-d1c-rows-keys-and-reads.md](../../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [71-d1c-catalog-records.md](../../../../docs/implementation/71-d1c-catalog-records.md) · [object_id.contract.md](../../../samueldb-catalog/src/object_id.contract.md) · [catalog.contract.md](../../../samueldb-catalog/src/catalog.contract.md).

**REQ-38A02E03E06427B5E0BC-R155-01.** MUST bind the Relation wrapper only to the authorized Catalog ObjectID, kind and epoch under the same root.

**TEST-38A02E03E06427B5E0BC-R155-01 (NotRun; verifies REQ-38A02E03E06427B5E0BC-R155-01).** NotRun: capture a G1-V Relation token in instance A; attempt resolve under instance B with byte-matching synthetic ordinal and a KV object of same logical field/value descriptors. Both refuse before row provider call, no second TableID generated.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

In G1-V a Relation wrapper contains the catalog-issued typed ObjectID with exact nonzero 16-byte logical payload and admitted opaque incarnation, tenant, kind and coherent catalog cut evidence. No public constructor accepts those bytes as authority; wrapper equality/lookup checks the entire role and scope before inspecting any descriptor or interpreting keys. TableID is not a separately minted identifier, and allocator order cannot be used as row order, descriptor epoch or visibility. G1-V burned provisional IDs never become valid aliases, even after a later successful same-name create. Field role references use the catalog-assigned parent-scoped IDs, not numerical ordinal or provider paths.

Controlling design references: [object_id.contract.md](../../../samueldb-catalog/src/object_id.contract.md) · [object.contract.md](../../../samueldb-catalog/src/object.contract.md) · [field.contract.md](../../../samueldb-schema/src/field.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../../../docs/implementation/71-d1c-catalog-records.md).

**REQ-38A02E03E06427B5E0BC-R156-01.** MUST bind the opaque table wrapper only to a catalog-published issued ObjectID of Relation kind at the authorized cut, never raw allocation bytes or burned candidates.

**TEST-38A02E03E06427B5E0BC-R156-01 (NotRun; verifies REQ-38A02E03E06427B5E0BC-R156-01).** NotRun: stage and abort relation A candidate with object ID 2; create A anew with ID 3 and publish. Under fresh eligible read, A resolves ID 3. Attempt raw/old provisional ID 2 and synthetic KV role with bytes 3: both refuse without row access, no alias or new allocation.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.
