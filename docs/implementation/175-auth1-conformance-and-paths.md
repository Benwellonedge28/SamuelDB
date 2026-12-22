---
document_id: "SDB-DOC-B54199053F3A47E9E7A5"
title: "AUTH1 conformance and file plan"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/175-auth1-conformance-and-paths"
contract_level: 3
design_path: "docs/implementation/175-auth1-conformance-and-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "933a5efcedaf310d19d9ed3e715f822645f59864f1b7c35824ff6f3127c03d08"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2190e741e5b49ccbf97c86be7fc262257370497d461bce90b6720a4f60d9efb5"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# AUTH1 conformance and file plan

**Design only; no engine or provider qualification.** Use synthetic tenants, role graphs, versioned claims and explicit barriers. The scalar logic and serial ordering examples have a small independent oracle; integrated provider, adapter and transaction fault tests are separate release gates.

| ID | Setup | Required outcome |
|---|---|---|
| A01 | Role grants read; matching verified deny | Deny regardless of rule order. |
| A02 | True permit; deny condition depends on unavailable required fact | Deny; caller-supplied replacement does not repair provenance. |
| A03 | Optional verified-absent attribute tested by Exists | False, unlike unavailable required fact. |
| A04 | Scope for tenant A requests tenant B's known operation ID | Nondisclosing refusal; no receipt payload. |
| A05 | Unrelated statement False AND Unknown versus True OR Unknown | False versus True; avoid language null truth coercion. |
| A06 | Field granted Masked projection, not raw filter/order/group | Representation is tagged Masked; deny unsupported search and ordering. |
| A07 | Outer join's only right-side match is denied | Authorized left row null-extends when join itself is authorized. |
| A08 | Updated row moves outside writable policy | Entire mutation aborts, even if old image allowed. |
| A09 | Revoke after private query buffer but before output gate | Nothing admitted; do not trim after ranking. |
| A10 | Commit admitted, revocation then receipt lookup | Effect remains committed; receipt independently refused. |
| A11 | Revoke then regrant during stream | Epoch advances twice; old grant and old cursor authority cannot resume. |
| A12 | Durable policy/operation admission indeterminate | Do not accept later protected effects behind a guessed order. |

Runtime gate: permute rule order and query plan alternatives; run isolated bad-claim, expiry, exhausted-role-graph and storage/authority failure fixtures; inject restart after durable marker and before grant invalidation; order cancellation and revocation against commit, output admission and stream replay. Validate provider equivalence and every adapter, including SDK, SDL/SQL, indexes, admin, backup/restore, explain, costs/diagnostics and CDC. Verify scoped logs and resource release. Timing/traffic isolation and cross-node linearizability need their own evidence. Keep the case IDs stable as later profiles are added.

| Planned Rust path | Owner | Companion and responsibility |
|---|---|---|
| `crates/samueldb-security/src/policy_expression.rs` | security | [Sibling contract](../../crates/samueldb-security/src/policy_expression.contract.md). Evaluate only typed bounded logical predicates over verified provenance; enforce fail-closed Unknown and unordered deny precedence. |
| `crates/samueldb-security/src/policy_fence.rs` | security | [Sibling contract](../../crates/samueldb-security/src/policy_fence.contract.md). Track effective policy and fact generation; give authorized bounded response gate or typed refusal without exposing old grants. |
| `crates/samueldb-query/src/execution/policy_barrier.rs` | query | [Sibling contract](../../crates/samueldb-query/src/execution/policy_barrier.contract.md). Preserve row authorization and field-use rights before user operators and masking. Qualify or refuse plan pushdown. |
| `tests/fault/live_authorization.rs` | testkit | [Sibling contract](../../tests/fault/live_authorization.contract.md).  Exercise atomic effects, response admission and stream revocation with synthetic context and deterministic schedules. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L20: literal candidate | Review context |
| Ownership | L20: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L20: literal candidate | Review context |
| Behaviour | L20: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L20: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L20: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L20: literal candidate | Review context |
| Testing | L3: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L20: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
