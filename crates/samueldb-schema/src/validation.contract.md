---
document_id: "SDB-DOC-8A8AC7E5B21F59448F9D"
title: "Rust contract: crates/samueldb-schema/src/validation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 172
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-schema/src/validation.rs"
contract_level: 4
design_path: "crates/samueldb-schema/src/validation.contract.md"
implementation_path: "crates/samueldb-schema/src/validation.rs"
parent_contract: "docs/implementation/crates/schema.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8A8AC7E5B21F59448F9D-813FFB0E44","REQ-8A8AC7E5B21F59448F9D-6D2BA34116","REQ-8A8AC7E5B21F59448F9D-R149-01","REQ-8A8AC7E5B21F59448F9D-R149-02","REQ-8A8AC7E5B21F59448F9D-R155-01","REQ-8A8AC7E5B21F59448F9D-R170-01","REQ-8A8AC7E5B21F59448F9D-R171-01","REQ-8A8AC7E5B21F59448F9D-R172-01"]
test_ids: ["TEST-8A8AC7E5B21F59448F9D-A2E94225D0","TEST-8A8AC7E5B21F59448F9D-045C4D0ACB","TEST-8A8AC7E5B21F59448F9D-FCECD3959D","TEST-8A8AC7E5B21F59448F9D-R149-01","TEST-8A8AC7E5B21F59448F9D-R149-02","TEST-8A8AC7E5B21F59448F9D-R155-01","TEST-8A8AC7E5B21F59448F9D-R170-01","TEST-8A8AC7E5B21F59448F9D-R171-01","TEST-8A8AC7E5B21F59448F9D-R172-01"]
referenced_requirement_ids: ["F14","F15","F36","P099"]
prior_document_sha256: "c52193697c0b40d0c2992b448fdd635c449c53c1a1fa35346cc680110456e893"
source_revision: "Rev145"
coverage_status: "R172 GROUP0 typed Integer grouped design; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f92635cf7a40b3f4c5b65b8341ce9a1b33db2c8bc597651763d05853f57b545c"
paired_requirement_tests: [{"requirement":"REQ-8A8AC7E5B21F59448F9D-R149-01","test":"TEST-8A8AC7E5B21F59448F9D-R149-01","status":"NotRun"},{"requirement":"REQ-8A8AC7E5B21F59448F9D-R149-02","test":"TEST-8A8AC7E5B21F59448F9D-R149-02","status":"NotRun"},{"requirement":"REQ-8A8AC7E5B21F59448F9D-R155-01","test":"TEST-8A8AC7E5B21F59448F9D-R155-01","status":"NotRun"},{"requirement":"REQ-8A8AC7E5B21F59448F9D-R170-01","test":"TEST-8A8AC7E5B21F59448F9D-R170-01","status":"NotRun"},{"requirement":"REQ-8A8AC7E5B21F59448F9D-R171-01","test":"TEST-8A8AC7E5B21F59448F9D-R171-01","status":"NotRun"},{"requirement":"REQ-8A8AC7E5B21F59448F9D-R172-01","test":"TEST-8A8AC7E5B21F59448F9D-R172-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-schema/src/validation.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-schema/src/validation.rs` · **Owner:** [schema authority](../../../docs/implementation/crates/schema.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F15](../../../docs/implementation/features/F15.md), [F36](../../../docs/implementation/features/F36.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped typed input, expected schema/profile and epochs → accepted checked record or rejection

This file operates inside the schema boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check lengths, domains, permissions and state prerequisites before effecting call; never add implied conversion

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidInput, Inexact, Unsupported or Denied as owner contract

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Schema epoch drift, forbidden field and over-bound input each refuse without staging mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Pinned catalog and schema compatibility (R080)

Pin descriptor and profile for the whole validation. Check structural invariants separately from required transactional predicates. Deferred validation may inspect the final staged image only where qualified; immediate constraints still apply at the declared per-effect boundary.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-139](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-139).

Use independently calculated expected structural outcomes and transaction-owned constraint verdicts for conformance. Provide one descriptor with reordered stable fields that succeeds, one with duplicate IDs that fails before effects and one with syntactically valid foreign key that must consult transaction authority. Surface negotiation failure separately from runtime violations.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input Descriptor, CanonicalKey and ValueFrame; output fully validated row/KV or typed invalid/unsupported result. Check scope and qualified type, then row arity/order and each canonical cell, then compare complete canonical key with the primary slot frame. No partial decoded row escapes failure; release owned scratch. Fixture: typed Integer key byte-identical to row key passes; numerically similar Decimal/Text key refuses.

## Paired interface R089 · Q04

[Integration rule Q04](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q04) · [Counterpart](../../../crates/samueldb-catalog/src/object.contract.md).

Q04 · Consumer of catalog/object. Require pinned matching descriptor before decoding cells, then verify exact arity, declared slot order, types, Null rules and canonical primary-key consistency. Failed row validation leaves descriptor unaffected and discards private row; no name-based reinterpretation. Fixture: declared relation with value typed Null can validate; mismatched primary field/key refuses even though descriptor was accepted.

## Implementation acceptance R096-QUERY-04

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C04 frame order versus semantic equality. In synthetic D1C decode a complete row whose encoded primary field exactly equals independently framed canonical key bytes; qualify row and comparator separately. Supply numerically equal Decimal key for declared Integer primary field as control; refuse before candidate staging, preserve private scratch disposal and no effect. Evidence includes declared type, role and canonical key digest, not a weaker host numeric equality.

## End-to-end schedule R098-Q02-2

[Implementation schedule Q02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q02) · [Step 1](../../../crates/samueldb-catalog/src/validation.contract.md#end-to-end-schedule-r098-q02-1) · [Step 3](../../../crates/samueldb-catalog/src/catalog.contract.md#end-to-end-schedule-r098-q02-3). Documentary acceptance only; not executed.

Q02/2 row validation. Under Q02 descriptor proof validate exact full-row order, canonical Integer key frame and explicit Null cost. Change only key fixture to decimal 2.0 equal by host arithmetic: refuse before staging any visible row. Evidence binds descriptor identity, typed canonical key and row version; release private decode reservations on failure, leave original immutable checkpoint intact.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Collect slot arity/order, explicit Null and exact canonical encoded primary-frame comparison against pinned synthetic D1C descriptor. Independent schema oracle checks declared Integer primary, nullable Decimal second slot and exact frame equality. Equal-looking Decimal primary 2.0 or omitted nullable slot must refuse without staged row; any conversion/default or wrong typed key admitted is a blocker.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Use owned schema plus core/types/error inputs and exact descriptor/context bound by the catalog caller. Keep shape/type/nullability and key/frame agreement checks private until returning a checked value or typed refusal; do not own read acquisition, catalog activation, physical bytes or mutation. Unqualified coercion, missing slot or inconsistent canonical key evidence refuses without importing execution, storage or frontend code to repair values.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

If supplied descriptor/cut matches and the complete row carries explicit typed Null in qualified nullable non-key slot, return checked row to staging owner. If row omits that slot or key canonical frame mismatches declared exact role, reject before staging; destroy decoding scratch, keep older valid staged effects with owner. No default fill, implicit rounding or schema-promotion retry to make malformed input admissible.

## Master clause reconciliation R118 M09-005

[Pinned master clause M09-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L363-L363) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m09-005). Reviewed-partial; design only, runtime NotRun.

For first synthetic D1C relation, compare typed key domain and complete canonical key frame with the corresponding required row slot after validating full descriptor layout, before private mutation staging. Reject numerically equal but differently declared domain or duplicate/missing primary reference. Passing a key canonicalization function is insufficient to produce an index uniqueness/commit witness; coordinator sees the scoped checked row plus exact original base.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V required for exact key/domain/full-row equality and typed validation ahead of visible commit; D1C tuple/checkpoint frame validation is separate. Gate releases until positive complete approved row and negative Decimal/Text primary key or missing slot show no staging corruption, no compromised prior root and scoped grant cleanup. Do not repair row by implicit normalization/casting beyond approved exact profile.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Consume frozen scoped descriptor plus exact typed value evidence through allowed schema types/core/error seams; validate arity, roles, explicit Null and applicable key identity privately. Checked row returns to owning staged transaction path, not provider write or visibility here. Missing/wrong representation or incompatible semantic revision refuses without calling catalog implementation, numeric coercion service or storage decoder fallback.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For synthetic G1-V relation Put validate Integer 9007199254740993 stable key and ordered full-row positions with Decimal typed Null separate. Independent canonical/value oracle must verify exact key and Null, reject separate key with equal host-float display or wrong typed key domain, and observe unchanged prior staged effects. Deliver actual false-acceptance counterexample evidence and lease/task cleanup; D1C byte replay qualifies separately.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-004

**Canonical key slot agreement.**

- **Input and exact expected result:** In first typed relation k:Integer use k=9007199254740993 and separate primary key frame for that same exact Integer; exact canonical frames agree. Replace separate key with Decimal(90071992547409930,−1), same mathematical magnitude but incompatible typed domain and frame
- **Scope, failure and reviewer evidence:** Control must refuse before staging, as must key 9007199254740992 even if host float would round equal. Review declared role, exact frame type identity, unchanged original overlay and no data effect.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L1: Rust contract: crates/samueldb-schema/src/validation.rs | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L41: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R112 | Review section |
| Serialization | L53: literal candidate | Review context |
| Compatibility | L27: Pinned catalog and schema compatibility (R080) | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8A8AC7E5B21F59448F9D-813FFB0E44 | 12 | requirement_group |
| REQ-8A8AC7E5B21F59448F9D-6D2BA34116 | 17 | requirement_group |
| TEST-8A8AC7E5B21F59448F9D-A2E94225D0 | 22 | evidence_group |
| TEST-8A8AC7E5B21F59448F9D-045C4D0ACB | 61 | evidence_group |
| TEST-8A8AC7E5B21F59448F9D-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Check authorized pinned descriptor evidence and exact typed input values/key evidence under admitted profile and finite caller grant. Return complete checked row or KV value for owning staging transaction or typed refusal; structural verification does not publish, decode raw buffers independently, or decide cross-row constraints.

Controlling and related design paths: [schema.md](../../../docs/implementation/crates/schema.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [221-p053-restricted-sql-constraints-dml.md](../../../docs/implementation/221-p053-restricted-sql-constraints-dml.md) · [schema.contract.md](schema.contract.md) · [field.contract.md](field.contract.md) · [constraint.contract.md](constraint.contract.md) · [validation.contract.md](../../samueldb-types/src/validation.contract.md) · [validation.contract.md](../../samueldb-encoding/src/validation.contract.md).

### Normative behaviour and paired verification

**REQ-8A8AC7E5B21F59448F9D-R149-01.** MUST enforce stable scope/epoch and observable bound/reservation prerequisites before detailed protected validation; validate complete exactly ordered row arity, field role and exact admitted type/nullability, and primary slot canonical key equality. No partial checked row on failure, no conversion/implicit defaults, and no foreign scope existence disclosure.

**TEST-8A8AC7E5B21F59448F9D-R149-01 (NotRun; verifies REQ-8A8AC7E5B21F59448F9D-R149-01).** NotRun: G1-V descriptor [k Integer nonnullable primary, p Decimal nullable], key exact Integer 9007199254740993 and row [that key, Null] qualifies. Separately use key Integer 9007199254740992 while row retains original, key Decimal same numeric magnitude, omit p, and swap slots. Each refuses, unchanged existing staged row/overlay; valid oversized complete input exhausted before inspecting inner value beyond grant.

**REQ-8A8AC7E5B21F59448F9D-R149-02.** MUST separate complete shape validity from transaction-owned predicate/constraint evidence; no partial success or mutation from local preflight. On first-profile structural refusal release transient validation resources while preserving earlier owner-staged effects; stale descriptor/cut or unqualified required profile cannot retry under another representation.

**TEST-8A8AC7E5B21F59448F9D-R149-02 (NotRun; verifies REQ-8A8AC7E5B21F59448F9D-R149-02).** NotRun: accepted validated row sent privately to owning stage; second row fails on final nullable-slot omission or stale catalog evidence. Compare prior owner-stage digest unchanged and transient capacity released. In qualified P053 fixture a locally valid child shape lacks transaction-owned FK coverage: pending/refuse handoff, not committed or missing-parent assertion.

### Applicability and open decisions

No raw CV1 parser, numeric normalization/casts, direct resource allocator, catalog query, provider writes or commit decision. Consume qualified type and canonical evidence supplied by caller; cross-row validation requires owning transaction proof.

**Open before D4:** Concrete typed validated record seam, resource evidence supplied by admitted caller, pinned descriptor and negative cleanup evidence require real compilation and runtime checks.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

Catalog-name validation (nonempty exact UTF-8 without U+0000) is not key or scalar-value validation. Under G1-V the admitted Text key domain is the complete valid UTF-8 payload, including empty text and U+0000; Bytes is the complete opaque payload, including empty. Neither means absent, null or unbounded. Other inputs still observe the explicit admitted descriptor and checked resource grant. Canonical key equality compares the admitted typed value/domain with the designated row slot; if a canonical frame is used its complete representation must agree. The volatile path does not require a D1C WAL or segment encoding.

Controlling design references: [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [namespace.contract.md](../../samueldb-catalog/src/namespace.contract.md) · [row.contract.md](../../samueldb-model/src/relational/row.contract.md) · [value.contract.md](../../samueldb-types/src/value.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-8A8AC7E5B21F59448F9D-R155-01.** MUST apply typed data-key validation independently from object/field naming and range-bound absence.

**TEST-8A8AC7E5B21F59448F9D-R155-01 (NotRun; verifies REQ-8A8AC7E5B21F59448F9D-R155-01).** NotRun: CreateKV with key Text and value Boolean; Put empty Text and Text containing U+0000 as distinct keys, then Get each and verify exact values. Separately reject an empty relation name and a field name containing U+0000. Repeat with Bytes(empty), not Text(empty), in a Bytes-key object.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 170 — SQL-J1 local exact reference join handoff

Proposed SQLJ1-local G1-V narrow reference-only candidate. Preserves broader legacy SQL-J1 and all prior SQL0/SDL0/Q0 cells. No graph expansion, activation or runtime claim.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [validation.contract.md](../../samueldb-query/src/validation.contract.md).

**REQ-8A8AC7E5B21F59448F9D-R170-01.** MUST keep null-extension result-role typing separate from immutable stored field type and nullability. All right result slots of an unmatched LEFT row are typed Null in their existing scalar types, including stored non-null right PK; missing or malformed stored row never becomes synthetic Null.

**TEST-8A8AC7E5B21F59448F9D-R170-01 (NotRun; verifies REQ-8A8AC7E5B21F59448F9D-R170-01).** NotRun: LEFT emits a typed-null right Integer PK only after verified no ON match; inject missing right PK into existing row and produce scoped read failure rather than a fabricated unmatched row.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed G1-V-AGG0 / agg0-global first exact typed local global serial reducer; separate opt-in only. No production activation, format/graph change, broad language function recognition or runtime qualification.

Controlling design references: [aggregation.contract.md](../../samueldb-query/src/execution/aggregation.contract.md) · [validation.contract.md](../../samueldb-query/src/validation.contract.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md).

**REQ-8A8AC7E5B21F59448F9D-R171-01.** MUST prove measured field ID belongs to exact admitted immutable Relation and that declared SUM field type is exact Integer (possibly nullable); COUNT(field) consumes explicit Null vs valid present value of an admitted field type without coercion. Malformed/missing stored field is an owner read error, never Null.

**TEST-8A8AC7E5B21F59448F9D-R171-01 (NotRun; verifies REQ-8A8AC7E5B21F59448F9D-R171-01).** NotRun: Same visible field name references a newer Decimal declaration or different relation: refuse SUM at preflight. On a valid Integer declaration, missing stored slot aborts entire result; explicit Null contributes only to COUNT(*) when independently requested.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

G1-V-GROUP0 / agg0-grouped, synthetic typed local serial design only. Existing AGG0 and native/SQL/SDL profiles remain unchanged; no format, dependency, or runtime activation.

Controlling design references: [aggregation.contract.md](../../samueldb-query/src/execution/aggregation.contract.md) · [validation.contract.md](../../samueldb-query/src/validation.contract.md) · [field.contract.md](field.contract.md).

**REQ-8A8AC7E5B21F59448F9D-R172-01.** MUST validate exactly one declared Integer group field under the exact source object and captured descriptor. Accept explicitly stored Null only when field allows Null, and reject missing or malformed cells rather than creating Null-group membership. No grouping by Decimal normalized equality, host integer width, field ordinal or display name.

**TEST-8A8AC7E5B21F59448F9D-R172-01 (NotRun; verifies REQ-8A8AC7E5B21F59448F9D-R172-01).** NotRun: A nullable Integer cell explicitly Null qualifies into the Null group; an omitted slot, a Decimal zero, and the same FieldID bytes under another object each refuse without producing a Null group or partial count.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
