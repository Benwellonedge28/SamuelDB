---
document_id: "SDB-DOC-B4ABAB5E88281E06F859"
title: "Qualification matrix: verified contracts before advertised capabilities"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/189-parallel-profile-qualification-matrix"
contract_level: 3
design_path: "docs/implementation/189-parallel-profile-qualification-matrix.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "7837d5493047b7816fc8946951868940aec1109a8c55c04b99405e54d5cb1bee"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "568fa12932c1740bf5616b30e67dfaf852697677edb7e00f5b53f4385416ae43"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Qualification matrix: verified contracts before advertised capabilities

**Design only.** Revision 039 narrows three tracks into independently qualified candidate profiles. Final design closure and release qualification are separate. Verify candidate documents and contract pairs now; do not mark implementations, runtime tests, conformance claims or real providers as passed.

| Gate | Independent evidence required | Refusal if absent |
|---|---|---|
| Native policy syntax | Grammar/parser negative corpus, strict parameter types, typed lowering equivalence to AUTH1 truth/order, no self-grant or bypass through stale generation, audited transaction replay | Native surface disabled; existing qualified local AUTH1 path may remain, without alternate semantics |
| Pure functions | Canonical artifact/type validation, bounded interpretation, allocator/resource accounting, deterministic comparison over exact values, bit/limb work bound, no host-capability access, revoke-before-output and version/epoch replay | Disabled or explicit limit error; never use arbitrary extension or route data elsewhere |
| W1 binding | Exact byte goldens and split reads, canonical schema and negotiated compatibility, authenticated session/tenant binding, qualified Safe Rust transport dependencies and endpoint custody, credit and revoke cases | Selected profile not advertised; no downgrade to cleartext or anonymous operation |
| Integrated read | Independent reference verifies authorization before user operators, function invocation receives only permitted operands, wire admission ordered against revocation, no success payload after stale authority | Abort without unauthorized envelope |
| Integrated write | Durable transaction orders policy state/writer fence once; transport retry resolves original operation, and revocation cannot fabricate abort or bypass receipt visibility | Retain authoritative decision, return denied/unknown under existing API |

Test matrix dimensions: embedded vs hosted, claimed profile/version, policy/claim epochs, conversion and canonical encoding, authentication/credential expiry, schema change, cancellation/restart/unknown durable result, runtime entitlement and resource exhaustion. Declare combinations not supported at negotiation. Keep an append-only fixture and decision history; never reinterpret stored policy IDs or extension meanings. Independent tests for token privacy, bounded use of counters and unknown-required semantics must exercise both client-facing and internal controller paths. Any upstream dependency that remains a candidate leaves the composite disabled.

Validation of this ZIP is not that runtime qualification. No shipped source, implementation credentials, network service, exercised production cluster or provider registration belongs in this artifact.

## Proposed source and contract map

| Planned Rust path | Owner | Companion and responsibility |
|---|---|---|
| `crates/languages/samueldb-sdl/src/parser/policy.rs` | sdl | [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md). Parse native policy candidate to EOF under a pinned edition. |
| `crates/languages/samueldb-language-api/src/surface/policy.rs` | language-api | [Sibling contract](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md). Carry typed unbound policy candidate and explicit dependency references without principal authority. |
| `crates/samueldb-security/src/policy_admin.rs` | security | [Sibling contract](../../crates/samueldb-security/src/policy_admin.contract.md). Validate canonical bound plan, current old-policy authority, scoped activation idempotency and transaction CAS. |
| `crates/samueldb-extension-api/src/pure_validation.rs` | extension-api | [Sibling contract](../../crates/samueldb-extension-api/src/pure_validation.contract.md). Validate immutable expression and fold graph, types, contexts, profile and static bounds. |
| `crates/samueldb-extension-api/src/pure_eval.rs` | extension-api | [Sibling contract](../../crates/samueldb-extension-api/src/pure_eval.contract.md). Evaluate bounded deterministic values without a host capability surface; emit no private result after revocation. |
| `tests/integration/policy_extension_profiles.rs` | testkit | [Sibling contract](../../tests/integration/policy_extension_profiles.contract.md). Exercise SDL-to-AUTH1 equivalence and evaluation/custody gates with inert policy artifacts and pure fixtures. |
| `tests/compatibility/w1_scoped_sessions.rs` | testkit | [Sibling contract](../../tests/compatibility/w1_scoped_sessions.contract.md). Verify W1 byte fragmentation, bounded exact framing, frozen negotiation and authenticated session placement. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L13: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | L13: literal candidate | Review context |
| Data model | L13: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L13: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L13: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L13: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L13: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L13: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L17: Proposed source and contract map | Review section |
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
