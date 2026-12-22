---
document_id: "SDB-DOC-5A939DC263AA481C90E9"
title: "Rust contract: crates/samueldb-model/src/relational/constraint.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 155
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/relational/constraint.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/relational/constraint.contract.md"
implementation_path: "crates/samueldb-model/src/relational/constraint.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5A939DC263AA481C90E9-9E73E878F3","REQ-5A939DC263AA481C90E9-53D0C7ED15","REQ-5A939DC263AA481C90E9-R153-01","REQ-5A939DC263AA481C90E9-R153-02","REQ-5A939DC263AA481C90E9-R155-01"]
test_ids: ["TEST-5A939DC263AA481C90E9-2B1D6194EB","TEST-5A939DC263AA481C90E9-DD428E1A35","TEST-5A939DC263AA481C90E9-22A07474D5","TEST-5A939DC263AA481C90E9-R153-01","TEST-5A939DC263AA481C90E9-R153-02","TEST-5A939DC263AA481C90E9-R155-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P053","P099"]
prior_document_sha256: "11fbab22aaffaf8276b31bc1a7eb199d426e6e6b55a963db631a0bc5f5325407"
source_revision: "Rev145"
coverage_status: "R155 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3d0fa053c6eb2e39bdd6435909a1bc904b21fdda7d23e6ad471aa4847b7367d5"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-5A939DC263AA481C90E9-9E73E878F3","REQ-5A939DC263AA481C90E9-53D0C7ED15"],"dependency":["TEST-5A939DC263AA481C90E9-22A07474D5"],"verification":["TEST-5A939DC263AA481C90E9-22A07474D5"]}}
paired_requirement_tests: [{"requirement":"REQ-5A939DC263AA481C90E9-R153-01","test":"TEST-5A939DC263AA481C90E9-R153-01","status":"NotRun"},{"requirement":"REQ-5A939DC263AA481C90E9-R153-02","test":"TEST-5A939DC263AA481C90E9-R153-02","status":"NotRun"},{"requirement":"REQ-5A939DC263AA481C90E9-R155-01","test":"TEST-5A939DC263AA481C90E9-R155-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-model/src/relational/constraint.rs

**Revision 042 P053:** [Candidate refinement](../../../../docs/implementation/221-p053-restricted-sql-constraints-dml.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/relational/constraint.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed fields, identity and catalog epoch → qualified descriptor/evolution or projected value

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check scope/types/defaults/constraints and attach catalog epoch; descriptor does not publish core decision

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StaleSchema or ConstraintViolation before change

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Rename preserves identity while incompatible schema/provider refuses silent retyping
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

Bind constraint ID, dependency revisions, SQL truth/NULL rules and authoritative resource covers under the same catalog version as the candidate row. A changed semantic CHECK with the same name and shape invalidates prior acceptance. Cross-row uniqueness must be decided against the authoritative write view, not a cached projection or an unqualified index miss.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-007](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-007), [M09-008](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-008).

Under qualified local SQL semantics, pin unique-key equality and declared NULL treatment; do not borrow query predicate truth as key equality. For a SQL CHECK, evaluate the bound pure typed predicate: FALSE violates, TRUE passes, SQL UNKNOWN is non-violating, and evaluator failure refuses. A bound NULL producing UNKNOWN is not evidence of an evaluator error; CHECK support is not inferred for unqualified graphs or adapters.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M01-015](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-015).

Business applications use typed constraints, exact numeric carriers and admitted isolation without importing accounting rules. Fixture verifies unique identity and enforced relation at one cut; a business rule such as posting balance remains application responsibility and neither inferred from database metadata nor required for generic admission.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BuildRowConstraintEvidence takes typed before/after images, named immediate/deferred constraint plan and pinned transaction basis. Distinguish deterministic row validation from FK/uniqueness evidence requiring authoritative state and scope; publish no row until transaction authority checks its own predicates/decision. Fixture MATCH SIMPLE with one Null composite operand needs no parent check, but two non-null values must probe the whole key domain; an unauthorized parent cannot be treated as an assumed successful match.

## Paired interface R091 · G09

[Integration rule G09](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g09) · [Counterpart](../../../../crates/samueldb-model/src/relational/row.contract.md).

G09 ← crates/samueldb-model/src/relational/row.contract.md. GatherConstraintEvidence(stagedCompleteImage,qualifiedConstraintSet,transactionBasis) separates row-shape acceptance from state-dependent key/FK consistency and supplies owner recheck evidence, not a commit. Fixture concurrent child insert and parent deletion cannot both commit when they would create an orphan; build predicate or equivalent serialization dependency and let the transaction decide.

## Implementation acceptance R096-MODEL-09

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

Use a qualified deterministic CHECK amount≥0 under nullable SQL constraint semantics: −1 fails, 0 passes, Null yields UNKNOWN and does not fail this CHECK. Separate CHECK from NOT NULL admission (which still refuses explicit Null if declared). Constraint evaluation failure/refusal cannot advance writer overlay for candidate, and runtime denial cannot become UNKNOWN.

## End-to-end schedule R101-N04-3

[Implementation schedule N04](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n04) · [Step 1](../../../../crates/samueldb-model/src/relational/table.contract.md#end-to-end-schedule-r101-n04-1) · [Step 2](../../../../crates/samueldb-model/src/relational/column.contract.md#end-to-end-schedule-r101-n04-2). Documentary acceptance only; not executed.

N04 role 3/3 · Named deterministic CHECK v≥0 sees Null as UNKNOWN and permits under declared SQL CHECK semantics, while v=−1 yields FALSE and refuses. Do not generalize constraint profile availability to D1C. Interrupt or change transaction basis before authoritative decision: constraint evidence alone cannot claim commit; old visible root remains, writer owns final recheck and cleanup.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Under R101-N04's separately qualified SQL constraint mode, compare actual CHECK outcome v≥0 with independent three-valued oracle: Null→UNKNOWN permitted for this CHECK, −1→FALSE failed. Evidence must distinguish type CHECK from NOT NULL and owner commit; conflict/cancel before authoritative decision cannot yield commit or leave partial row. Inferring G1-V/D1C support from this gate blocks qualification.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Consume exact typed row effects, stable named constraint context and staged base dependencies from schema/transaction caller. Perform logical predicate checks under the qualified profile, emit state-dependent FK/unique evidence obligations for the owner to recheck, and never publish directly. Missing dependent visibility/qualified constraint mode blocks acceptance; G1-V/D1C cannot inherit G2 constraint semantics from this seam.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

For qualified SQL CHECK, FALSE refuses and UNKNOWN may pass the CHECK but cannot pass a separate NOT NULL requirement. State-dependent unique/FK evidence that stales or is denied is not UNKNOWN: stop proposal/decision and retain prior visible row state. Release private validation work; retry with fresh base and complete authorized predicates rather than best-effort commit or inferring FK success from prior shape validation.

## Master clause reconciliation R120 M09-007

[Pinned master clause M09-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L365-L365) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-007). Reviewed-partial; design only, runtime NotRun.

For qualified G2 unique constraints stage checks over authoritative candidate effects and relevant committed state, not just derived index key existence. Two concurrent insertions of the same exact non-null key cannot both publish even if an earlier index read returned empty for both. Preserve declared comparator and NULL semantics through serialized recheck; without qualified predicate/decision evidence, refuse or retry, never certify uniqueness by a partial cache or implicit text coercion.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later G2 constraint-qualified mode beyond first G1-V/D1C primary typing: exact state-dependent unique/FK or deterministic CHECK proof plus authoritative revalidation is required before effect publication. Denial or missing proof cannot become SQL UNKNOWN or apparent passing check. Exit after qualified CHECK/NULL controls, concurrent FK deletion/insert serialization and rollback evidence under [06 catalog schema and constraints](../../../../docs/implementation/06-catalog-schema-and-constraints.md); first profiles remain narrow.

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use declared types/schema/catalog/core/error routes for scoped logical row and named constraint semantics. Pass predicates and expected versions to caller's owner decision; do not import index, storage or transaction to manufacture commit-time proof. Missing coherent authoritative state or concurrent-change witness cannot be treated as CHECK UNKNOWN or unique/FK success; unsupported constraint stops staged effect.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-CHECK-UNKNOWN: in separately qualified G2 CHECK v>1 on nullable field, v=Null yields UNKNOWN and CHECK passes, v=1 yields FALSE and refuses. A simultaneous NOT NULL constraint still rejects Null first where required. Independent truth table and owner stage/decision evidence distinguish constraint qualification from commit; canceled prepublication row leaves visible state unchanged and does not qualify first-profile extra CHECK.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L29: Model façade, authority and relational binding (R082) | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L49: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L81: Failure decisions R114 | Review section |
| Serialization | L55: literal candidate | Review context |
| Compatibility | L93: Release qualification relevance R125 | Review section |
| Observability | L69: Implementation sign-off evidence R106 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5A939DC263AA481C90E9-9E73E878F3 | 14 | requirement_group |
| REQ-5A939DC263AA481C90E9-53D0C7ED15 | 19 | requirement_group |
| TEST-5A939DC263AA481C90E9-2B1D6194EB | 24 | evidence_group |
| TEST-5A939DC263AA481C90E9-DD428E1A35 | 69 | evidence_group |
| TEST-5A939DC263AA481C90E9-22A07474D5 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L46–51, Implementation handoff R087; L50: BuildRowConstraintEvidence takes typed before/after images, named immediate/deferred constraint plan and pinned transaction basis. Distinguish deterministic row validation from FK/uniqueness evidence requiring authoritative state and scope; publish no row until transaction authority checks its own predicates/decision. Fixture MATCH SIMPLE with one Null composite operand needs no parent check, but two non-null values must probe the whole key domain; an unauthorized parent cannot be treated as an  […] | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Check scope/types/defaults/constraints and attach catalog epoch; descriptor does not publish core decision; existing IDs REQ-5A939DC263AA481C90E9-9E73E878F3, REQ-5A939DC263AA481C90E9-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L100–105, Dependency and authority boundary R130; L104: Use declared types/schema/catalog/core/error routes for scoped logical row and named constraint semantics. Pass predicates and expected versions to caller's owner decision; do not import index, storage or transaction to manufacture commit-time proof. Missing coherent authoritative state or concurrent-change witness cannot be treated as CHECK UNKNOWN or unique/FK success; unsupported constraint stops staged effect.; existing IDs TEST-5A939DC263AA481C90E9-22A07474D5 | Review applicability and completeness |
| Failure/recovery | L82–87, Failure decisions R114; L86: For qualified SQL CHECK, FALSE refuses and UNKNOWN may pass the CHECK but cannot pass a separate NOT NULL requirement. State-dependent unique/FK evidence that stales or is denied is not UNKNOWN: stop proposal/decision and retain prior visible row state. Release private validation work; retry with fresh base and complete authorized predicates rather than best-effort commit or inferring FK success from prior shape validation. | Review applicability and completeness |
| Acceptance evidence | L106–112, Implementation evidence packet R134; L110: V134-CHECK-UNKNOWN: in separately qualified G2 CHECK v>1 on nullable field, v=Null yields UNKNOWN and CHECK passes, v=1 yields FALSE and refuses. A simultaneous NOT NULL constraint still rejects Null first where required. Independent truth table and owner stage/decision evidence distinguish constraint qualification from commit; canceled prepublication row leaves visible state unchanged and does not qualify first-profile extra CHECK.; existing IDs TEST-5A939DC263AA481C90E9-22A07474D5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-5A939DC263AA481C90E9-9E73E878F3, REQ-5A939DC263AA481C90E9-53D0C7ED15 and existing verification identifiers TEST-5A939DC263AA481C90E9-22A07474D5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped table constraint and staged typed mutations → logical constraint evidence. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [06-catalog-schema-and-constraints.md](../../../../docs/implementation/06-catalog-schema-and-constraints.md) · [415-r084-master-authority-and-boundary-audit.md](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [422-r091-paired-failure-and-release-review.md](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [461-r130-complete-dependency-and-authority-register.md](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md) · [row.contract.md](row.contract.md).

### Normative behaviour and paired acceptance

**REQ-5A939DC263AA481C90E9-R153-01.** MUST verify constraints against authoritative transaction view not isolated row guesses

**TEST-5A939DC263AA481C90E9-R153-01 (NotRun; verifies REQ-5A939DC263AA481C90E9-R153-01).** Stage child with parent P inserted in same qualified transaction; valid shared view accepts; replacing P by missing ID refuses. (NotRun).

**REQ-5A939DC263AA481C90E9-R153-02.** MUST preserve all-or-nothing owner decision when concurrent changes undermine proof

**TEST-5A939DC263AA481C90E9-R153-02 (NotRun; verifies REQ-5A939DC263AA481C90E9-R153-02).** Stage child while another transaction removes referenced parent; no final dangling relationship may commit, do not report logical precheck as commit. (NotRun).

### Applicability and remaining decisions

Only separately supported relational constraints. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish scoped table constraint and staged typed mutations under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 155 — G1-V semantic reconciliation

Under G1-V the only relational shape constraints are admitted exact type, explicit field nullability and one stable primary key agreeing with the separate canonical key. There is exactly one visible record per primary key; an ordinary Put on an existing key is a full replacement, not insert-only uniqueness rejection. Additional UNIQUE (other than primary identity), FK, CHECK, DEFAULT, cascade or schema evolution require separately qualified profiles. Refuse unsupported constraints at descriptor admission, not by skipping them during Put. All actual effect decisions belong to the coordinator.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [73-d1c-rows-keys-and-reads.md](../../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [constraint.contract.md](../../../samueldb-schema/src/constraint.contract.md) · [row.contract.md](row.contract.md).

**REQ-5A939DC263AA481C90E9-R155-01.** MUST allow full replacement for existing primary key while preserving unique visible identity and refusing additional unqualified constraints.

**TEST-5A939DC263AA481C90E9-R155-01 (NotRun; verifies REQ-5A939DC263AA481C90E9-R155-01).** NotRun: G1-V relation id Integer primary, v Text; Put(7,[7,"first"]), commit, then Put(7,[7,"next"]), commit. Fresh Get returns next and Scan contains exactly one row for 7; old eligible reader retains first. Attempt schema with extra CHECK/FK; reject before create publication.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.
