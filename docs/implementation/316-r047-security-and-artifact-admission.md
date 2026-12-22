---
document_id: "SDB-DOC-E5DBF2E847E07045ABDF"
title: "Purpose-bound credentials, extension caches and release admission"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/316-r047-security-and-artifact-admission"
contract_level: 3
design_path: "docs/implementation/316-r047-security-and-artifact-admission.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F21","F23","F53","F56"]
prior_document_sha256: "f46403cc433db05cc0df4600c5a231a068700ef8dc4a3e96d9f5589da940775a"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a92403db23d33f7183995a2dcf98a086e54260ea61e83b306c2626e7ede17d4f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Purpose-bound credentials, extension caches and release admission

**Revision 059:** [Scoped design refinement](400-r059-adaptive-policy-contract.md); applies only to the named candidate profiles.

**Revision 047 candidate · F21/F23/F53/F56.** Refines [credentials](master-subdesigns/M20-secrets-custody-and-admission.md), [governance](master-subdesigns/M21-governance-evidence.md), [AUTH1](172-auth1-permission-and-policy-decision.md), [PEX1 revocation](182-pure-extension-registration-and-revocation.md), [cache admission](225-p074-scoped-cache-admission.md), and [supply-chain evidence](../../security/SUPPLY_CHAIN.md).

## Credential reuse and purpose fence

Issue an opaque nontransferable lease keyed by tenant, principal, authorized operation and typed purpose/vocabulary version, exact endpoint and provider scope, credential generation, policy epoch and dispatch expiry. Pool only exact equal bindings, not equal usernames or TLS connections. Rotation draining never authorizes new RPCs. Previously admitted replies remain private until current eligibility and purpose are checked under the publication fence; a revoked response is discarded and scoped handles invalidated. Do not silently fall back to broader credentials or to a less restricted endpoint. Preserve credential references, not secrets, in receipts. Fixture: a reporting session refuses export before provider dispatch; rotation or revocation between provider reply and release exposes no results under the old lease.

## Pure extensions and cache dependencies

Before plan/result cache lookup classify executable dependencies across bound views, procedures and nested references. First profile bypasses both caches for any PEX1 invocation or unknown dependency closure; authoritative already committed values remain facts with provenance, not a reason to invoke the old code. Recheck exact activation digest and registry generation before publishing buffered results. Older cache formats without the required dependency contract are cold-missed, not migrated into the new admission class. Fixture: replace a function indirectly called through a view, then revoke it before output. Neither stale cache nor buffered old invocation may publish.

## Signed artifact admission

Pin trust independently from the ZIP or runtime artifact. Sign canonical per-target manifest fields: manifest version, release channel/epoch, target/features, source tree, compiler identity, lockfile and exact target plus host-build dependency-closure digests, artifact digest, SBOM, advisory snapshot and reproducibility evidence digests. Qualify matching bytes from two clean labeled builds; signature alone does not show tool safety. At admission verify expected channel/target, require independently admitted current trust and freshness evidence with persistent rollback floor, and verify each digest before install. Unknown required manifest version or outdated offline trust permits authenticated archival inspection only, not activation. Reject a valid x86 manifest used for ARM, altered bytes with unchanged signature, and a stale advisory fence as separate cases. No release keys or deployment permissions are provided here.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Purpose-bound credentials, extension caches and release admission | Review section |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L9: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L11: Pure extensions and cache dependencies | Review section |
| Data model | L9: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L17: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: Credential reuse and purpose fence | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L17: literal candidate | Review context |
| Resource safety | L17: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L17: literal candidate | Review context |
| Recovery | L17: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L17: literal candidate | Review context |
| Testing | L9: literal candidate | Review context |
| Acceptance criteria | L17: literal candidate | Review context |
| Traceability | L17: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L8–11, Credential reuse and purpose fence; L10: Issue an opaque nontransferable lease keyed by tenant, principal, authorized operation and typed purpose/vocabulary version, exact endpoint and provider scope, credential generation, policy epoch and dispatch expiry. Pool only exact equal bindings, not equal usernames or TLS connections. Rotation draining never authorizes new RPCs. Previously admitted replies remain private until current eligibility and purpose are checked under the publication fence; a revoked response is discarded and scoped h […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
