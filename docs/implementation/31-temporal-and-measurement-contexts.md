---
document_id: "SDB-DOC-D1EF48E99B3FC9055AF6"
title: "Versioned temporal, calendar and measurement contexts"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/31-temporal-and-measurement-contexts"
contract_level: 3
design_path: "docs/implementation/31-temporal-and-measurement-contexts.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F68"]
prior_document_sha256: "5b49bb4f52f1a5d35cef991dc70d949c24fa1d4663ace9419f3fe09bc4c2145a"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9d9866161b993a237452f4f1aaa3547d23b3b12a2e72d5c97ff1e47f88e63ac5"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Versioned temporal, calendar and measurement contexts

**Revision 058:** [Scoped design refinement](394-r058-ingestion-time-contract.md); applies only to the named candidate profiles.
**Feature F68. Gate G6.** Time and unit data portable across locales without embedding legal or accounting judgment in the database. Extend the [numeric contract](05-numeric-algorithms.md), [catalog](06-catalog-schema-and-constraints.md) and [lossless interchange](22-lossless-interchange.md). Use [IANA Time Zone Database](https://www.iana.org/time-zones) versions and [RFC 5545](https://www.rfc-editor.org/rfc/rfc5545) recurrence concepts for explicitly qualified subsets, not a full standards compliance claim.

## Type and conversion profiles
Represent Instant in scoped signed epoch count and explicit precision; local date/time separately with Gregorian profile, IANA zone ID and rules-version reference where caller chose a zoned representation; civil date and ordinal are different types. Zoned resolution carries offset and fold when applicable. Reject ambiguous fall-back times with no explicit choice; reject spring gap by default rather than shifting to a different instant. UTC calendar conversion of leap seconds needs separately approved model; v1 rejects :60 rather than guess. Preserve source precision and chronology in export and digest. Business/fiscal calendars are versioned user/operator rule sets, no hardcoded start/holiday by territory. Associate weekend, holidays and closures with explicit data source, revision, effective range and scope. Any calculation that needs future unknown holidays returns IncompleteRules or uses an explicitly labeled forecast policy.

Store attached measurement as exact quantity/context, dimension vector, unit registry key and revision, plus uncertainty interval and calibration/source provenance if required. Do not map unit by display symbol; convert only a known dimension. Scalars use rational multipliers exactly; affine temperature conversions require named point-vs-difference semantics. Storage does not fold representation into ambient locale. Reference prices/rates are timestamped observations with source, currency pair/unit, effective vs observed time, expiry and approval quality, not implicit exchange policy. Never assume rate equals one for unknown currency pairs. Consumers such as Vimbai own exchange selection/accounting decisions; SamuelDB stores typed observations and exact conversion when explicitly called with a chosen rate.

## Operations and evidence
ResolveCivil, ConvertUnit, EnumerateRecurrence, CheckCalendarDay, QueryReferenceObservation. Records carry evaluator version and stable context IDs with authorization and bounded expansions. A recurring schedule uses rule/test version, interval semantics and immutable occurrence ID (local/civil rule and resolved instant verified). Window endpoint standard half-open. Re-evaluation under a new rules version is a new plan with comparison and does not change a committed occurrence or stored proof.

**Acceptance A-68:** repeated civil 01:30 in fall DST differs by fold, gap rejects, old timezone and holiday rule evaluate identically after a new rules installation, custom fiscal calendar is explicit, Celsius point vs difference conversion remains correct under exact context, unknown unit/rate rejects, and typed time/rational uncertainty survives AP1 round trip.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L4: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L11: Operations and evidence | Review section |
| Integration | L7: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L12: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L1: Versioned temporal, calendar and measurement contexts | Review section |
| Observability | L11: Operations and evidence | Review section |
| Testing | L11: Operations and evidence | Review section |
| Acceptance criteria | L11: Operations and evidence | Review section |
| Traceability | L7: literal candidate | Review context |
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
