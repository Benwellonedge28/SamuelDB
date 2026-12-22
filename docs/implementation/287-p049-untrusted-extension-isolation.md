---
document_id: "SDB-DOC-2CEB9A2AF95D10A64E05"
title: "P049 · Capability-free untrusted extensions (PURE-ISO1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/287-p049-untrusted-extension-isolation"
contract_level: 3
design_path: "docs/implementation/287-p049-untrusted-extension-isolation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-2CEB9A2AF95D10A64E05-3E27B86423"]
referenced_requirement_ids: ["F02","F53","P049"]
prior_document_sha256: "6807bd850e890e3e839ce67f49edcf9b3689a31908afd3478b19bdf4477897b1"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f5b99c037b78291fa46c7bb4a4bfdca6b82f8ecb8e1900695971ac941d0682d2"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-2CEB9A2AF95D10A64E05-3E27B86423"],"verification":["TEST-2CEB9A2AF95D10A64E05-3E27B86423"]}}
---

# P049 · Capability-free untrusted extensions (PURE-ISO1)

**Revision 051:** [Scoped design refinement](348-r051-tenant-extension-boundaries.md); applies only to the named first profiles.

**Revision 045 · candidate design, not an implementation.** [F02](features/F02.md) · [F53](features/F53.md) · [Existing owner contract](../../crates/samueldb-extension-api/src/pure_eval.contract.md).

## Scope, authority and contract

First-profile untrusted artifacts are inert PEX1 expressions: validate manifest, canonical digest, import closure, type tags and profile before a scoped activation. Reject unknown opcodes, native binaries, filesystem/network/clock/key/host imports and all transitively undeclared capabilities; do not attempt a fallback plugin loader. Execute over bounded owned canonical values using a Safe Rust interpreter; construct entirely private output and publish only through existing authorization and type checks. Charge decoded memory, evaluation steps and result bytes; exceeding a quota or cancellation produces no authoritative change. The only permitted persistent effect is explicit host publication of the checked result inside its own transaction.

## Acceptance evidence

Fixtures: a pure integer function returns the exact expected integer; a manifest with an indirect clock import, a malformed unreachable operation and a canceled evaluation all produce no value or state change.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Scope, authority and contract | Review section |
| Ownership | L7: Scope, authority and contract | Review section |
| Does not own | L7: Scope, authority and contract | Review section |
| Requirements | L15: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L9: literal candidate | Review context |
| Determinism | L9: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L1: P049 · Capability-free untrusted extensions (PURE-ISO1) | Review section |
| Errors | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L11: Acceptance evidence | Review section |
| Testing | L11: Acceptance evidence | Review section |
| Acceptance criteria | L11: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-2CEB9A2AF95D10A64E05-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L8–11, Scope, authority and contract; L10: First-profile untrusted artifacts are inert PEX1 expressions: validate manifest, canonical digest, import closure, type tags and profile before a scoped activation. Reject unknown opcodes, native binaries, filesystem/network/clock/key/host imports and all transitively undeclared capabilities; do not attempt a fallback plugin loader. Execute over bounded owned canonical values using a Safe Rust interpreter; construct entirely private output and publish only through existing authorization and type […]; existing IDs TEST-2CEB9A2AF95D10A64E05-3E27B86423 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–18, Acceptance evidence; L14: Fixtures: a pure integer function returns the exact expected integer; a manifest with an indirect clock import, a malformed unreachable operation and a canceled evaluation all produce no value or state change.; existing IDs TEST-2CEB9A2AF95D10A64E05-3E27B86423 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
