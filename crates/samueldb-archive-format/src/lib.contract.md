---
document_id: "SDB-DOC-A82A17F8E76CD826F476"
title: "Contract: crates/samueldb-archive-format/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-archive-format/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-archive-format/src/lib.contract.md"
implementation_path: "crates/samueldb-archive-format/src/lib.rs"
parent_contract: "docs/implementation/crates/archive-format.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A82A17F8E76CD826F476-R153-01","REQ-A82A17F8E76CD826F476-R153-02","REQ-A82A17F8E76CD826F476-R162-01","REQ-A82A17F8E76CD826F476-R173-01","REQ-A82A17F8E76CD826F476-R193-01","REQ-A82A17F8E76CD826F476-R196-01","REQ-A82A17F8E76CD826F476-R197-01"]
test_ids: ["TEST-A82A17F8E76CD826F476-88F5CC3D8B","TEST-A82A17F8E76CD826F476-EE18F1FF61","TEST-A82A17F8E76CD826F476-R153-01","TEST-A82A17F8E76CD826F476-R153-02","TEST-A82A17F8E76CD826F476-R162-01","TEST-A82A17F8E76CD826F476-R173-01","TEST-A82A17F8E76CD826F476-R193-01","TEST-A82A17F8E76CD826F476-R196-01","TEST-A82A17F8E76CD826F476-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "c63db21962d39f0abe0079b371a7d192977ca71fdf7b1c9311147b7c8a69214e"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f9490b302702d0fabd46e0e05a37a3acd182e3b889517f297b5a2fd8522ffb39"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-A82A17F8E76CD826F476-EE18F1FF61"],"verification":["TEST-A82A17F8E76CD826F476-EE18F1FF61"]}}
paired_requirement_tests: [{"requirement":"REQ-A82A17F8E76CD826F476-R153-01","test":"TEST-A82A17F8E76CD826F476-R153-01","status":"NotRun"},{"requirement":"REQ-A82A17F8E76CD826F476-R153-02","test":"TEST-A82A17F8E76CD826F476-R153-02","status":"NotRun"},{"requirement":"REQ-A82A17F8E76CD826F476-R162-01","test":"TEST-A82A17F8E76CD826F476-R162-01","status":"NotRun"},{"requirement":"REQ-A82A17F8E76CD826F476-R173-01","test":"TEST-A82A17F8E76CD826F476-R173-01","status":"NotRun"},{"requirement":"REQ-A82A17F8E76CD826F476-R193-01","test":"TEST-A82A17F8E76CD826F476-R193-01","status":"NotRun"},{"requirement":"REQ-A82A17F8E76CD826F476-R196-01","test":"TEST-A82A17F8E76CD826F476-R196-01","status":"NotRun"},{"requirement":"REQ-A82A17F8E76CD826F476-R197-01","test":"TEST-A82A17F8E76CD826F476-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Public AP1 exact registered literal/member schemas, container, logical root and authority coverage remain unresolved. Private U1-F is not this crate activation."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified."}
approved_design_scopes: ["AP1-S1: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-archive-format/src/lib.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: archive-format. [Crate design](../../../docs/implementation/crates/archive-format.md) and [Safe Rust policy](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
ManifestView and ArchiveVerdict façade.

## Behavior and failure contract
Expose bounded first-party AP1 decoding and evidence without filesystem, storage-engine handles, trusted credential inputs from archives, or write operations.

## Required verification
Dependency test excludes runtime crates and any public import-publication function. Do not return success on an unsupported mode or when evidence is missing.

## AP1 verdict composition and lifecycle façades (R082)

Compose the result façade from bounded byte-source and separate trust-policy inputs. ManifestView is inert, not an admission proof; accepting an archive-provided signer identifier must not grant trust. Dependency/export fixtures prove there is no engine open, destination write or import-completion interface.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AP1 public façade accepts bounded read-only evidence and returns ManifestView, MemberVerification, CoverageReport and ArchiveVerdict at existing phases. Constructors for intermediate evidence that asserts verification remain within owning verifier; raw descriptors can only be inputs. Return phase-specific classifications and drain owned sources after failed scans. Fixture compile-level caller cannot turn a forged logical-coverage report into imported equivalence, which stays migration-owned.

## Paired interface R092 · P07

[Integration rule P07](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#p07) · [Counterpart](../../../crates/samueldb-backup/src/distributed_cut.contract.md).

P07 counterpart to backup/src/distributed_cut: AP1 façade consumes already selected authorized AP1 logical scopes and can verify its own exact coverage only; refuse physical backup artifacts before AP1 decode and never reclassify AP1 logical verdict as a distributed cut or restore result. Release read-only scratch on refusal without inspecting an unqualified physical artifact. Fixture structurally complete AP1 logical export from each shard does not attest compatible participant decision/apply or make physical backup restorable.

## Implementation acceptance R096-STORAGE-03

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate AP1-READ-ONLY-SEAM: use instrumented read-only archive source and an unreachable destination sentinel. Complete AP1 verification can emit structural and other proved scoped facts, but no filesystem mutation, destination authentication or import callback. Withhold independent trust proof and test that caller cannot pass the resulting structural verdict to a path requiring proven provenance. Release archive reads on refusal independently of result retention.

## End-to-end schedule R101-S07-1

[Implementation schedule S07](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#s07) · [Step 2](../../../crates/samueldb-backup/src/lib.contract.md#end-to-end-schedule-r101-s07-2) · [Step 3](../../../crates/samueldb-recovery/src/lib.contract.md#end-to-end-schedule-r101-s07-3). Documentary acceptance only; not executed.

S07 format proof, phase 1: Verify a complete AP1 logical inventory under an approved source scope. The positive verification reports only canonical logical coverage; the negative gives valid structure with missing required provenance. Neither report may fabricate B1 backup evidence or become a physical restore anchor. Hand off typed purpose and proof, not one generic verified boolean.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: the bounded AP1 façade target must expose witnessed parsing/provenance/logical coverage phases as separate outputs and maintain read-only source access. Use independently authored manifest and independent verifier verdict at same scope, then withhold the separate trust root. Any trusted equivalence, import or B1/H1 qualification from matching byte digest alone is a blocker. Observe read handle drain separately from verification completion.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: expose read-only AP1 parsing and phase-verdict boundary only after encoding/types and resource constraints exist; consume bounded authorized source and independent trust inputs, dispatch privately and return named verdict phases separately. External migration owns target authorization and staging. No storage/WAL/recovery/backup dependency or parse-and-import shortcut from recognizable shape or checksum.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: a supported exact AP1 read-only invocation can expose its scoped structure, provenance and coverage findings, but never writable archive/import authority. Wrong format, missing trust or incomplete coverage remains typed refusal or unverified as applicable; drop failed read resources without altering input. An authorized later verifier invocation needs same or independently selected exact scope, never B1/H1 recovery from a logical verdict.

## Master clause reconciliation R120 M39-253

[Pinned master clause M39-253](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2790-L2790) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-253). Reviewed-partial; design only, runtime NotRun.

Public AP1 compatibility tests should exercise expected profile selection, structural coverage and independent provenance as separate outward results. Test a physically valid B1/H1 artifact and a logical AP1 artifact with independently denied provenance: only AP1 structure may qualify for the latter, neither case grants import/readiness. Cross-check independently maintained read-only verifier without treating production parser re-execution as corroboration.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: optional AP1 is logical interchange verification only, first admissible under exact supported format/feature profile, bounded authorized read-only source and separately supplied provenance where required. Structural verdict does not establish trusted coverage, import or B1/H1 restore. Missing required role or trust keeps respective verdict unverified/refused and drains parser work without opening destination, writer or network access.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: public logical AP1 surface composes only allowed encoding/types/resource/error and supplied read-only proof context. No direct imports of storage provider, backup, migration or recovery to open target, obtain authority or widen scope. Unsupported required role/version and incomplete provenance leave limited verdict only; no trusted import or same-digest physical restore shortcut.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet AP1-PUBLIC-READ-ONLY-PHASES, NotRun: invoke planned façade with independently authored logical AP1 member set and affirmative structural evidence, then provide unknown provenance or a B1-shaped physical input. Expected exact distinction: structural AP1 verdict possible with unavailable provenance, physical B1 never dispatches as AP1. Reviewer retains phase outcomes, manifest hashes and zero target/storage mutation trace; no public import or recovery authority from success.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L28: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L16: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R110 | Review section |
| Data model | L40: literal candidate | Review context |
| Interfaces | L5: Interface and authority | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L18: Implementation handoff R088 | Review section |
| Concurrency | L70: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | L40: literal candidate | Review context |
| Resource safety | L52: literal candidate | Review context |
| Security | L28: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L54: Failure decisions R114 | Review section |
| Serialization | L1: Contract: crates/samueldb-archive-format/src/lib.rs | Review section |
| Compatibility | L66: Release qualification relevance R122 | Review section |
| Observability | L42: Implementation sign-off evidence R106 | Review section |
| Testing | L11: Required verification | Review section |
| Acceptance criteria | L30: Implementation acceptance R096-STORAGE-03 | Review section |
| Traceability | L9: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-A82A17F8E76CD826F476-88F5CC3D8B | 42 | evidence_group |
| TEST-A82A17F8E76CD826F476-EE18F1FF61 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/archive-format.md](../../../docs/implementation/crates/archive-format.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R088; L23: AP1 public façade accepts bounded read-only evidence and returns ManifestView, MemberVerification, CoverageReport and ArchiveVerdict at existing phases. Constructors for intermediate evidence that asserts verification remain within owning verifier; raw descriptors can only be inputs. Return phase-specific classifications and drain owned sources after failed scans. Fixture compile-level caller cannot turn a forged logical-coverage report into imported equivalence, which stays migration-owned. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R128; L77: Dependency check: public logical AP1 surface composes only allowed encoding/types/resource/error and supplied read-only proof context. No direct imports of storage provider, backup, migration or recovery to open target, obtain authority or widen scope. Unsupported required role/version and incomplete provenance leave limited verdict only; no trusted import or same-digest physical restore shortcut.; existing IDs TEST-A82A17F8E76CD826F476-EE18F1FF61 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R114; L59: Failure decision: a supported exact AP1 read-only invocation can expose its scoped structure, provenance and coverage findings, but never writable archive/import authority. Wrong format, missing trust or incomplete coverage remains typed refusal or unverified as applicable; drop failed read resources without altering input. An authorized later verifier invocation needs same or independently selected exact scope, never B1/H1 recovery from a logical verdict. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R134; L83: Worksheet AP1-PUBLIC-READ-ONLY-PHASES, NotRun: invoke planned façade with independently authored logical AP1 member set and affirmative structural evidence, then provide unknown provenance or a B1-shaped physical input. Expected exact distinction: structural AP1 verdict possible with unavailable provenance, physical B1 never dispatches as AP1. Reviewer retains phase outcomes, manifest hashes and zero target/storage mutation trace; no public import or recovery authority from success.; existing IDs TEST-A82A17F8E76CD826F476-EE18F1FF61 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bounded read-only AP1 interface -> owned ManifestView, MemberVerification, CoverageReport and ArchiveVerdict at separate phases.

Controlling and related design paths: [archive-format.md](../../../docs/implementation/crates/archive-format.md) · [mod.contract.md](ap1/mod.contract.md) · [error.contract.md](error.contract.md).

### Normative behaviour and paired acceptance

**REQ-A82A17F8E76CD826F476-R153-01.** Public facade MUST NOT expose filesystem write or restore-promotion handles as AP1 verification outputs.

**TEST-A82A17F8E76CD826F476-R153-01 (NotRun; verifies REQ-A82A17F8E76CD826F476-R153-01).** NotRun: Compile public API probe expecting a writer lease from ArchiveVerdict; verify surface excludes it.

**REQ-A82A17F8E76CD826F476-R153-02.** The facade MUST require caller-selected supported AP1 mode before issuing parse views.

**TEST-A82A17F8E76CD826F476-R153-02 (NotRun; verifies REQ-A82A17F8E76CD826F476-R153-02).** NotRun: Request unknown AP1 profile on valid bytes; no automatic default parse or member observation is returned.

### Applicability and remaining decisions

First-party decoder is not independent parity oracle and cannot adopt writes.

**Open before D4:** Public signatures and supported profile matrix remain to be compiled and qualified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

AP1/archive-format facade must not be implied by newly documented B1-ID1/H1-ID1 variants or archive feature names. Existing AP1 schemas, modes and graph remain distinct.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [77-d1c-b1-archive-byte-format.md](../../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [94-d1c-h1-binary-extent.md](../../../docs/implementation/94-d1c-h1-binary-extent.md).

**REQ-A82A17F8E76CD826F476-R162-01.** The archive-format facade MUST preserve independent AP1 entry selection and refuse unspecified B/H variant activation; shared reader utilities cannot promote scope or import mode.

**TEST-A82A17F8E76CD826F476-R162-01 (NotRun; verifies REQ-A82A17F8E76CD826F476-R162-01).** NotRun: Select AP1-only and submit B1-ID1/H1-ID1 metadata. Receiver returns unsupported and takes no publication, provider, or AP1 activation path.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 173 — Portable archive structural verification

Read-only portable logical design only. Compare exact selected AP1 identity, never reclassify physical B1/H1/ID1/F1/WAL. No new registry assignments, algorithms, native paths, export/import authority, code, build graph or runtime qualification.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [manifest.contract.md](ap1/manifest.contract.md) · [member.contract.md](ap1/member.contract.md) · [mod.contract.md](ap1/verify/mod.contract.md) · [coverage.contract.md](ap1/verify/coverage.contract.md) · [mod.contract.md](ap1/mod.contract.md) · [error.contract.md](error.contract.md).

**REQ-A82A17F8E76CD826F476-R173-01.** Archive facade MUST accept only injected authorized bounded immutable read source and independent expected context; expose typed phase evidence whose verified constructors stay owner-private and scope/format-bound. Parameterized synthetic coverage accepts no raw struct as trusted evidence and produces distinct design verification status, never wire-ready. No path discovery/open, unpack/extract, destination I/O, recovery/WAL/writer token, credential lookup, import commit or fallback exposed.

**TEST-A82A17F8E76CD826F476-R173-01 (NotRun; verifies REQ-A82A17F8E76CD826F476-R173-01).** NotRun: Compile-negative caller attempts to construct verified scoped coverage from a parsed manifest, pass parameterized synthetic observation as established AP1 trust evidence, or obtain destination writer/open path handle; all unavailable, while bounded read-only verdict path is still representable.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

The facade owns only qualified type exposure. Exported view/result construction cannot be authorized by filename, parsed length, or by the availability of the private app implementation. Ensure consumers cannot obtain a public writable restore token from a structural view. Keep unselected registry-dependent operations absent or refused under the recorded feature contract; importing the facade must not open paths, allocate providers or admit a format.

Controlling design references: [archive-format.md](../../../docs/implementation/crates/archive-format.md) · [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [mod.contract.md](ap1/mod.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-A82A17F8E76CD826F476-R193-01.** Archive facade MUST separate unselected public AP1 capability from standalone U1-F fixture-only inspection.

**TEST-A82A17F8E76CD826F476-R193-01 (NotRun; verifies REQ-A82A17F8E76CD826F476-R193-01).** With private fixture selection available and public AP1 unselected, import facade and attempt public inspect/restore capability. Zero file/provider opens on import; no public AP1 success or writer authority from a fixture result.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Public AP1 exact registered literal/member schemas, container, logical root and authority coverage remain unresolved. Private U1-F is not this crate activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Default-off seven exact structural source roles lib,error,ap1/{mod,manifest,member},ap1/verify/{mod,coverage}; Encoding stored-byte digest subcell, Resource and Error only. Positive opaque structural verifier on independently admitted immutable source and context, not real path/archive writer/extractor or public logical coverage. No unchecked ManifestView or MemberSpec, raw member access, trust/freshness/signature, receipt, import or restore authority. Candidate scoped public registry proposal requires exact owner approval and future independent same-version reader interoperability before shipping public format; U1-F existing private app unchanged/dependency-independent. Full public typed AP1 held, no real provider/transport selected. Prior public unqualified clauses remain controlling outside exact proposed subset.

Controlling design references: [archive-format.md](../../../docs/implementation/crates/archive-format.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [mod.contract.md](ap1/mod.contract.md) · [mod.contract.md](ap1/verify/mod.contract.md).

**REQ-A82A17F8E76CD826F476-R196-01.** AP1-S1 facade MUST expose positive exact structural result only after full selected composition, no unverified views or transfer to logical/import authority.

**TEST-A82A17F8E76CD826F476-R196-01 (NotRun; verifies REQ-A82A17F8E76CD826F476-R196-01).** AS-07: selected admitted immutable fixture returns only StructurallyValidUnauthenticated; U1-F/typed/host requests unselected, no authority into migration. Independent same-version cross-reader evidence NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-archive-format/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): AP1-S1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [archive-format.md](../../../docs/implementation/crates/archive-format.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-A82A17F8E76CD826F476-R197-01.** Preserve exact approved role crates/samueldb-archive-format/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-A82A17F8E76CD826F476-R197-01 (NotRun; verifies REQ-A82A17F8E76CD826F476-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-archive-format/src/lib.contract.md membership and scope AP1-S1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Exact selected inert fixture implementation

**REQ-A82A17F8E76CD826F476-R235-FIXTURE-01.** Separate default-off AP1-S1 exact structural companion-only facade; one redacted structural verdict after capture drainage and final check, no public trust or import. Prior broader runtime and protected cryptographic activation remain held.

**TEST-A82A17F8E76CD826F476-R235-FIXTURE-01 (NotRun in design; verifies REQ-A82A17F8E76CD826F476-R235-FIXTURE-01).** Execute selected approved fixture positive and exact mismatch/coverage/scope controls, check charged cleanup and no partial result. Actual selected graph and runtime evidence recorded separately.
