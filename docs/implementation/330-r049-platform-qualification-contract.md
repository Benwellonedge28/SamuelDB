---
document_id: "SDB-DOC-2F762E0BED164249AF66"
title: "Portable provider binding, range checks and reconnection"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/330-r049-platform-qualification-contract"
contract_level: 3
design_path: "docs/implementation/330-r049-platform-qualification-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F02","F03","F20","F24","F50","F56","F79"]
prior_document_sha256: "0609aa1587ab3ee9aea1afdbff9bd0f22e4723e056f602299ca1f869e56bd7db"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0d8b7690aafd8da7a920dc0e1a4625a6695a16aea9f8e58a46e34300819c324e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Portable provider binding, range checks and reconnection

**Revision 087:** [Provider implementation interfaces](418-r087-portability-operations-implementation-handoff.md#root) add ownership and exact admission evidence without changing existing profiles.

**Revision 057:** [Scoped design refinement](385-r057-distributed-policy-contract.md); applies only to the named candidate profiles.

**Revision 049 candidate · F02/F03/F20/F24/F50/F56/F79.** Refines [deployment portability](17-hardware-and-deployment-automation.md), [cross-host vectors](27-portability-conformance-and-vectors.md), [qualification evidence](92-d1c-provider-qualification-dossier.md) and [accelerator parity](268-p010-precision-hardware-parity.md).

## No best-fit durability qualification

Separate advertised features, currently observed facts, and independently qualified outcomes. Required capabilities are their intersection under live policy. Match exact canonical profile tuple across build/toolchain and target/features, measurable host/kernel ABI, approved stable root handle and backend identity, filesystem/device/mount and barrier/fence modes, and independent dossier version/digest. Entries rely only on revalidatable provider facts; no wildcard or label matching for required attributes. Unknown required fields refuse writable open; separately requested volatile storage is independent, not fallback. Recheck durable handle, fence and provider epoch at Ready and terminal publication. Drift after a possible terminal effect fences writes and yields UnknownOutcome; requalify and resolve in original scope without rebinding by path. Fixture: a substituted readable mount with the same label and missing metadata barrier refuses; generation change during a commit barrier cannot produce definite abort or downgrade success.

## Canonical bounds before host narrowing

Keep persistent length/offset in the format widths until validating offset≤total and length≤total−offset, then check budget and host/provider representation. A narrow host may stream validated chunks in increasing order using a qualified wide positional API. A valid extent unsupported on that host is not corruption; a failed stream is incomplete. At total 2^32+17 and offset 2^32, length 17 validates and either streams or independently refuses host capability, while length 18 fails structural bounds everywhere.

## Reconnect as a new admission

Remote paths pin endpoint authority, authenticated protocol/capability digest, operation context, tenant scope and provider generation. Reconnect means a new session and exact matching or requalification. Optional CPU fallback applies only to an authorized pure, unpublished computation with identical pinned inputs/profile. Dispatched stateful operations resolve through original owner and key, never resend to another endpoint. A reset replacing qualified backend v1 with unqualified v2 at the same address cannot run required accelerated work; offline and mandatory-device modes have no fallback.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Ownership | L19: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Invariants | L19: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: Portable provider binding, range checks and reconnection | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L11: literal candidate | Review context |
| Scalability | L13: Canonical bounds before host narrowing | Review section |
| Determinism | L11: literal candidate | Review context |
| Resource safety | L15: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L11: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
