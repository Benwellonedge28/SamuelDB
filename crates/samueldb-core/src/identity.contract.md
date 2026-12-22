---
document_id: "SDB-DOC-9039428ABCCDB1884BCC"
title: "Rust contract: crates/samueldb-core/src/identity.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 149
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-core/src/identity.rs"
contract_level: 4
design_path: "crates/samueldb-core/src/identity.contract.md"
implementation_path: "crates/samueldb-core/src/identity.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9039428ABCCDB1884BCC-9E73E878F3","REQ-9039428ABCCDB1884BCC-53D0C7ED15","REQ-9039428ABCCDB1884BCC-R149-01","REQ-9039428ABCCDB1884BCC-R149-02"]
test_ids: ["TEST-9039428ABCCDB1884BCC-2B1D6194EB","TEST-9039428ABCCDB1884BCC-D0DF68F322","TEST-9039428ABCCDB1884BCC-EB5F2AB0C0","TEST-9039428ABCCDB1884BCC-R149-01","TEST-9039428ABCCDB1884BCC-R149-02"]
referenced_requirement_ids: ["F01","F04","F20","P041"]
prior_document_sha256: "436ae3c1338b9f119782894b64e0e2d493adf03922e00d17afe17fce11db893e"
source_revision: "Rev145"
coverage_status: "R149 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e1d919ac0e335bf57f18556f2170c9a21e313830e9f120f41be7e75ca1deab39"
paired_requirement_tests: [{"requirement":"REQ-9039428ABCCDB1884BCC-R149-01","test":"TEST-9039428ABCCDB1884BCC-R149-01","status":"NotRun"},{"requirement":"REQ-9039428ABCCDB1884BCC-R149-02","test":"TEST-9039428ABCCDB1884BCC-R149-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-core/src/identity.rs

**Revision 045 P041:** [Candidate refinement](../../../docs/implementation/279-p041-federated-identity.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-core/src/identity.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F04](../../../docs/implementation/features/F04.md), [F20](../../../docs/implementation/features/F20.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed raw identity plus authority scope → stable scoped identifier or lookup

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate domain/length/canonical encoding and keep store incarnation separate; never derive authority from external name

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidIdentity, ScopedNotFound or Denied

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Same raw bytes from wrong namespace cannot validate as target ID
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped database handles and truthful public outcomes (R080)

Keep raw external identifiers opaque to core; a trusted mapping from authority plus external identifier to an internal scoped reference must precede using it as a reference. Equal raw identifier bytes from different authorities do not alias, and successful mapping is not a grant. Fixture: two issuers both publish subject 17, and revoking one mapping cannot invalidate or authorize the other.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ResolveExternalPrincipal accepts trusted issuer context, scoped subject representation and named mapping generation; produce a scoped inert reference only after verifying provenance. Verify independently that two issuers can supply identical subject bytes without collision. Without authorized mapping return nondisclosing failure; a resulting reference does not confer a current policy decision.

## Paired interface R090 · F04

[Integration rule F04](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f04) · [Counterpart](../../../crates/samueldb-core/src/context.contract.md).

F04 producer for core/src/context: resolve external issuer/subject evidence to one typed scoped reference and return stable verified mapping generation. Do not embed operation authorization. Equal subject bytes from issuers A and B cannot reuse a mapping; failure occurs before a resource lookup or tenant-derived diagnostic.

## Implementation acceptance R096-ROOT-01

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C01. Administrative fixture binds exact issuer A, opaque subject 17 and mapping generation 3 to permitted local reference with tenant T. Copy equal subject bytes from issuer B, or reuse A after current mapping rescinded. Neither may receive the old admitted context or discover existence of scoped resource C. Expect one eligible mapping and zero newly issued grants for both negative controls; verify mapping output is an identity reference, not a write context.

## End-to-end schedule R099-T02-1

[Implementation schedule T02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t02) · [Step 2](../../../crates/samueldb-core/src/context.contract.md#end-to-end-schedule-r099-t02-2) · [Step 3](../../../crates/samueldb-core/src/database_descriptor.contract.md#end-to-end-schedule-r099-t02-3). Documentary acceptance only; not executed.

T02 · Step 1 of 3. Fixture issuer A and B each supply exact subject bytes 17; only A has admitted mapping to scope T in generation 8. Freeze typed scoped reference under verified mapping and no permissions of its own. Negative B cannot borrow A; no role lease or backend query starts before mapping.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Use the R099-T02 two-issuer fixture with identical subject bytes and save both non-secret issuer identities and mapping revisions. Independently count mapping resolutions and downstream authority-bearing calls. A missing B mapping must not reuse A's reference or reveal A's scope. A correctly denied request still fails if any backend or scoped lease was opened for B.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Take a trusted issuer and authenticated subject evidence plus the mapping owner's exact issuer-scoped mapping revision before resolving any stable reference. Give context only the approved resolved identity for independent authorization. A missing issuer-B mapping cannot reuse issuer A for identical subject bytes, open a backend lease or leak scope information.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Trusted issuer and authenticated subject bytes with a current mapping for issuer A can yield a scoped identity reference; the same subject bytes from issuer B with no B mapping yield no reference or lease. Preserve nondisclosure and discard private resolution state. Resolve again only from fresh issuer-scoped mapping and authentication evidence, never by borrowing A's context or searching alternate issuers.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/279-p041-federated-identity.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Bind an externally meaningful subject to issuer and current qualified scope as one typed proof; two equal subject strings from separate issuers must remain independent. Authority to view or act then belongs to current policy, not identity translation. Persist no raw credential in diagnostics and do not query unrelated scopes to make denial more specific.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V's qualified local typed identity path must not import optional external issuer assumptions. Any separately admitted issuer-aware route needs trusted issuer, stable identity and current scoped mapping proof. Reusing equal subject bytes across issuers or leaking denied backend scope blocks that route. Leave unresolved external identities unbound and requalify the exact issuer mapping rather than borrowing local authority.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Keep database/subject identity handling within approved core error/resource/registry edges and pass verified scoped identity facts through existing typed contexts. Core must not depend directly on security's key stores, remote issuer adapters or catalog implementation; their owners provide only qualified evidence. Unresolved mapping cannot mint an entitlement or a fallback identity.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

R135-ID01: Admit the typed synthetic local principal of tenant A, then present an otherwise identical string label bound to B in the same database and request path. The separately issued identity-scope worksheet predicts authorization input from A only; the rejected attempt must not reach a lookup that can reveal a tenant record. Retain redacted scope tuples and dispatch counts, not credentials or identities from real data.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L15: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R115 | Review section |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L81: Release qualification relevance R124 | Review section |
| Observability | L57: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9039428ABCCDB1884BCC-9E73E878F3 | 14 | requirement_group |
| REQ-9039428ABCCDB1884BCC-53D0C7ED15 | 19 | requirement_group |
| TEST-9039428ABCCDB1884BCC-2B1D6194EB | 24 | evidence_group |
| TEST-9039428ABCCDB1884BCC-D0DF68F322 | 57 | evidence_group |
| TEST-9039428ABCCDB1884BCC-EB5F2AB0C0 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consumes typed raw identity, trusted issuer context, authoritative mapping proof/generation and admitted store/tenant scope to produce inert scoped internal reference or nondisclosing refusal. Does not authenticate issuers, issue grants, resolve external credentials or own caller policy.

Controlling and related design paths: [core.md](../../../docs/implementation/crates/core.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [349-r051-first-implementation-handoff.md](../../../docs/implementation/349-r051-first-implementation-handoff.md) · [database_id.contract.md](database_id.contract.md) · [context.contract.md](context.contract.md) · [database_descriptor.contract.md](database_descriptor.contract.md).

### Normative behaviour and paired verification

**REQ-9039428ABCCDB1884BCC-R149-01.** MUST preserve typed identity kind, issuer namespace, scope (tenant/database/incarnation as applicable) and mapping generation; equal subject bytes or display names across authorities must not alias. Raw external identifier cannot be promoted directly to local authority; current verified mapping required.

**TEST-9039428ABCCDB1884BCC-R149-01 (NotRun; verifies REQ-9039428ABCCDB1884BCC-R149-01).** Synthetic issuer A subject 17 and issuer B subject 17 with distinct mappings; only A qualified under tenant A. Resolve A produces A inert reference; attempt B by equal text refuses, no tenant lookup or entitlement. Independently change B mapping and verify it cannot modify A.

**REQ-9039428ABCCDB1884BCC-R149-02.** MUST check current authorization evidence before protected lookup or disclosure; mapping proves inert identity only, never access. Revoked/stale/unknown mapping produces scoped nondisclosing refusal where existence sensitive and cannot create fallback identities or broaden another tenant context.

**TEST-9039428ABCCDB1884BCC-R149-02 (NotRun; verifies REQ-9039428ABCCDB1884BCC-R149-02).** Admit synthetic tenant A scope and reference, revoke A mapping before a new operation, submit old reference with otherwise valid payload. Refuse before record lookup, no new grant or sensitive diagnostic. Repeat with foreign tenant B label and compare permitted public output/counters, leaving B proof unaffected.

### Applicability and open decisions

No external authentication or network in G1-V; profile uses qualified local synthetic principal and one tenant, main namespace. General issuer mapping is separate capability, not newly enabled by this contract.

**Open before D4:** Exact identity evidence/reference shape and mapping revocation source need qualified policy and owner interface review; no credential, key store or provider implementation introduced.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
