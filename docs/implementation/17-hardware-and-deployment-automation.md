---
document_id: "SDB-DOC-121F12FC4362602A2E11"
title: "Deployment automation, offline operation and platform qualification"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/17-hardware-and-deployment-automation"
contract_level: 3
design_path: "docs/implementation/17-hardware-and-deployment-automation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-121F12FC4362602A2E11-E1F46BF1B7"]
referenced_requirement_ids: []
prior_document_sha256: "1e572acd51bcf59fc0ce17d6896e4690737efe06f165e12d9ccfbb4dc11c5e53"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ef57b388f3529f5c07ed40fc1bea4a41b1f260d2e4bc54b6b2f142bae377acdd"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-121F12FC4362602A2E11-E1F46BF1B7"]}}
---

# Deployment automation, offline operation and platform qualification

**Revision 054:** [Scoped design refinement](363-r054-connection-lifecycle-contract.md); applies only to the named candidate profiles.

**Revision 049:** [Scoped design refinement](330-r049-platform-qualification-contract.md); this takes precedence for its named first profiles only.

> **Revision 009 — [Safe Rust only](52-safe-rust-and-contract-governance.md).** Use safe approved host APIs and bounded read/write I/O only. No first-party unsafe/FFI fallback; unsupported device/OS capability remains unavailable.

**Owners:** platform, server, configuration, CLI, deployments, release. **G1 synthetic host, G2 local, G3 server and later cluster.**
 
Host surface returns opaque handles for locked directory, file ID/readAt/write/flush, qualified atomics, clock, entropy, ordered scheduler and cancellable leases. Expose verified restrictions (filesystem class, replacement/barrier, permission model, entropy, memory/resource posture); do not infer POSIX-like guarantees from a path. Never open untrusted paths outside supplied approved root or follow generated internal names across symlinks. Safe default G2 build targets Linux x86_64/aarch64 reference on qualified filesystems; macOS, Windows and mobile require independent locking/sync/restart tests, not a marketing claim. Use the Safe Rust native embedded default. No FFI or unsafe shim is permitted for any target; disable unsupported host capabilities without weakening correctness. Mobile offline pilot starts cold in airplane mode with local key/user authority; server APIs unavailable by design, no automatic remote account bootstrap.
 
Service startup: verify config/profile/identity→acquire lock/lease→recover→validate schema/provider hooks→bind and authenticate listener→Ready. Shutdown: stop new admission, drain/abort uncommitted staged tasks within configured deadline, retain durable decisions and signal recovery on interruption. Release profiles independently configure standalone, replicated, sharded, region/air-gapped. Administrative/security networks separate when deployed, no mandatory remote management or telemetry; local signing/trust for offline bundles. Site reliability logs bounded redacted values; external warnings not permissions. For cluster manifest publication, enforce minimum quorum and odd membership examples as config guidance, not hard limits. Label measured hardware/OS/fs/profile; fail strong/durable configuration when medium cannot be verified.
 
## Acceptance
Air-gapped bundle digest verification, cold creation and crash reopen, permission denial, symlink/out-of-root path denial, test failing sync, graceful shutdown with in-flight commit, server refused TLS downgrade, supported mobile staged data survives actual device restart. Packaging/CI tooling must produce artifact digest, SBOM and proof only through approved workflows; no claim that ZIP establishes any of these results.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L11: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L16: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L13: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L1: Deployment automation, offline operation and platform qualification | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | L7: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L11: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | L15: Acceptance | Review section |
| Acceptance criteria | L15: Acceptance | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-121F12FC4362602A2E11-E1F46BF1B7 | 15 | evidence_group |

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
| Acceptance evidence | L16–19, Acceptance; L17: Air-gapped bundle digest verification, cold creation and crash reopen, permission denial, symlink/out-of-root path denial, test failing sync, graceful shutdown with in-flight commit, server refused TLS downgrade, supported mobile staged data survives actual device restart. Packaging/CI tooling must produce artifact digest, SBOM and proof only through approved workflows; no claim that ZIP establishes any of these results.; existing IDs TEST-121F12FC4362602A2E11-E1F46BF1B7 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
