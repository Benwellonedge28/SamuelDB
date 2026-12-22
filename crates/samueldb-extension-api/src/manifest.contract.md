---
document_id: "SDB-DOC-1E9BC408B943A63CA1C9"
title: "Rust contract: crates/samueldb-extension-api/src/manifest.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-extension-api/src/manifest.rs"
contract_level: 4
design_path: "crates/samueldb-extension-api/src/manifest.contract.md"
implementation_path: "crates/samueldb-extension-api/src/manifest.rs"
parent_contract: "docs/implementation/crates/extension-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1E9BC408B943A63CA1C9-813FFB0E44","REQ-1E9BC408B943A63CA1C9-6D2BA34116","REQ-1E9BC408B943A63CA1C9-R153-01","REQ-1E9BC408B943A63CA1C9-R153-02"]
test_ids: ["TEST-1E9BC408B943A63CA1C9-A2E94225D0","TEST-1E9BC408B943A63CA1C9-74354F9D29","TEST-1E9BC408B943A63CA1C9-374CE85C3B","TEST-1E9BC408B943A63CA1C9-R153-01","TEST-1E9BC408B943A63CA1C9-R153-02"]
referenced_requirement_ids: ["F53","F63","P099"]
prior_document_sha256: "63f786ab43866e99e11b790700d405cab0e88b6daa7383697ab793b5532ea498"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a4ade82d992372b8aeeadcb14d9654da295d8c3c4255aa3f6ee86651b0e62c90"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1E9BC408B943A63CA1C9-813FFB0E44","REQ-1E9BC408B943A63CA1C9-6D2BA34116"],"dependency":["TEST-1E9BC408B943A63CA1C9-374CE85C3B"],"verification":["TEST-1E9BC408B943A63CA1C9-374CE85C3B"]}}
paired_requirement_tests: [{"requirement":"REQ-1E9BC408B943A63CA1C9-R153-01","test":"TEST-1E9BC408B943A63CA1C9-R153-01","status":"NotRun"},{"requirement":"REQ-1E9BC408B943A63CA1C9-R153-02","test":"TEST-1E9BC408B943A63CA1C9-R153-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-extension-api/src/manifest.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-extension-api/src/manifest.rs` · **Owner:** [extension-api authority](../../../docs/implementation/crates/extension-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F53](../../../docs/implementation/features/F53.md), [F63](../../../docs/implementation/features/F63.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Signed module descriptor, artifact digest, interface/codec ranges and review references → validated candidate manifest or refusal

This file operates inside the extension-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate required fields, trust, stable IDs, allowlisted evidence and declared effects before stage; never equate valid signature with grants; prohibit native extension loading, FFI adapters or unsafe dependencies.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidManifest; ArtifactMismatch; UntrustedSigner; UnsupportedCapability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Valid signature on an artifact asking for native bridge remains refused; change bytes after review and confirm digest conflict before load.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Extension identity and pure execution (R081)

Authenticate the exact artifact digest named by the signed manifest before assigning candidate identity. Unknown critical entries, unstated effect tags or artifact substitution fail without registration. A valid signature can identify the signer and bytes, but cannot confer EXECUTE or host capabilities.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M28-012](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m28-012).

An Extension Development Kit may build descriptors and conformance evidence offline, but generated manifests start as untrusted candidates. A passing local sample and matching artifact digest cannot activate production privileges without approved signature identity and scoped registration evidence.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M22-002](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m22-002), [M22-008](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m22-008).

Identify a candidate by stable extension ID plus signed exact artifact and interface manifest digests; compare trust evidence independently from same-name prior registration. A different artifact with the same ID and version must not overwrite the admitted binding merely because its display metadata matches.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**VerifyManifestCandidate(artifact identity, canonical descriptor bytes, separate trust facts, policy/budget) → staged evidence or refusal.** Validate exact digest, schema and mandatory effect claims before consuming trust proof; drop private inspection state on refusal. Two identical signed candidate descriptors yield the same inert identity, while signed descriptor over different bytes cannot reuse prior evidence. No registration or activation by verification.

## Paired interface R089 · O05

[Integration rule O05](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o05) · [Counterpart](../../../crates/samueldb-registry/src/registration.contract.md).

**O05 producer → Registry Registration (crates/samueldb-registry/src/registration.rs).** Validate signed exact artifact descriptor and mandatory capability evidence under separate trust inputs. Yield an immutable candidate bound to both digests; neither stage nor execute here. Manifest validly signed but attached to another artifact does not produce candidate evidence.

## Implementation acceptance R095-OPS-13

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B13.** Valid detached trust evidence matches approved manifest digest and exact artifact digest A, yielding one inert candidate. Substitute B while keeping manifest, signer and version fields: verification yields no candidate. Drop verification scratch on refusal; both fixtures perform zero activation/loading.

## End-to-end schedule R099-O06-1

[Implementation schedule O06](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o06) · [Step 2](../../../crates/samueldb-extension-api/src/lifecycle.contract.md#end-to-end-schedule-r099-o06-2) · [Step 3](../../../crates/samueldb-extension-api/src/extension.contract.md#end-to-end-schedule-r099-o06-3). Documentary acceptance only; not executed.

**O06 · Verify candidate identity.** In optional bounded extension fixture check exact signed descriptor/artifact and separate trust source. Positive yields inert candidate for its exact artifact; modified bytes or signature scope mismatch refuses without loading or private effect claims. Dispose inspection buffers.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Manifest sign-off.** Correlate exact authorized artifact hash, canonical signed manifest and independently sourced fixture trust, recording candidate identity separately from activation. Swap artifact bytes with signer and name unchanged; require verification refusal, zero loaded code and cleanup of temporary bytes. Signature validity by itself proves neither installation nor grants.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Consume inert artifact bytes and registry ProviderDescriptor plus externally verified approval evidence; bind exact manifest/artifact identity and mandatory effects first, producing ExtensionManifest candidate for registry/lifecycle. Candidate may never expose HostCapability. Unknown critical effect, missing trust or Safe Rust qualification blocks staging without native loading or automatic activation.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Artifact digest mismatch or unsupported mandatory effect blocks candidate verification, with no code load and inspection memory retired. Valid signature but unavailable independent trust evidence does not qualify execution. Reverify exact artifact and current approved trust before any later stage; never reuse evidence for replaced bytes or fallback to unqualified native/FFI loading.

## Master clause reconciliation R117 M22-008

[Pinned master clause M22-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1106-L1106) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m22-008). Reviewed-partial; design only, runtime NotRun.

Verify the existing signed binding to canonical manifest and exact artifact before deriving inspectable candidate identity; reject duplicate mandatory interpretation rather than choosing first or last occurrence. Signer trust, effective permission and runtime qualification remain distinct from integrity. A locally transportable artifact with changed unsigned placement metadata gains no execution or unreviewed native loading authority.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional extension metadata inspection is not execution qualification and outside first G1-V mainline. Exact artifact/manifest integrity and separately approved trust evidence permit only scoped inert verification; qualified PEX1 activation still requires runtime, permission and cost proofs. Any missing verification blocks candidate staging/activation without code loading or trusting display name.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

**Dependency guard:** Registry and security dependencies may furnish inert descriptor and governed trust evidence, not native loader, storage engine or interpreter authority. Manifest parsing must not import/execute host platform submodules as a shortcut. Unqualified evidence leaves candidate inert/refused; only approved owner lifecycle path may admit actual execution.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Candidate integrity worksheet.** Use controlled synthetic signed manifest and independently admitted trust record with matching exact artifact digest. Substitute artifact bytes while preserving manifest/signer then separately remove trust. Only exact valid trusted branch yields inert candidate; nothing runs or activates. Retain relevant canonical digest/signature evidence and startup counters, not any live signing material.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-extension-api/src/manifest.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | L47: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R114 | Review section |
| Serialization | L8: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R123 | Review section |
| Observability | L67: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1E9BC408B943A63CA1C9-813FFB0E44 | 12 | requirement_group |
| REQ-1E9BC408B943A63CA1C9-6D2BA34116 | 17 | requirement_group |
| TEST-1E9BC408B943A63CA1C9-A2E94225D0 | 22 | evidence_group |
| TEST-1E9BC408B943A63CA1C9-74354F9D29 | 67 | evidence_group |
| TEST-1E9BC408B943A63CA1C9-374CE85C3B | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/extension-api.md](../../../docs/implementation/crates/extension-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R088; L48: **VerifyManifestCandidate(artifact identity, canonical descriptor bytes, separate trust facts, policy/budget) → staged evidence or refusal.** Validate exact digest, schema and mandatory effect claims before consuming trust proof; drop private inspection state on refusal. Two identical signed candidate descriptors yield the same inert identity, while signed descriptor over different bytes cannot reuse prior evidence. No registration or activation by verification. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate required fields, trust, stable IDs, allowlisted evidence and declared effects before stage; never equate valid signature with grants; prohibit native extension loading, FFI adapters or unsafe dependencies.; existing IDs REQ-1E9BC408B943A63CA1C9-813FFB0E44, REQ-1E9BC408B943A63CA1C9-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R126; L102: **Dependency guard:** Registry and security dependencies may furnish inert descriptor and governed trust evidence, not native loader, storage engine or interpreter authority. Manifest parsing must not import/execute host platform submodules as a shortcut. Unqualified evidence leaves candidate inert/refused; only approved owner lifecycle path may admit actual execution.; existing IDs TEST-1E9BC408B943A63CA1C9-374CE85C3B | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R114; L84: **Failure decisions:** Artifact digest mismatch or unsupported mandatory effect blocks candidate verification, with no code load and inspection memory retired. Valid signature but unavailable independent trust evidence does not qualify execution. Reverify exact artifact and current approved trust before any later stage; never reuse evidence for replaced bytes or fallback to unqualified native/FFI loading. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R134; L108: **Candidate integrity worksheet.** Use controlled synthetic signed manifest and independently admitted trust record with matching exact artifact digest. Substitute artifact bytes while preserving manifest/signer then separately remove trust. Only exact valid trusted branch yields inert candidate; nothing runs or activates. Retain relevant canonical digest/signature evidence and startup counters, not any live signing material.; existing IDs TEST-1E9BC408B943A63CA1C9-374CE85C3B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1E9BC408B943A63CA1C9-813FFB0E44, REQ-1E9BC408B943A63CA1C9-6D2BA34116 and existing verification identifiers TEST-1E9BC408B943A63CA1C9-374CE85C3B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

VerifyManifestCandidate consumes canonical descriptor bytes, exact artifact identity and separate trust and policy evidence; yields inert candidate or refusal.

Controlling and related design paths: [capability.contract.md](capability.contract.md) · [extension.contract.md](extension.contract.md) · [registration.contract.md](../../samueldb-registry/src/registration.contract.md).

### Normative behaviour and paired acceptance

**REQ-1E9BC408B943A63CA1C9-R153-01.** Candidate descriptor validation MUST match signed digest to actual artifact bytes before staging.

**TEST-1E9BC408B943A63CA1C9-R153-01 (NotRun; verifies REQ-1E9BC408B943A63CA1C9-R153-01).** NotRun: Approve signed descriptor for bytes A then substitute bytes B before inspection; assert ArtifactMismatch and no candidate binding.

**REQ-1E9BC408B943A63CA1C9-R153-02.** A trusted signature MUST NOT authorize excluded effects such as native bridge loading.

**TEST-1E9BC408B943A63CA1C9-R153-02 (NotRun; verifies REQ-1E9BC408B943A63CA1C9-R153-02).** NotRun: Present signature-valid artifact declaring native linkage; assert UnsupportedCapability and no provider registration or activation.

### Applicability and remaining decisions

Manifest identity and trust are necessary but not permission, admission or execution.

**Open before D4:** Canonical encoding and qualified signature trust profile need owner evidence.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
