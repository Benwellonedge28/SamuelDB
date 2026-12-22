---
document_id: "SDB-DOC-798803300106AB540985"
title: "Rust contract: crates/samueldb-ingestion/src/validation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 165
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-ingestion/src/validation.rs"
contract_level: 4
design_path: "crates/samueldb-ingestion/src/validation.contract.md"
implementation_path: "crates/samueldb-ingestion/src/validation.rs"
parent_contract: "docs/implementation/crates/ingestion.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-798803300106AB540985-813FFB0E44","REQ-798803300106AB540985-6D2BA34116","REQ-798803300106AB540985-R154-01","REQ-798803300106AB540985-R154-02","REQ-798803300106AB540985-R165-01"]
test_ids: ["TEST-798803300106AB540985-A2E94225D0","TEST-798803300106AB540985-E56B962EE5","TEST-798803300106AB540985-5A1D7819C5","TEST-798803300106AB540985-R154-01","TEST-798803300106AB540985-R154-02","TEST-798803300106AB540985-R165-01"]
referenced_requirement_ids: ["F36","F37","F61"]
prior_document_sha256: "266bc5299836a845cfccd720fda34b3bc6590979ac8e9e5ad281a5ff98fdd498"
source_revision: "Rev145"
coverage_status: "R165 remaining owner-contract review; scoped readiness dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "db1b98c654940d937bc4411c06811b0c123958550cb2bb75190c10b1c79cbe8b"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-798803300106AB540985-813FFB0E44","REQ-798803300106AB540985-6D2BA34116"],"dependency":["TEST-798803300106AB540985-5A1D7819C5"],"verification":["TEST-798803300106AB540985-5A1D7819C5"]}}
paired_requirement_tests: [{"requirement":"REQ-798803300106AB540985-R154-01","test":"TEST-798803300106AB540985-R154-01","status":"NotRun"},{"requirement":"REQ-798803300106AB540985-R154-02","test":"TEST-798803300106AB540985-R154-02","status":"NotRun"},{"requirement":"REQ-798803300106AB540985-R165-01","test":"TEST-798803300106AB540985-R165-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-ingestion/src/validation.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-ingestion/src/validation.rs` · **Owner:** [ingestion authority](../../../docs/implementation/crates/ingestion.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F36](../../../docs/implementation/features/F36.md), [F37](../../../docs/implementation/features/F37.md), [F61](../../../docs/implementation/features/F61.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded typed source row, registered parser rules and approved target mapping → exact normalized row or scoped rejected-record diagnosis.

This file operates inside the ingestion boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate format/precision/timezone explicitly without ambient inference, and write redacted quarantine evidence separate from accepted rows.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidPrecision, InvalidTimestamp or ScopeDenied prevents malformed input from becoming a rounded or guessed row.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Accept qualified exact 1.25 and reject an unrepresentable precision or ambiguous timestamp without logging raw private field content.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Interrupted exact range import (R073)

For first strict checkpointed import, every admitted source ordinal is traversed exactly once under deterministic pure mapping and yields declared nonempty effects or fails the range. Seal ordered source ordinal, canonical input digest and intended effect digest. Reserve and validate disjoint target key intervals at plan admission; each effect must fall in its assigned interval and satisfy existing constraints. No timing-based cross-range winner.

## Source-stable ingest and extraction (R081)

Pin parser edition, mapping and exact destination descriptor. Distinguish structural source errors, exact conversion refusal and constraint failure owned by transaction. An input such as local time without the required explicit offset does not become valid through host timezone defaults; quarantine only policy-authorized redacted evidence.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ValidateRange accepts exact ordered range evidence, frozen parser/mapper and typed target descriptors. Validate scalar representations and codec context before staging; no implicit timezone or decimal conversion. Distinguish malformed, typed incompatible, missing coverage and unpermitted disclosure. Given one valid row and one malformed final row, atomic mode publishes neither; permitted quarantine exposes only sanitized evidence.

## Paired interface R091 · M14

[Integration rule M14](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m14) · [Counterpart](../../../crates/samueldb-ingestion/src/source.contract.md).

M14 consumer of ingestion/src/source: validate bounded exact source extent and pinned mapping before converting individual records, maintaining separate malformed structure, inadequate resources and authority failure. Implicit local timezone or numeric downgrade cannot rescue incompatible required fields. Fixture one of two records lacks required timezone: atomic mode cannot publish first as a normal partial import.

## Implementation acceptance R097-ROOT-24

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D24. Under pinned exact parser and mapping accept complete typed row with independently verified units/time basis when required. Another syntactically valid row uses offset-free ambiguous local time while explicit timezone/profile forbids inference; refuse before staging that row, recording approved redacted reason and source position evidence. Whole atomic fixture cannot present an accepted partial result based on first row. Environment clock/timezone must not alter outcome.

## End-to-end schedule R100-T08-1

[Implementation schedule T08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t08) · [Step 2](../../../crates/samueldb-ingestion/src/media_stage.contract.md#end-to-end-schedule-r100-t08-2) · [Step 3](../../../crates/samueldb-ingestion/src/media_extract_job.contract.md#end-to-end-schedule-r100-t08-3). Documentary acceptance only; not executed.

T08 · Step 1 of 3. In a separately qualified typed media ingest path, validate a staged metadata row against its registered schema and approved parser context. Reject an undeclared time zone instead of inferring process local time; positive control carries an explicitly allowed timestamp and scoped source reference.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-T08 feed otherwise identical metadata rows, one with explicitly allowed zone and one unresolved. Assert the oracle on exact accepted typed time and independent accepted/quarantine counters; change process local zone to verify no ambient repair. A safe public rejection supplies no raw media or unauthorized provenance in user-visible diagnostic evidence.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Accept bounded data only from the pinned source/parser contract and the exact declared target mapping. Check precision, timezone and canonical types before handing the typed row or redacted quarantine disposition to the pipeline. No ambient inference or silent value coercion is allowed, and a validation result cannot grant batch publication.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A bounded input whose exact precision, time context and representation satisfy the pinned target mapping can return a typed row; unsupported coercion or unknown timezone yields only the agreed redacted quarantine/refusal, not an invented value. Release validation scratch on failure or cancellation. Retry against immutable bytes and a separately approved exact mapping, with publication still owned by the batch transaction authority.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/394-r058-ingestion-time-contract.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Retain the approved timestamp mapping and its exact time context as validation evidence before yielding a typed record. Ambiguous civil time or missing context is a refusal or admitted redacted quarantine, not a guessed conversion from the connector host's timezone. Preserve source lineage without exposing rejected field values in public evidence, and leave publication to the batch owner.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

The named logical-ingestion profile needs independently checked exact typing, declared time context and authorized redacted quarantine evidence. Implicit timezone invention or precision narrowing accepted as an ordinary typed row blocks release. Disable the affected mapping path while retaining independently qualified input modes; requalify the actual source schema, exact context and target mapping without relaxing the semantic rules.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume exact allowed schema/model validation and approved resource scope with the source mapping, not direct numeric/timezone or host data shortcuts. Validation produces a typed row or safe rejection; transaction owns any final publication. Unknown exact time context, incompatible precision or incomplete mapping refuses rather than consulting ambient time or coercing input to pass staging.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Compare a declared time mapping with explicit unambiguous offset to a record containing an ambiguous local timestamp under a mapping without applicable context. Only the former can produce a typed candidate; the latter yields scoped redacted rejection, no guessed offset or target effect. Retain private input/mapping identifiers, sanitized reason and downstream stage/publication counters.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R116 | Review section |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L83: Release qualification relevance R125 | Review section |
| Observability | L59: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: Source-stable ingest and extraction (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-798803300106AB540985-813FFB0E44 | 12 | requirement_group |
| REQ-798803300106AB540985-6D2BA34116 | 17 | requirement_group |
| TEST-798803300106AB540985-A2E94225D0 | 22 | evidence_group |
| TEST-798803300106AB540985-E56B962EE5 | 59 | evidence_group |
| TEST-798803300106AB540985-5A1D7819C5 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/ingestion.md](../../../docs/implementation/crates/ingestion.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R087; L40: ValidateRange accepts exact ordered range evidence, frozen parser/mapper and typed target descriptors. Validate scalar representations and codec context before staging; no implicit timezone or decimal conversion. Distinguish malformed, typed incompatible, missing coverage and unpermitted disclosure. Given one valid row and one malformed final row, atomic mode publishes neither; permitted quarantine exposes only sanitized evidence. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate format/precision/timezone explicitly without ambient inference, and write redacted quarantine evidence separate from accepted rows.; existing IDs REQ-798803300106AB540985-813FFB0E44, REQ-798803300106AB540985-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R128; L94: Consume exact allowed schema/model validation and approved resource scope with the source mapping, not direct numeric/timezone or host data shortcuts. Validation produces a typed row or safe rejection; transaction owns any final publication. Unknown exact time context, incompatible precision or incomplete mapping refuses rather than consulting ambient time or coercing input to pass staging.; existing IDs TEST-798803300106AB540985-5A1D7819C5 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R116; L76: A bounded input whose exact precision, time context and representation satisfy the pinned target mapping can return a typed row; unsupported coercion or unknown timezone yields only the agreed redacted quarantine/refusal, not an invented value. Release validation scratch on failure or cancellation. Retry against immutable bytes and a separately approved exact mapping, with publication still owned by the batch transaction authority. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R134; L100: Compare a declared time mapping with explicit unambiguous offset to a record containing an ambiguous local timestamp under a mapping without applicable context. Only the former can produce a typed candidate; the latter yields scoped redacted rejection, no guessed offset or target effect. Retain private input/mapping identifiers, sanitized reason and downstream stage/publication counters.; existing IDs TEST-798803300106AB540985-5A1D7819C5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-798803300106AB540985-813FFB0E44, REQ-798803300106AB540985-6D2BA34116 and existing verification identifiers TEST-798803300106AB540985-5A1D7819C5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bounded typed row plus registered parser rules and approved mapping -> exact normalized row or scoped rejection.

Controlling and related design paths: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [import.contract.md](import.contract.md) · [source.contract.md](source.contract.md).

### Normative behaviour and paired acceptance

**REQ-798803300106AB540985-R154-01.** Validation MUST preserve explicit numeric scale/precision and reject unapproved rounding.

**TEST-798803300106AB540985-R154-01 (NotRun; verifies REQ-798803300106AB540985-R154-01).** NotRun: Map 1.250 to target exact scale-two without approved scale policy; no silently changed row accepted.

**REQ-798803300106AB540985-R154-02.** Validation MUST refuse ambiguous timestamp interpretation without approved timezone and avoid raw field disclosure.

**TEST-798803300106AB540985-R154-02 (NotRun; verifies REQ-798803300106AB540985-R154-02).** NotRun: Supply ambiguous wall time with private row sentinel; reject timestamp and diagnostics omit sentinel.

### Applicability and remaining decisions

Parser validation not schema authority or destination commit; errors scoped to rejected evidence.

**Open before D4:** Exact parser fixtures, precision oracle and quarantine controls remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [154-multimodal-ingestion-and-range-integrity.md](../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [159-media-extract1-job-and-admission.md](../../../docs/implementation/159-media-extract1-job-and-admission.md) · [394-r058-ingestion-time-contract.md](../../../docs/implementation/394-r058-ingestion-time-contract.md).

**REQ-798803300106AB540985-R165-01.** Normalization MUST retain absent, explicit null, exact zero and malformed fields as distinct states, allowing defaults only under the exact admitted mapping on applicable absent fields; malformed text remains rejected redacted evidence.

**TEST-798803300106AB540985-R165-01 (NotRun; verifies REQ-798803300106AB540985-R165-01).** NotRun: Four otherwise identical rows have absent amount, NULL, decimal 0 and invalid 'zero'; only absent may select authorized default, other states cannot share its normalization.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
