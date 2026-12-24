---
document_id: "SDB-DOC-924794401085ED40D716"
title: "Build contract: crates/samueldb-protocol/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-protocol/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-protocol/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-protocol/Cargo.toml"
parent_contract: "docs/implementation/crates/protocol.md"
parent_basis: "owner crate"
dependencies: ["encoding","core","types","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-924794401085ED40D716-074848E0F6","REQ-924794401085ED40D716-2649C12C29","REQ-924794401085ED40D716-39988937F7","REQ-924794401085ED40D716-BBFC16FDE3","REQ-924794401085ED40D716-8BDBFFB283","REQ-924794401085ED40D716-5831A23246","REQ-924794401085ED40D716-FA19F47C71","REQ-924794401085ED40D716-R154-01","REQ-924794401085ED40D716-R154-02","REQ-924794401085ED40D716-R194-01","REQ-924794401085ED40D716-R195-01","REQ-924794401085ED40D716-R195-02","REQ-924794401085ED40D716-R196-01","REQ-924794401085ED40D716-R235-01","REQ-924794401085ED40D716-R237-01"]
test_ids: ["TEST-924794401085ED40D716-9A8163E88B","TEST-924794401085ED40D716-R154-01","TEST-924794401085ED40D716-R154-02","TEST-924794401085ED40D716-R194-01","TEST-924794401085ED40D716-R195-01","TEST-924794401085ED40D716-R195-02","TEST-924794401085ED40D716-R196-01","TEST-924794401085ED40D716-R235-01","TEST-924794401085ED40D716-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "5fea74a49faa2b7142d487b740d4816f8d9be679da64a5930bd3a1b0aaeb5efe"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9190dd11e9aff2d0769ff5910982904b34745b823c40d1e652c1bdb98e5484b0"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-924794401085ED40D716-074848E0F6","REQ-924794401085ED40D716-2649C12C29"],"requirements":["REQ-924794401085ED40D716-39988937F7","REQ-924794401085ED40D716-BBFC16FDE3"],"dependency":["REQ-924794401085ED40D716-074848E0F6","REQ-924794401085ED40D716-2649C12C29"],"failure":["REQ-924794401085ED40D716-5831A23246","REQ-924794401085ED40D716-FA19F47C71"],"verification":["TEST-924794401085ED40D716-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-924794401085ED40D716-R154-01","test":"TEST-924794401085ED40D716-R154-01","status":"NotRun"},{"requirement":"REQ-924794401085ED40D716-R154-02","test":"TEST-924794401085ED40D716-R154-02","status":"NotRun"},{"requirement":"REQ-924794401085ED40D716-R194-01","test":"TEST-924794401085ED40D716-R194-01","status":"NotRun"},{"requirement":"REQ-924794401085ED40D716-R195-01","test":"TEST-924794401085ED40D716-R195-01","status":"NotRun"},{"requirement":"REQ-924794401085ED40D716-R195-02","test":"TEST-924794401085ED40D716-R195-02","status":"NotRun"},{"requirement":"REQ-924794401085ED40D716-R196-01","test":"TEST-924794401085ED40D716-R196-01","status":"NotRun"},{"requirement":"REQ-924794401085ED40D716-R235-01","test":"TEST-924794401085ED40D716-R235-01","status":"NotRun"},{"requirement":"REQ-924794401085ED40D716-R237-01","test":"TEST-924794401085ED40D716-R237-01","status":"NotRun"}]
r194_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit","remaining_gate":"Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun"}
r195_review: {"disposition":"Proposed design declaration only, existing owner scopes retained; exact new verification target authorization required","remaining_gate":"Owner review and approval of target matrix, implementation/actual selected unit evidence NotRun."}
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-protocol/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-protocol`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/protocol.md) governs implementation. The planned crate role is: Encode W1 validated frames and scoped negotiation; no deciding transaction durability in transport.

Public boundary: WireHeader,Handshake,Request,ServerFrame,EncodedStatus.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-server` or transfer that owner’s authority into `samueldb-protocol`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-encoding`, `samueldb-core`, `samueldb-types`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed protocol activation record + pinned workspace policy
   ↓
crates/samueldb-protocol/Cargo.toml
   ↓
locked resolved package units + protocol crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-protocol`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-protocol` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-PROTOCOL-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-PROTOCOL-02: inject a direct normal dependency on `samueldb-server`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-PROTOCOL-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Encode W1 validated frames and scoped negotiation; no deciding transaction durability in transport. All runtime and Cargo execution remain NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L1: Ownership | Review section |
| Does not own | L7: Does not own | Review section |
| Requirements | L11: Invariants | Review section |
| Invariants | L11: Invariants | Review section |
| Dependencies | L3: literal candidate | Review context |
| Data model | L15: literal candidate | Review context |
| Interfaces | L5: literal candidate | Review context |
| Behaviour | L51: literal candidate | Review context |
| Integration | L17: Integration | Review section |
| Concurrency | L35: literal candidate | Review context |
| Scalability | L29: Scalability | Review section |
| Determinism | L33: Determinism | Review section |
| Resource safety | L37: Resource safety | Review section |
| Security | L39: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L45: Serialization | Review section |
| Compatibility | L9: literal candidate | Review context |
| Observability | L31: literal candidate | Review context |
| Testing | L49: Testing | Review section |
| Acceptance criteria | L39: literal candidate | Review context |
| Traceability | L37: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-924794401085ED40D716-074848E0F6 | 1 | requirement_group |
| REQ-924794401085ED40D716-2649C12C29 | 7 | requirement_group |
| REQ-924794401085ED40D716-39988937F7 | 11 | requirement_group |
| REQ-924794401085ED40D716-BBFC16FDE3 | 17 | requirement_group |
| REQ-924794401085ED40D716-8BDBFFB283 | 37 | requirement_group |
| REQ-924794401085ED40D716-5831A23246 | 41 | requirement_group |
| REQ-924794401085ED40D716-FA19F47C71 | 45 | requirement_group |
| TEST-924794401085ED40D716-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/protocol.md](../../docs/implementation/crates/protocol.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `encoding`, `core`, `types`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-protocol/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-protocol`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/protocol.md) governs implementation. The planned crate role is: Encode W1 validated frames and scoped negotiation; no deciding transaction durability in trans […]; existing IDs REQ-924794401085ED40D716-074848E0F6, REQ-924794401085ED40D716-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-encoding`, `samueldb-core`, `samueldb-types`, `samueldb-resource`, `samueldb-error`.; existing IDs REQ-924794401085ED40D716-39988937F7, REQ-924794401085ED40D716-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-protocol/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-protocol`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/protocol.md) governs implementation. The planned crate role is: Encode W1 validated frames and scoped negotiation; no deciding transaction durability in trans […]; existing IDs REQ-924794401085ED40D716-074848E0F6, REQ-924794401085ED40D716-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-protocol` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-924794401085ED40D716-5831A23246, REQ-924794401085ED40D716-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-PROTOCOL-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-PROTOCOL-02: inject a direct normal dependency on `samueldb-server`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-PROTOCOL-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an indepen […]; existing IDs TEST-924794401085ED40D716-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-924794401085ED40D716-39988937F7, REQ-924794401085ED40D716-BBFC16FDE3 and existing verification identifiers TEST-924794401085ED40D716-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Planned protocol target and strict qualified dependency declaration, not an active Cargo file.

Controlling and related design paths: [protocol.md](../../docs/implementation/crates/protocol.md).

### Normative behaviour and paired acceptance

**REQ-924794401085ED40D716-R154-01.** MUST limit direct internal edges to reviewed encoding/core/types/resource/error candidates, never introduce server owner as reverse dependency

**TEST-924794401085ED40D716-R154-01 (NotRun; verifies REQ-924794401085ED40D716-R154-01).** NotRun: inject server crate as optional build dependency in selected W1 target and verify graph gate blocks

**REQ-924794401085ED40D716-R154-02.** MUST bind feature admission to full exact build graph and target, not default protocol target success

**TEST-924794401085ED40D716-R154-02 (NotRun; verifies REQ-924794401085ED40D716-R154-02).** NotRun: attempt activated codec target with an unknown dependency provenance despite default passing; assert that target remains unqualified

### Applicability and remaining decisions

Only the existing protocol owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 194 — Scoped design closure

Candidate design selector w1-inert-reference is default off and selects only the existing library root plus module declarations framing, message, version, negotiation, error. These six source roles are the entire direct selected module closure; no codec.rs, handshake.rs, external dependency or executable target. Exactly samueldb-resource and samueldb-error are selected direct normal internal dependencies under this selector; only existing qualified owner identities, no broad feature union, no dev/build/proc-macro or external dependencies in protocol cell. Future inline tests use selected owners only. No active Cargo TOML, resolved selected graph or test execution is implied. Resource/Error transitive graph, host/toolchain and exact normal+test units must be independently recorded and screened under Safe Rust before authorized build. Do not select incomplete wider protocol modes as fallback. This does not alter the existing allowed direct dependency ceiling.

Exact native design dependency selection: Resource and Error normal edges both select their existing g1-v profiles with defaults off on x86_64-unknown-linux-gnu, edition2021. Resource has Error as its only selected normal edge, Error has none; both have zero selected dev/build edges. The selected 15 inherited source companions are crates/samueldb-resource/src/accounting.rs, crates/samueldb-resource/src/admission.rs, crates/samueldb-resource/src/backpressure.rs, crates/samueldb-resource/src/budget.rs, crates/samueldb-resource/src/estimate.rs, crates/samueldb-resource/src/lib.rs, crates/samueldb-resource/src/reservation.rs, crates/samueldb-resource/src/usage.rs, crates/samueldb-error/src/diagnostic.rs, crates/samueldb-error/src/error.rs, crates/samueldb-error/src/error_category.rs, crates/samueldb-error/src/error_code.rs, crates/samueldb-error/src/error_context.rs, crates/samueldb-error/src/lib.rs, crates/samueldb-error/src/result.rs. The complete selected design role count is 21 (6 Protocol + 8 Resource + 7 Error), no new package edges beyond the two already allowed Protocol edges in this separate profile. Actual resolved Rust units remain NotRun.

Controlling design references: [protocol.md](../../docs/implementation/crates/protocol.md) · [187-w1-independent-qualification.md](../../docs/implementation/187-w1-independent-qualification.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../samueldb-resource/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../samueldb-error/Cargo.toml.contract.md).

**REQ-924794401085ED40D716-R194-01.** The W1-INERT0 manifest design MUST select exactly six existing protocol roles and two inherited direct normal edges, with default off and no additional target.

**TEST-924794401085ED40D716-R194-01 (NotRun; verifies REQ-924794401085ED40D716-R194-01).** WI-07: an attempted protocol→Encoding edge or inclusion of codec.rs in inert selection fails selected-design boundary; no claim actual resolution or compilation occurred.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit.

**Remaining gate:** Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Candidate design closure

W1-HSSTEP0 proposed package activation design only: The proposed selector w1-hsstep0-reference is default off; exact selected protocol roles: lib.rs, handshake.rs. Normal direct edges protocol→Resource and protocol→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 17 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The existing allowed edges remain a ceiling, not implicit activation. Inline tests in existing selected files only; no active Cargo manifest or lock/source change. Do not combine this selector with broader profiles by default.

Controlling design references: [protocol.md](../../docs/implementation/crates/protocol.md) · [185-w1-authenticated-session-binding.md](../../docs/implementation/185-w1-authenticated-session-binding.md) · [lib.contract.md](src/lib.contract.md) · [handshake.contract.md](src/handshake.contract.md).

**REQ-924794401085ED40D716-R195-01.** W1-HSSTEP0 selector MUST be default-off with exact planned source/edge closure only.

**TEST-924794401085ED40D716-R195-01 (NotRun; verifies REQ-924794401085ED40D716-R195-01).** W1-HSSTEP0: test selecting any excluded module/edge or broader public capability in this selected cell; must fail design closure. Actual cargo checks NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 195 — Candidate design closure

Independent verification-only addition proposal: existing protocol library w1-inert-reference selector, defaults off, exact native six owner source roles (src/lib.rs, framing.rs, message.rs, version.rs, negotiation.rs, error.rs), normal direct Resource and Error existing g1-v, no build/dev/external edges. Preserve already approved inline fixtures. Declare only explicit integration test driver_protocol path ../../tests/compatibility/driver_protocol.rs and w1_scoped_sessions path ../../tests/compatibility/w1_scoped_sessions.rs from crates/samueldb-protocol/Cargo.toml, matching w1-inert-reference required feature and explicit named invocation. No other test target, no automatic discovery, no exposed session, handshake, codec or transport module. Source-role delta only these two independently selected existing test paths; same previously approved 21 source-role owner closure (6 Protocol + 8 Resource + 7 Error). New target admission only, not product codec/version or actual Cargo change.

Controlling design references: [protocol.md](../../docs/implementation/crates/protocol.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [187-w1-independent-qualification.md](../../docs/implementation/187-w1-independent-qualification.md) · [driver_protocol.contract.md](../../tests/compatibility/driver_protocol.contract.md) · [w1_scoped_sessions.contract.md](../../tests/compatibility/w1_scoped_sessions.contract.md).

**REQ-924794401085ED40D716-R195-02.** The new inert compatibility targets MUST reuse the exact existing owner graph and expose only inert structure and whole-bundle fixture choices.

**TEST-924794401085ED40D716-R195-02 (NotRun; verifies REQ-924794401085ED40D716-R195-02).** NotRun: compare selected graph and the six Protocol plus fifteen inherited Resource/Error module paths to approved WI07; a separate test entry may contain only its declared source path. Add handshake.rs or credential/session import and reject the altered graph. Actual public lifetime and unit evidence remains NotRun.

**Design handoff disposition:** Proposed design declaration only, existing owner scopes retained; exact new verification target authorization required.

**Remaining gate:** Owner review and approval of target matrix, implementation/actual selected unit evidence NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

Protocol w1-hello-codec0-reference (default off) selects exactly lib, codec, framing, message, error. Three exact direct normal edges Encoding/cv1-hello-map0-reference, Resource/g1-v, Error/g1-v defaults off; no handshake, negotiation/version, Core, Types, transport/other server profile or existing W1-INERT0 union. Resource→Error, Error→none; eight Resource and seven Error selected roles as previously approved, exact combined design count 27 (5 Protocol +7 Encoding +15 inherited). Native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo1.97.1. No actual source/manifests, selected units, package install, code/build or runtime qualifies.

Controlling design references: [protocol.md](../../docs/implementation/crates/protocol.md) · [187-w1-independent-qualification.md](../../docs/implementation/187-w1-independent-qualification.md) · [Cargo.toml.contract.md](../samueldb-encoding/Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [codec.contract.md](src/codec.contract.md) · [framing.contract.md](src/framing.contract.md) · [message.contract.md](src/message.contract.md) · [error.contract.md](src/error.contract.md).

**REQ-924794401085ED40D716-R196-01.** Hello codec selector MUST select exact five Protocol and inherited Encoding owner units only, default-off.

**TEST-924794401085ED40D716-R196-01 (NotRun; verifies REQ-924794401085ED40D716-R196-01).** HC0-05 actual selected graph must match candidate and no other features/targets; NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-924794401085ED40D716-R235-01: Materialize the exact approved existing local fixture package candidate as non-default workspace member under its selected default-off feature and explicit single library root. Root admission separately reconciles all internal lock identities; no automatic targets, external/dev/build/proc-macro additions or runtime profile activation. Preserve the exact earlier named role and dependency ceilings.

TEST-924794401085ED40D716-R235-01: Independently inspect selected package Cargo tree, source dep-info, default-off and exact feature test/Clippy. For multi-cell Protocol reject mixed selectors; index family evidence retains prior external host fixtures where direct Platform/Registry edges excluded. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.


## Revision 237 — Selected inert verification attachment

**REQ-924794401085ED40D716-R237-01.** Admit exactly the two previously scoped explicit native standard integration test targets driver_protocol and w1_scoped_sessions with required w1-inert-reference only; no new normal/development/build dependencies, default remains empty, and no live session, wire payload, provider or executable authority. Their exact own contracts define fixed independent expected observations.

**TEST-924794401085ED40D716-R237-01 (NotRun in design; verifies REQ-924794401085ED40D716-R237-01).** Compile the exact approved native selected unit graph and execute the fixed positive/refusal fixtures with independent expected values and measured resource settlement. Actual selected local evidence is indexed separately; no production qualification.
