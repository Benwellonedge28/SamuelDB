---
document_id: "SDB-DOC-108E336E639A0A47EB22"
title: "Extension registry, provider boundary and sandbox"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/16-extensions-foreign-interfaces"
contract_level: 3
design_path: "docs/implementation/16-extensions-foreign-interfaces.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-108E336E639A0A47EB22-23C3F61D00"]
referenced_requirement_ids: []
prior_document_sha256: "e171d51d92fcfb66a93bfdd2685f492589942c9d6deda8faf1956183085070e4"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3dd929040d6227807164ac60132633db9d993f19db02c320d5c83f1c31f23237"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-108E336E639A0A47EB22-23C3F61D00"]}}
---

# Extension registry, provider boundary and sandbox

**Revision 081:** [Inert manifest inspection](../../crates/samueldb-extension-api/src/manifest.contract.md) cannot grant execution, and [frozen portable dependencies](../../crates/samueldb-extension-api/src/portable_function.contract.md) cannot silently bind to successor artifacts.

**Revision 080:** [Provider artifact activation](../../crates/samueldb-registry/src/registration.contract.md) binds validated bytes and expected generation before opening executable authority.

**Revision 048:** [Scoped design refinement](325-r048-operator-portability-contract.md); this takes precedence for its named first profiles only.

**Revision 039:** [Candidate profile supplement](180-pure-extension-interpreter-profile.md) narrows the initial gate without silently enabling previously unsupported capabilities.
**Owners:** registry, extension-api and security, with model/query/storage authority. **G1 registry; G6 untrusted extension execution.**
 
Manifest fields: stable type/plugin/provider ID, content digest, trust/signing reference, version range, compatibility semantics, required effects/capabilities, deterministic mode, estimated resource profile, and supported staging/migration callbacks. Validate duplicate IDs, required fields, trust policy, provider conformance version and compatible existing catalog before activation. Never replace a codec behind existing type ID/version without proven same bytes/meaning. Native provider adapters built as approved workspace capabilities. Default untrusted execution not enabled until separately approved sandbox backend; G6 first candidate uses opt-in capability-filtered WebAssembly, deterministic imports and fuel/host budgeting independent of claimed module usage.
 
Lifecycle Inspect→Stage→Validate→Authorize→Activate(catalog epoch)→Draining→Retired. Catalog binds type/version, not host pointer; new installation never mutates data on load. Host returns opaque authorized handles to scoped values/queries. Imports default deny network, storage paths, keys, clock/entropy, native pointers and arbitrary process I/O. Record authorized nondeterminism in transaction or reject replay-sensitive callback. Extension cannot bypass transaction, resource, signature or policy gates, and may refuse all unsupported methods safely. Uninstall blocks when required persisted type needs semantic export or active queries use it; existing opaque values can remain in typed export if policy permits.
 
SDK adapters are generated only from approved interface/manifest. Keep own versioning and explicitly negotiate required flags. Never load external artifacts in tests unless pinned approved fixture; declarative configuration alone is not grant. Candidate dependencies remain subject to review and cannot bootstrap package arbitrary hooks by default.
 
## Acceptance
Load valid read-only provider, missing capability with stored opaque type, duplicate ID, denied filesystem, over-fuel, trapped callback with cleanup, version upgrade mid-plan, incompatible comparator, replay with nondeterministic import disabled. Verify no hidden effect under failed activation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L16: literal candidate | Review context |
| Ownership | L10: literal candidate | Review context |
| Does not own | L1: Extension registry, provider boundary and sandbox | Review section |
| Requirements | L12: literal candidate | Review context |
| Invariants | L12: literal candidate | Review context |
| Dependencies | L16: literal candidate | Review context |
| Data model | L12: literal candidate | Review context |
| Interfaces | L16: literal candidate | Review context |
| Behaviour | L12: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L12: literal candidate | Review context |
| Resource safety | L12: literal candidate | Review context |
| Security | L10: literal candidate | Review context |
| Errors | L14: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L12: literal candidate | Review context |
| Compatibility | L12: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L18: Acceptance | Review section |
| Acceptance criteria | L18: Acceptance | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-108E336E639A0A47EB22-23C3F61D00 | 18 | evidence_group |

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
| Acceptance evidence | L19–22, Acceptance; L20: Load valid read-only provider, missing capability with stored opaque type, duplicate ID, denied filesystem, over-fuel, trapped callback with cleanup, version upgrade mid-plan, incompatible comparator, replay with nondeterministic import disabled. Verify no hidden effect under failed activation.; existing IDs TEST-108E336E639A0A47EB22-23C3F61D00 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
