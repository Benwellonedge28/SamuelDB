---
document_id: "SDB-DOC-059515B2F997F11FC781"
title: "Rust contract: crates/samueldb-schema/src/constraint.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 149
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-schema/src/constraint.rs"
contract_level: 4
design_path: "crates/samueldb-schema/src/constraint.contract.md"
implementation_path: "crates/samueldb-schema/src/constraint.rs"
parent_contract: "docs/implementation/crates/schema.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-059515B2F997F11FC781-813FFB0E44","REQ-059515B2F997F11FC781-6D2BA34116","REQ-059515B2F997F11FC781-R149-01","REQ-059515B2F997F11FC781-R149-02"]
test_ids: ["TEST-059515B2F997F11FC781-A2E94225D0","TEST-059515B2F997F11FC781-054E306228","TEST-059515B2F997F11FC781-65BCA1FC25","TEST-059515B2F997F11FC781-R149-01","TEST-059515B2F997F11FC781-R149-02"]
referenced_requirement_ids: ["F14","F15","F36","P099"]
prior_document_sha256: "2fbb9b1588e264162fd188850e464bd31cba49c700021ee237d8d517f8add419"
source_revision: "Rev145"
coverage_status: "R149 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "301f8691410ee43c3a68438e23e094dc24380be9b595550b1a3d40eb53e624be"
paired_requirement_tests: [{"requirement":"REQ-059515B2F997F11FC781-R149-01","test":"TEST-059515B2F997F11FC781-R149-01","status":"NotRun"},{"requirement":"REQ-059515B2F997F11FC781-R149-02","test":"TEST-059515B2F997F11FC781-R149-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-schema/src/constraint.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-schema/src/constraint.rs` · **Owner:** [schema authority](../../../docs/implementation/crates/schema.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F15](../../../docs/implementation/features/F15.md), [F36](../../../docs/implementation/features/F36.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bound row images, staged effects and constraint descriptor → validation request and dependency set for commit.

This file operates inside the schema boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Evaluate deterministic CHECK under three-valued logic, SQL UNIQUE null default, MATCH SIMPLE and parent-side reference checks against authoritative state.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Return scoped definite constraint refusal or serialization retry when concurrent evidence changes, without disclosing hidden keys.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** CHECK amount greater than zero rejects zero and permits UNKNOWN on NULL, while parent deletion races cannot produce an orphan.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Pinned catalog and schema compatibility (R080)

For MATCH SIMPLE, any NULL in a composite reference avoids parent lookup; otherwise use the complete normalized key. Parent removal participates in reverse-reference conflict protection. Verify parent deletion competing with child insert cannot publish an orphan.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-057](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-057).

Unique identity enforcement compares typed canonical keys with the owning uniqueness rules at the write decision. Absence from a lagging derived index is not proof of uniqueness. Interleave two transactions attempting the same key under different documents; only an eligible winner publishes, while duplicated DISTINCT display labels alone are not identity.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input QualifiedSchemaRule, candidate row and pinned comparison context; output typed validated dependency or refusal, not commitment. Bind rule ID/version and role coverage; evaluate only profile-approved semantics and submit cross-record validation to authoritative decision. Fixture: NOT NULL fails explicit Null; default insertion for omitted input must not mask a failed constraint.

## Paired interface R093 · Q11

[Integration rule Q11](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q11) · [Counterpart](../../../crates/samueldb-catalog/src/validation.contract.md).

Q11 consumer of bound descriptor evidence. Match rule ID/revision and candidate schema/cut before evaluating selected constraint; refuse unsupported/nonqualified extra constraint semantics in D1C. Fixture: accepted descriptor with non-null PK does not accept a Null key; first profile still refuses unqualified extra uniqueness checks.

## Implementation acceptance R094-QUERY-05

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A05 no default substitution. In qualified local typed mode, submit id as typed Integer and later as Null under a nonnullable primary field, with identical approved scope. First passes required field validation; second refuses designation as key before preview result or publish. Keep validation witness scoped to descriptor revision; a handle cannot pass a changed rule or admit unsupported D1C CHECK through the wider schema façade.

## End-to-end schedule R102-N02-2

[Implementation schedule N02](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n02) · [Step 1](../../../crates/samueldb-schema/src/schema_version.contract.md#end-to-end-schedule-r102-n02-1) · [Step 3](../../../examples/relational/src/main.contract.md#end-to-end-schedule-r102-n02-3). Documentary acceptance only; not executed.

N02 role 2/3 · Bind verified non-null child references to that exact schema context. Control valid candidate (20,8); exercise batch [(20,8),(21,9)] where absent parent 9 is proven under current authorized basis, so the batch must not publish even the first child. Under concurrent parent deletion after read, authority predicate/serialization check must prevent orphan, not treat parse-valid rows as valid commit.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For separately qualified G2 FK fixture record child-row candidates, authoritative parent membership, qualified constraint scope and atomic decision witness. Independent oracle allows [(20,8)] when parent 8 exists and rejects whole [(20,8),(21,9)] where absent parent 9 is verified. Partial child publication, unverifiable coverage treated as absent/present, or silently turning FK on in D1C blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Accept exact rule/type manifest and scoped read evidence through authorized caller, keeping same-record evaluation and dependency proposal separate from authoritative cross-record checking. Emit checked constraint evidence or typed refusal; transaction/catalog owner retains serialized effect decision. Missing required parent/unique cover must not be interpreted as false/present, and unavailable constraint semantics does not enable an implicit first-profile downgrade or extra provider edge.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

In optional qualified FK case proven visible parent 8 supports child reference 8 through transaction authority after commit-time validation. If parent 9 absence is proven, fail the whole candidate batch; if parent coverage is unknown, refuse rather than call it absent. Transaction owner abandons or revalidates original typed batch, releases owned provisional state and permits only an independently qualified retry, never a partial child publish.

## Master clause reconciliation R119 M09-006

[Pinned master clause M09-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L364-L364) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-006). Reviewed-partial; design only, runtime NotRun.

For separately qualified local FK, retain referenced stable identity and exact constraint revision across staged child rows. Same-cut membership evidence permits staging only; transaction owner revalidates parent visibility and conflicting parent deletion before atomic decision. Refuse unqualified cascade or distributed enforcement; immutable first D1C gains no additional constraint.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

G1-V has admitted field type, explicit Null/nonnullable and primary-key checks only; G2 FK/unique/CHECK/cascade behavior is later separately qualified. Require LV3 exact row checks and invalid typed input no-effect under shared owner before enabling baseline. Until additional FK proves at-cut typed parent, absence and conflict behavior, refuse its constraint mode; never skip it while claiming same-schema G1-V execution.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use pure type/rule metadata and scoped validation context on schema's allowed core/types/error edges. Transaction owner supplies authoritative read/conflict evidence for cross-row or optional FK checks and decides effect; schema must not depend on transaction implementation or create a parallel validation transaction. Missing qualified parent cover refuses or remains unresolved instead of treating parent as absent/present from cached bytes.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Separately enabled local G2 FK fixture parent keys 2,8, first child (20,8) valid; whole candidate batch adding (21,9) invalid with proven absent parent 9. Independent typed membership and decision trace assert atomic no child publication on failed batch. Missing parent coverage is separate refusal rather than proved absence; reviewer retains exact version/cut, parent conflict control and owner commit effect counters, explicitly no D1C FK gate expansion.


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
| Data model | L1: Rust contract: crates/samueldb-schema/src/constraint.rs | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L18: literal candidate | Review context |
| Compatibility | L27: Pinned catalog and schema compatibility (R080) | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-059515B2F997F11FC781-813FFB0E44 | 12 | requirement_group |
| REQ-059515B2F997F11FC781-6D2BA34116 | 17 | requirement_group |
| TEST-059515B2F997F11FC781-A2E94225D0 | 22 | evidence_group |
| TEST-059515B2F997F11FC781-054E306228 | 61 | evidence_group |
| TEST-059515B2F997F11FC781-65BCA1FC25 | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Given a qualified rule ID/version, pinned descriptor, candidate staged image and caller-supplied scoped authoritative read/conflict evidence, return local predicate validation, required dependency obligations or refusal. Do not fetch storage, schedule cascades, inspect foreign tenant data or decide commit. Transaction owns final cross-row checks under serialization.

Controlling and related design paths: [schema.md](../../../docs/implementation/crates/schema.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [221-p053-restricted-sql-constraints-dml.md](../../../docs/implementation/221-p053-restricted-sql-constraints-dml.md) · [validation.contract.md](validation.contract.md) · [type_descriptor.contract.md](../../samueldb-types/src/type_descriptor.contract.md) · [transaction.md](../../../docs/implementation/crates/transaction.md).

### Normative behaviour and paired verification

**REQ-059515B2F997F11FC781-R149-01.** MUST distinguish deterministic SQL CHECK Unknown caused by admitted nullable value semantics from unavailable fact, type error, denial or incomplete evidence. In separately qualified P053 immediate constraints permit TRUE and SQL Unknown for CHECK only; FALSE fails; NOT NULL remains independent. P053 only admits UNIQUE/FK on declared nonnull eligible fields; nullable uniqueness/FK/default/deferred/cascade semantics must not be activated by compiling this file.

**TEST-059515B2F997F11FC781-R149-01 (NotRun; verifies REQ-059515B2F997F11FC781-R149-01).** NotRun: under qualified P053 evaluate amount > Integer(0): Integer(4) TRUE passes; zero FALSE refuses; explicit admitted Null yields SQL Unknown and passes CHECK only if nullable. With NOT NULL enabled, Null refuses despite CHECK outcome. Revoke scope before reading amount: deny, not Unknown. Attempt nullable UNIQUE under P053 or CHECK operation in baseline G1-V: Unsupported; no staged effect.

**REQ-059515B2F997F11FC781-R149-02.** MUST keep cross-row uniqueness and FK RESTRICT proof at the write-decision owner. Capture exact constraint ID/version and typed key dependency plus complete caller-supplied parent/reverse-reference coverage; missing scope/cut or unproved parent presence is not absent or success. In a separately qualified broader G2 MATCH SIMPLE nullable mode, any Null component skips parent lookup only under that mode.

**TEST-059515B2F997F11FC781-R149-02 (NotRun; verifies REQ-059515B2F997F11FC781-R149-02).** NotRun: under enabled P053, race child insert referencing admitted parent key 41 against deletion of parent 41; independent serialized decision oracle asserts never both commits leave child orphan, evidence tied to actual cut. Remove parent coverage without changing cached bytes: return unresolved/refusal, not successful validation. Separately qualified G2 nullable composite (Integer(3),Null) MATCH SIMPLE skips lookup, whereas same declaration in P053 is unsupported; no silent fallback.

### Applicability and open decisions

No direct transaction/catalog/storage dependency, execution, durable receipt or SQL binder here. G1-V immutable typed shape checks and single-key semantics only; additional rule modes need profile and owner evidence.

**Open before D4:** Explicit qualified rule/operand representation, approved predicate evaluator and conflict predicate coverage remain open, including optional nullable-mode qualification; runtime races NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
