---
document_id: "SDB-DOC-1E9BC408B943A63CA1C9"
title: "Rust contract: crates/samueldb-extension-api/src/manifest.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-extension-api/src/manifest.rs"
contract_level: 4
design_path: "crates/samueldb-extension-api/src/manifest.contract.md"
implementation_path: "crates/samueldb-extension-api/src/manifest.rs"
parent_contract: "docs/implementation/crates/extension-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1E9BC408B943A63CA1C9-813FFB0E44","REQ-1E9BC408B943A63CA1C9-6D2BA34116","REQ-1E9BC408B943A63CA1C9-R153-01","REQ-1E9BC408B943A63CA1C9-R153-02","REQ-1E9BC408B943A63CA1C9-R193-01","REQ-1E9BC408B943A63CA1C9-R195-01","REQ-1E9BC408B943A63CA1C9-R196-01","REQ-1E9BC408B943A63CA1C9-R196-02","REQ-1E9BC408B943A63CA1C9-R233-01"]
test_ids: ["TEST-1E9BC408B943A63CA1C9-A2E94225D0","TEST-1E9BC408B943A63CA1C9-74354F9D29","TEST-1E9BC408B943A63CA1C9-374CE85C3B","TEST-1E9BC408B943A63CA1C9-R153-01","TEST-1E9BC408B943A63CA1C9-R153-02","TEST-1E9BC408B943A63CA1C9-R193-01","TEST-1E9BC408B943A63CA1C9-R195-01","TEST-1E9BC408B943A63CA1C9-R196-01","TEST-1E9BC408B943A63CA1C9-R196-02","TEST-1E9BC408B943A63CA1C9-R233-01"]
referenced_requirement_ids: ["F53","F63","P099"]
prior_document_sha256: "63f786ab43866e99e11b790700d405cab0e88b6daa7383697ab793b5532ea498"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ef280f372d1a34b6df679f8d3a22484684a0a8b6f5557d63530ff6b48fae78fc"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1E9BC408B943A63CA1C9-813FFB0E44","REQ-1E9BC408B943A63CA1C9-6D2BA34116"],"dependency":["TEST-1E9BC408B943A63CA1C9-374CE85C3B"],"verification":["TEST-1E9BC408B943A63CA1C9-374CE85C3B"]}}
paired_requirement_tests: [{"requirement":"REQ-1E9BC408B943A63CA1C9-R153-01","test":"TEST-1E9BC408B943A63CA1C9-R153-01","status":"NotRun"},{"requirement":"REQ-1E9BC408B943A63CA1C9-R153-02","test":"TEST-1E9BC408B943A63CA1C9-R153-02","status":"NotRun"},{"requirement":"REQ-1E9BC408B943A63CA1C9-R193-01","test":"TEST-1E9BC408B943A63CA1C9-R193-01","status":"NotRun"},{"requirement":"REQ-1E9BC408B943A63CA1C9-R195-01","test":"TEST-1E9BC408B943A63CA1C9-R195-01","status":"NotRun"},{"requirement":"REQ-1E9BC408B943A63CA1C9-R196-01","test":"TEST-1E9BC408B943A63CA1C9-R196-01","status":"NotRun"},{"requirement":"REQ-1E9BC408B943A63CA1C9-R196-02","test":"TEST-1E9BC408B943A63CA1C9-R196-02","status":"NotRun"},{"requirement":"REQ-1E9BC408B943A63CA1C9-R233-01","test":"TEST-1E9BC408B943A63CA1C9-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact manifest grammar, version registry and qualified trust/effect representation."}
r195_review: {"disposition":"EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["EXT0-BOOL-DESC: D4 scoped; runtime NotRun"]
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


## Revision 193 — Remaining source-companion contract reconciliation

Validate candidate manifest identity against its actual admitted bytes and complete declared effects before registration. Unknown mandatory capability refuses; unknown optional metadata cannot widen permissions or change required profile. Keep manifest validation, trust assessment and registration activation separate states.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [capability.contract.md](capability.contract.md) · [version.contract.md](version.contract.md).

**REQ-1E9BC408B943A63CA1C9-R193-01.** A manifest with trusted signature but unsupported mandatory feature cannot produce executable artifact admission.

**TEST-1E9BC408B943A63CA1C9-R193-01 (NotRun; verifies REQ-1E9BC408B943A63CA1C9-R193-01).** Manifest digest and trust evidence valid, but required effect unavailable in selected profile; inspect only under permitted scope, no activation or capability issue.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact manifest grammar, version registry and qualified trust/effect representation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### EXT0-BOOL-DESC selected local contract

Own inert descriptor shape ExtBoolDescR1, exact tuple Bool/graph-v1/cost-v1, argument_count and node_count u64, effects declared None or Unsupported. Validation checks exact tuple/lengths; no signature, canonical encoding, identity hash or registry mutation. Borrowing immutable descriptor cannot produce callable host permission.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md) · [181-pure-extension-budgets-and-determinism.md](../../../docs/implementation/181-pure-extension-budgets-and-determinism.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [183-pure-extension-evidence-and-boundaries.md](../../../docs/implementation/183-pure-extension-evidence-and-boundaries.md) · [version.contract.md](version.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [capability.contract.md](capability.contract.md) · [pure_validation.contract.md](pure_validation.contract.md) · [pure_eval.contract.md](pure_eval.contract.md) · [portable_function.contract.md](portable_function.contract.md) · [extension.contract.md](extension.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-1E9BC408B943A63CA1C9-R195-01.** Descriptor MUST bind exact selected tuple and graph/arg lengths without activation.

**TEST-1E9BC408B943A63CA1C9-R195-01 (NotRun; verifies REQ-1E9BC408B943A63CA1C9-R195-01).** Descriptor declares node_count 4 but actual graph has 3 ⇒ InvalidShape; nonempty effects ⇒ UnsupportedEffect; matching tuple/lengths passes to structural validation only.

**Design handoff disposition:** EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-extension-api/src/manifest.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): EXT0-BOOL-DESC. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1E9BC408B943A63CA1C9-R196-01.** Preserve exact approved role crates/samueldb-extension-api/src/manifest.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1E9BC408B943A63CA1C9-R196-01 (NotRun; verifies REQ-1E9BC408B943A63CA1C9-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-extension-api/src/manifest.contract.md membership and scope EXT0-BOOL-DESC with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. ext0-bool-desc -> tests/security/defensive_assurance.rs (relative ../../../tests/security/defensive_assurance.rs).

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [defensive_assurance.contract.md](../../../tests/security/defensive_assurance.contract.md).

**REQ-1E9BC408B943A63CA1C9-R196-02.** crates/samueldb-extension-api/src/manifest.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-1E9BC408B943A63CA1C9-R196-02 (NotRun; verifies REQ-1E9BC408B943A63CA1C9-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/security/defensive_assurance.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 233 — Effect-free inert descriptor admission

**REQ-1E9BC408B943A63CA1C9-R233-01.** ExtBoolDescR1 retains only exact local version, argument/node counts and declared effects. First match version and None effect; checked actual counts must match and graph nonempty before a structural pass. No signature, hashing or active registry. A private None-effect marker borrows the exact descriptor.

**TEST-1E9BC408B943A63CA1C9-R233-01 (NotRun; verifies REQ-1E9BC408B943A63CA1C9-R233-01).** Verify exact one-node positive shape, declared4/actual3 InvalidShape, unsupported effect/version refusal without touching evaluator fuel; actual private defensive attachment on exact EXT0 selected unit.

Prior approved design body preserved. Local selected test evidence is tracked separately from design traceability; no production profile, registry, deployment or repository build activation follows.
