---
document_id: "SDB-DOC-7D30A7BF40AFC0714144"
title: "Implementation contract: samueldb-migration"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 173
status: "draft"
implementation_status: "not-assessed"
component: "migration"
contract_level: 2
design_path: "docs/implementation/crates/migration.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["ingestion","backup","catalog","security","transaction","core","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-7D30A7BF40AFC0714144-R154-01","REQ-7D30A7BF40AFC0714144-R154-02","REQ-7D30A7BF40AFC0714144-R173-01"]
test_ids: ["TEST-7D30A7BF40AFC0714144-D6BBFF85DF","TEST-7D30A7BF40AFC0714144-R154-01","TEST-7D30A7BF40AFC0714144-R154-02","TEST-7D30A7BF40AFC0714144-R173-01"]
referenced_requirement_ids: ["F27","F36","F58"]
prior_document_sha256: "8007bc37f8350b9bca538a721ef054ca57c4a0509823e228bd880d07a6574c80"
source_revision: "Rev145"
coverage_status: "R173 AP1 structural verification and closed-scope evidence; exact wire/build registry held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "df49eab1811f34a039c7fa8c07540c83fada85f420a86687577beed91c5e601d"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-7D30A7BF40AFC0714144-D6BBFF85DF"],"dependency":["TEST-7D30A7BF40AFC0714144-D6BBFF85DF"],"failure":["TEST-7D30A7BF40AFC0714144-D6BBFF85DF"],"verification":["TEST-7D30A7BF40AFC0714144-D6BBFF85DF"]}}
paired_requirement_tests: [{"requirement":"REQ-7D30A7BF40AFC0714144-R154-01","test":"TEST-7D30A7BF40AFC0714144-R154-01","status":"NotRun"},{"requirement":"REQ-7D30A7BF40AFC0714144-R154-02","test":"TEST-7D30A7BF40AFC0714144-R154-02","status":"NotRun"},{"requirement":"REQ-7D30A7BF40AFC0714144-R173-01","test":"TEST-7D30A7BF40AFC0714144-R173-01","status":"NotRun"}]
---

# Implementation contract: samueldb-migration

**Revision 016 optional adoption:** [archive-format](archive-format.md) may be a direct dependency for first-party AP1 byte verification when qualified. Migration retains destination authorization, reconciliation, staging and publication.

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** MigrationPlan,SchemaMap,CutoverState,ReconciliationReport.
**Behavior:** Compare stage/schema and exact receipts, fence source before release. No irreversible publish without tested rollback scope.
**Allowed direct internal dependencies:** [ingestion](ingestion.md), [backup](backup.md), [catalog](catalog.md), [security](security.md), [transaction](transaction.md), [core](core.md), [error](error.md).
**Feature work:** [F27](../FEATURE-REGISTER.md#f27), [F36](../FEATURE-REGISTER.md#f36), [F58](../FEATURE-REGISTER.md#f58).
**Authority contracts:** [11-backup-migration-ops](../11-backup-migration-ops.md).

## Acceptance and failure handling
Kill before/after cut, preserve audit/outcome and synthetic Vimbai parity.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-migration/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-migration/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-migration/src/migration.rs` | **migration:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-migration/src/planner.rs` | **planner:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-migration/src/validator.rs` | **validator:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-migration/src/executor.rs` | **executor:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-migration/src/rollback.rs` | **rollback:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-migration/src/compatibility.rs` | **compatibility:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Scope | L9: literal candidate | Review context |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L18: Planned source and manifests | Review section |
| Dependencies | L10: literal candidate | Review context |
| Data model | L9: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L9: literal candidate | Review context |
| State management | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L9: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L14: Acceptance and failure handling | Review section |
| Reliability | L14: Acceptance and failure handling | Review section |
| Recovery | L9: literal candidate | Review context |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L16: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L14: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L14: Acceptance and failure handling | Review section |
| Traceability | L18: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L14: Acceptance and failure handling | Review section |
| Open issues | L16: literal candidate | Review context |
| References | L18: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-7D30A7BF40AFC0714144-D6BBFF85DF | 14 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `ingestion`, `backup`, `catalog`, `security`, `transaction`, `core`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L8–14, Inputs, outputs and ownership; L9: **Export surfaces:** MigrationPlan,SchemaMap,CutoverState,ReconciliationReport.; existing IDs TEST-7D30A7BF40AFC0714144-D6BBFF85DF | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L8–14, Inputs, outputs and ownership; L9: **Export surfaces:** MigrationPlan,SchemaMap,CutoverState,ReconciliationReport.; existing IDs TEST-7D30A7BF40AFC0714144-D6BBFF85DF | Review applicability and completeness |
| Failure/recovery | L15–18, Acceptance and failure handling; L16: Kill before/after cut, preserve audit/outcome and synthetic Vimbai parity.; existing IDs TEST-7D30A7BF40AFC0714144-D6BBFF85DF | Review applicability and completeness |
| Acceptance evidence | L15–18, Acceptance and failure handling; L16: Kill before/after cut, preserve audit/outcome and synthetic Vimbai parity.; existing IDs TEST-7D30A7BF40AFC0714144-D6BBFF85DF | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Verified source/target, approved exact mapping and authorities -> migration plan, staged cutover and reconciliation evidence.

Controlling and related design paths: [Cargo.toml.contract.md](../../../crates/samueldb-migration/Cargo.toml.contract.md) · [executor.contract.md](../../../crates/samueldb-migration/src/executor.contract.md) · [rollback.contract.md](../../../crates/samueldb-migration/src/rollback.contract.md).

### Normative behaviour and paired acceptance

**REQ-7D30A7BF40AFC0714144-R154-01.** Migration MUST preserve source and destination lineage, documented precision and operation dispositions, not just aggregate counts.

**TEST-7D30A7BF40AFC0714144-R154-01 (NotRun; verifies REQ-7D30A7BF40AFC0714144-R154-01).** NotRun: Migrate equal row counts with changed decimal scale or duplicate receipt identity; reconciliation fails before cutover.

**REQ-7D30A7BF40AFC0714144-R154-02.** Migration MUST ensure transfer uses exact one writer authority and preserve acknowledged post-cut writes before reverse movement.

**TEST-7D30A7BF40AFC0714144-R154-02 (NotRun; verifies REQ-7D30A7BF40AFC0714144-R154-02).** NotRun: Crash after fence and before reply, then request rollback without target-only history; resolve original state and block unproved rollback.

### Applicability and remaining decisions

Migration owns cross-system coordination, not commit/fence, catalog or backup semantic authority.

**Open before D4:** Actual cross-version parity, interruption and rollback tests remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 173 — Portable archive structural verification

No new AP1 field, label, encoding, feature bit, digest domain, trust algorithm, graph edge, import activation or profile claim. Existing immutable source and unsigned structural boundary remain read-only; unavailable evidence stays explicit.

Controlling design references: [25-independent-archive-reader.md](../25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../27-portability-conformance-and-vectors.md) · [manifest.contract.md](../../../crates/samueldb-archive-format/src/ap1/manifest.contract.md).

**REQ-7D30A7BF40AFC0714144-R173-01.** Migration MUST leave AP1 typed import unsupported until independently qualified archive registry and logical evidence plus current destination authorization are all established; a structural-only report MUST NOT open a source runtime, stage destination rows, or activate archive-format dependency in the default cell.

**TEST-7D30A7BF40AFC0714144-R173-01 (NotRun; verifies REQ-7D30A7BF40AFC0714144-R173-01).** NotRun: Give a synthetic structurally intact AP1 inventory with matching content identities but missing complete typed registry and expected logical scope. Report unavailable input capability, no stage or rollback effect, and no alternative B1/H1 import attempt.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
