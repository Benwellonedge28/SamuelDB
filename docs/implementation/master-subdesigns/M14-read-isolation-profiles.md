---
document_id: "SDB-DOC-57C12C05BE130820452C"
title: "M14: Explicit read-committed and repeatable-read profiles"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M14-read-isolation-profiles"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M14-read-isolation-profiles.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-57C12C05BE130820452C-F727EBBDC1"]
referenced_requirement_ids: ["F12","F13","F31"]
prior_document_sha256: "57306f3d7ac3bb7c715d562813da3d187c1919f6154d7f9a9949870baa021f68"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bb509461c01f843028f6ef67d0e465e324571eaa870ab458503ea7464fc260b3"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-57C12C05BE130820452C-F727EBBDC1"]}}
---

# M14: Explicit read-committed and repeatable-read profiles

**Revision 050:** [Scoped design refinement](../340-r050-transaction-boundary-contract.md); this takes precedence for its named first profiles only.

**Status:** proposed optional capabilities; no new crate, wire code or implicit downgrade. Elaborates master §14.3. G2 reference Serializable and Snapshot stay unchanged. Any advertised additional mode must pass its own oracle. Read [F13](../features/F13.md), [F12](../features/F12.md) and [F31](../features/F31.md).

## Contracts
A request states ReadCommitted or RepeatableRead and receives matching profile evidence including scope, version, snapshot reference(s), and transaction/statement identity. Deny unsupported request rather than substitute a stronger or weaker mode. For first qualification, both profiles are read-only. ReadCommitted assigns a fresh coherent committed snapshot on each admitted statement and holds it through all of that statement's batches, subqueries, retries marked same-statement, and authorized cursor resumes; an in-progress statement cannot transparently restart at a newer coordinate. A subsequent statement may see a later durable/applicable frontier. RepeatableRead pins one coherent admitted snapshot for all statements in the transaction, including point, range and absence observations; a later commit cannot change those results. RepeatableRead is not Serializable validation or a promise of distributed linearizability. Existing Snapshot mode keeps its distinct read/write and conflict contract. Tenant, authorization epoch, schema/comparator binding and budgets are enforced at relevant boundaries for either mode; revocation, incompatible change or expired pin refuses action rather than relaxing visibility.

Network routing, lag, failover and cross-group snapshots require qualified separate profiles; statement freshness and repeatability are not permission to use a stale replica. Document application eligibility, including preventing an advisory read profile from serving as a financial write authority. Any future write-capable subprofile requires explicit conflict/update behavior, write skew and serialization acceptance, and a separate approved feature negotiation.

## Acceptance
- Between two statements commit k=2 after initial k=1: ReadCommitted sees 1 then 2, while RepeatableRead sees 1 twice under unchanged authority.
- Commit during paging/aggregate evaluation: both cursors finish from their original snapshot or fail explicitly; neither emits mixed generations.
- An inserted range match or deleted key between statements is visible to eligible ReadCommitted statement, invisible to valid earlier RepeatableRead pin.
- Refuse writes for both first subprofiles, reject stale pinned policy and return explicit Unsupported on an unqualified deployment.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Scope | L1: M14: Explicit read-committed and repeatable-read profiles | Review section |
| Ownership | L10: literal candidate | Review context |
| Does not own | L8: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L8: literal candidate | Review context |
| Interfaces | L8: literal candidate | Review context |
| Behaviour | L16: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L8: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L8: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L8: literal candidate | Review context |
| Serialization | L10: literal candidate | Review context |
| Compatibility | L8: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L1: M14: Explicit read-committed and repeatable-read profiles | Review section |
| Observability | L8: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L16: literal candidate | Review context |
| Testing | L12: Acceptance | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance | Review section |
| Traceability | L8: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L8: literal candidate | Review context |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-57C12C05BE130820452C-F727EBBDC1 | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L13–19, Acceptance; L14: - Between two statements commit k=2 after initial k=1: ReadCommitted sees 1 then 2, while RepeatableRead sees 1 twice under unchanged authority.; existing IDs TEST-57C12C05BE130820452C-F727EBBDC1 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
