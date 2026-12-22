---
document_id: "SDB-DOC-CB3993A5E4FDB8D7172C"
title: "Security assurance, compatibility and foundational release gates"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/47-security-assurance-and-foundation-gates"
contract_level: 3
design_path: "docs/implementation/47-security-assurance-and-foundation-gates.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F21","F28","F53","F56","F82"]
prior_document_sha256: "c31b108164be7c9693966366e55f6287cf0511f951b513512cb1a1e8dde5fb06"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "da261e2a5788d0c90122694826aeab856c39e89b384c868b87418e0e57a670b1"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Security assurance, compatibility and foundational release gates

> **Revision 009 — [Safe Rust only](52-safe-rust-and-contract-governance.md).** Use verified Safe Rust host, signed policy manifests and denied native extensions; absence of qualifying runtime disables feature, sandbox alone grants no exception.

**F82 extends F21–F28, F53, F56.** This design adds defense-in-depth and acceptance evidence for compromised credentials, malicious extensions, abusive queries, denial of service and supply chain. It does not include offensive tests or exploit instructions. Relevant baseline: [principal and protected storage](09-security-and-crypto-profile.md), [extensions](16-extensions-foreign-interfaces.md), [release evidence](18-conformance-and-implementation-order.md) and [SLSA build levels](https://slsa.dev/spec/v1.2/build-requirements) as reference, not a certification claim.
 
| Defensive area | Required control and proof |
|---|---|
| Authentication and compromised credentials | Scoped short-lived credentials with issuer/audience checks and revocable session/policy epochs; revalidate before write publication or new read batch. Rotate/revoke under a named authorized process. Detect anomalous access without treating metrics as proof. Demonstrate expired/revoked identity fails across query, admin, export and restore. |
| RBAC/ABAC, masking and tenancy | Deny precedence; authorize scope before policy/filter extraction, masking before public output, and redacted explain/error/telemetry. No weak route around role/purpose through foreign source, cache, index, CDC, backup or extension. Synthetic cross-tenant tests assert no unauthorized rows, counts or receipts. |
| Key management and encryption | Independently scoped network identity/TLS and at-rest key custody; reviewed primitives, rotation/recoverability, nonce uniqueness, operator role separation, expired key/restore refusal. No production without qualified trust anchors. |
| Malicious extensions | Signed manifest, per-tenant capability grants, non-network pure default, fuel/memory/stack/output limits, isolate direct access/unsafe host shims and deny escalation. Pipeline must fail on unapproved adapter/revision. |
| Query abuse and availability | Bounded parse/expression depth, connection/queue/backpressure, work/scan/result limits, staged resource admission and optional circuit breakers; guaranteed cleanup on timeout. Fair workload isolation preserves maintenance and recovery capacity. Denial never weakens precision or consistency. |
| Supply chain | Pinned toolchain and exact dependency lock, vetted sources, minimal features/privilege, isolated builds, reproducible generation, dependency inventory/SBOM and signed provenance bound to source/artifact. Verify release from a trusted builder and separate signer/approval. Merely generating SBOM does not verify it. |
| Privacy deletion, lawful retention and residency | Controlled classification/retention/legal hold, locality across primary, replicas, spill, streams and backups. Avoid claims of instant deletion from offline or retained copies. Signed, scoped audit facts record what was removed/retained, not private values. |
 
## Foundational gate
G1: canonical CV1 bytes, exact arithmetic under named context, resource accounting, version/capability negotiation, stable errors and extension manifest contracts, initial redacted tracing. G2: schema evolution + transactional metadata, F1/WAL epochs/crash recovery, scoped evidence and immutable verified version fixtures. G3: authenticated transport, tested compatibility and SDK/API negotiation, health/readiness and measured ops. Later profiles inherit foundations; extensions can remain disabled while contracts exist. Maintain independent protocol/format/schema compatibility and declared upgrade/downgrade boundaries; unknown mandatory bits fail closed. Observability must record qualified assumptions and route redacted security findings; no unsupported claims from traces.
 
**C-82:** negative authorization fixture exercised across all public paths; expired/revoked auth closes streams; malformed oversized request does not starve eligible recovery; unsupported extension denies start and leaves no resource leak; build from reviewed locked dependency inputs, validate signed provenance and test refusal for an unapproved artifact. Verify retention, deletion evidence and unknown outcome handling on restart.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L18: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L20: literal candidate | Review context |
| Data model | L18: literal candidate | Review context |
| Interfaces | L20: literal candidate | Review context |
| Behaviour | L20: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L18: literal candidate | Review context |
| Resource safety | L18: literal candidate | Review context |
| Security | L1: Security assurance, compatibility and foundational release gates | Review section |
| Errors | L18: literal candidate | Review context |
| Recovery | L18: literal candidate | Review context |
| Serialization | L18: literal candidate | Review context |
| Compatibility | L1: Security assurance, compatibility and foundational release gates | Review section |
| Observability | L5: literal candidate | Review context |
| Testing | L20: literal candidate | Review context |
| Acceptance criteria | L5: literal candidate | Review context |
| Traceability | L5: literal candidate | Review context |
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
