---
document_id: "SDB-DOC-AB3AD22599B35B5DA12E"
title: "M24: Bounded observability and exporter profiles"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M24-observability-provider-contract"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M24-observability-provider-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-AB3AD22599B35B5DA12E-822A5B4516"]
referenced_requirement_ids: ["F26"]
prior_document_sha256: "65e97eda0e3efd1735047fec67aaa338de86b1afc224013d3466ab15acd49fe6"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5750e6ec4c677947c1622a303e8cd82eede41aee05b065090d01cfc4dfb53c5c"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-AB3AD22599B35B5DA12E-822A5B4516"]}}
---

# M24: Bounded observability and exporter profiles

**Design supplement; G3 service profile with qualified providers.** Preserve [readiness and audit](../features/F26.md), [adaptive observations](../39-adaptive-systems-control.md) and [observability design](../../operations/OBSERVABILITY.md). Reuse observability and existing provider contracts; Safe Rust only.

## Inputs and outputs
TelemetryEnvelope includes schema/profile, bounded event class, coarse result/duration/frontier, authorized scope tag, normalized safe correlation and sampling status. ProviderDescriptor names sink mode, version, configured scope/admission, redaction needs, queue budget and supported artifact types. Output classes: structured events, bounded counters/gauges/histograms, traces, redacted query profiles, health/readiness and diagnostic bundle. Category adapters cover transaction state, storage, replication, budgets, cache/index, health and safe error classes.

## Flow
Classify/redact before any queue, aggregation, trace span or external sink; never place raw query parameters, secrets, user identifiers or unrestricted dimension values in telemetry. Enforce exchangeable exporters behind a matching typed interface using explicit config and tested bounded behavior; local/no-op operation is available where qualified and no telemetry network is mandatory. Separate event visibility, liveness/readiness and audit durability; exporter delivery cannot certify commits or delete required local evidence. Track dropped/batched counts and stale status in bounded queues. On incompatible provider or unavailable sink, stop it and expose degraded observability with bounded local reporting; never degrade storage guarantees or silently redirect export.

## Acceptance
Run two provider fixtures and compare the scoped, redacted event shapes; disconnect one sink and verify bounded queues and intact commit evidence. Inject secret-like synthetic values into errors, trace fields and diagnostics; none leave the redaction boundary. Verify cache/query/replication signals are marked missing when unqualified and health probes do not leak tenant or topology details.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Scope | L1: M24: Bounded observability and exporter profiles | Review section |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L3: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L6: literal candidate | Review context |
| Interfaces | L1: M24: Bounded observability and exporter profiles | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L12: literal candidate | Review context |
| State management | L6: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L6: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L6: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Privacy | L9: literal candidate | Review context |
| Errors | L6: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L6: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Extensibility | L3: literal candidate | Review context |
| Configuration | L1: M24: Bounded observability and exporter profiles | Review section |
| Observability | L1: M24: Bounded observability and exporter profiles | Review section |
| Interoperability | L9: literal candidate | Review context |
| Compliance | L3: literal candidate | Review context |
| Testing | L11: Acceptance | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L9: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L12: literal candidate | Review context |
| References | L3: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-AB3AD22599B35B5DA12E-822A5B4516 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–8, Inputs and outputs; L7: TelemetryEnvelope includes schema/profile, bounded event class, coarse result/duration/frontier, authorized scope tag, normalized safe correlation and sampling status. ProviderDescriptor names sink mode, version, configured scope/admission, redaction needs, queue budget and supported artifact types. Output classes: structured events, bounded counters/gauges/histograms, traces, redacted query profiles, health/readiness and diagnostic bundle. Category adapters cover transaction state, storage, rep […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–15, Acceptance; L13: Run two provider fixtures and compare the scoped, redacted event shapes; disconnect one sink and verify bounded queues and intact commit evidence. Inject secret-like synthetic values into errors, trace fields and diagnostics; none leave the redaction boundary. Verify cache/query/replication signals are marked missing when unqualified and health probes do not leak tenant or topology details.; existing IDs TEST-AB3AD22599B35B5DA12E-822A5B4516 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
