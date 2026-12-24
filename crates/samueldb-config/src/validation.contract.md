---
document_id: "SDB-DOC-2006354824B341FE13F3"
title: "Rust contract: crates/samueldb-config/src/validation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-config/src/validation.rs"
contract_level: 4
design_path: "crates/samueldb-config/src/validation.contract.md"
implementation_path: "crates/samueldb-config/src/validation.rs"
parent_contract: "docs/implementation/crates/config.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2006354824B341FE13F3-813FFB0E44","REQ-2006354824B341FE13F3-6D2BA34116","REQ-2006354824B341FE13F3-R153-01","REQ-2006354824B341FE13F3-R153-02","REQ-2006354824B341FE13F3-R193-01","REQ-2006354824B341FE13F3-R194-01","REQ-2006354824B341FE13F3-R195-01","REQ-2006354824B341FE13F3-R195-02"]
test_ids: ["TEST-2006354824B341FE13F3-A2E94225D0","TEST-2006354824B341FE13F3-FEAEA5B23F","TEST-2006354824B341FE13F3-765BC025D7","TEST-2006354824B341FE13F3-R153-01","TEST-2006354824B341FE13F3-R153-02","TEST-2006354824B341FE13F3-R193-01","TEST-2006354824B341FE13F3-R194-01","TEST-2006354824B341FE13F3-R195-01","TEST-2006354824B341FE13F3-R195-02"]
referenced_requirement_ids: ["F02"]
prior_document_sha256: "7419269ff44f3a2142c2b874407b4ba577eb9bfcf2f3647c7095353af47a799b"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "405d946dea17b760aa385ad271c1a16ecd58ff96f7432ab4f45b6e978134a3d8"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-2006354824B341FE13F3-813FFB0E44","REQ-2006354824B341FE13F3-6D2BA34116"],"dependency":["TEST-2006354824B341FE13F3-765BC025D7"],"verification":["TEST-2006354824B341FE13F3-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-2006354824B341FE13F3-R153-01","test":"TEST-2006354824B341FE13F3-R153-01","status":"NotRun"},{"requirement":"REQ-2006354824B341FE13F3-R153-02","test":"TEST-2006354824B341FE13F3-R153-02","status":"NotRun"},{"requirement":"REQ-2006354824B341FE13F3-R193-01","test":"TEST-2006354824B341FE13F3-R193-01","status":"NotRun"},{"requirement":"REQ-2006354824B341FE13F3-R194-01","test":"TEST-2006354824B341FE13F3-R194-01","status":"NotRun"},{"requirement":"REQ-2006354824B341FE13F3-R195-01","test":"TEST-2006354824B341FE13F3-R195-01","status":"NotRun"},{"requirement":"REQ-2006354824B341FE13F3-R195-02","test":"TEST-2006354824B341FE13F3-R195-02","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact candidate fingerprint encoding and complete schema/constraint registry."}
r194_review: {"disposition":"CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun","remaining_gate":"Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun."}
r195_review: {"disposition":"CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["CFG0-BUDGET-INSPECT: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-config/src/validation.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-config/src/validation.rs` · **Owner:** [config authority](../../../docs/implementation/crates/config.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../../docs/implementation/features/F02.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped typed input, expected schema/profile and epochs → accepted checked record or rejection

This file operates inside the config boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check lengths, domains, permissions and state prerequisites before effecting call; never add implied conversion

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidInput, Inexact, Unsupported or Denied as owner contract

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Schema epoch drift, forbidden field and over-bound input each refuse without staging mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Effective configuration and governed telemetry (R080)

Validate the whole candidate before publication, including critical unknowns, unsafe provider combinations and budget conversions. Invalid final field leaves the old epoch intact; never emit secret field values in rejection.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ValidateCandidate(canonical config, profile requirements, measured host bounds) → typed validation evidence or refusal.** Check mandatory transport, backed resource and host capability dependencies together before issuing evidence. A compatible direct volatile configuration validates with network disabled; requiring an unsupported host storage primitive refuses without activating a weaker provider. Discard unpublished effective candidate on fail.

## Paired interface R089 · O03

[Integration rule O03](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o03) · [Counterpart](../../../crates/samueldb-config/src/reload.contract.md).

**O03 producer → config Reload (crates/samueldb-config/src/reload.rs).** Validate a complete inert candidate against exact profile, host evidence and expected active generation, then return immutable validation proof bound to the candidate content. An unsupported required provider yields no proof; validation never publishes. Discard temporary candidates on denial.

## Implementation acceptance R095-OPS-10

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B10.** Validate a supported profile whose memory request fits its declared host resource and whose required storage primitives are proved; returns one immutable candidate proof. Remove a required primitive while retaining identical profile name and numeric limits: no proof or weaker provider start. Candidate buffers release in either case; active configuration remains unchanged.

## End-to-end schedule R098-O01-2

[Implementation schedule O01](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o01) · [Step 1](../../../crates/samueldb-config/src/config.contract.md#end-to-end-schedule-r098-o01-1) · [Step 3](../../../crates/samueldb-config/src/reload.contract.md#end-to-end-schedule-r098-o01-3). Documentary acceptance only; not executed.

**O01 · Validate.** Validate exact A and B against the same supported profile and evidence cut, yielding typed proofs bound individually to A and B at generation 5. Remove a required host fact after composing B in a refusal variant: no proof for B and an old proof for A cannot be substituted. Free temporary validation refs before any publish.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Configuration sign-off.** Bind candidate proof to exact bytes, supported profile and independently observed host capability evidence before publishing. Omit one required host primitive or reuse valid proof for a changed candidate; verify no transferable validation proof for that candidate and zero active epoch changes. Parse success and synthetic host labels cannot substitute actual provider evidence.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Resolve the candidate profile's declared feature and engine requirements against the registry view before checking host limits against parent accounting. Produce an immutable validation result for the config owner; owner compare-and-publish is a separate step. Unsupported profile dependency blocks activation, not just one field; no validator opens storage or upgrades the configuration speculatively.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unsupported provider primitive or unverified required candidate scope results in no validation proof, no activation and retirement of candidate evaluation refs. A proof matched to another candidate or host-evidence generation cannot certify this proposal. Revalidate complete exact candidate using current approved facts; never substitute development fallback or publish validated field prefix.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/367-r054-config-and-readiness-contract.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Validation output shall bind exact typed candidate, approved profile revision, observed host qualification and which prerequisite dimensions were checked. A proof for an older host/profile epoch does not remain valid merely because candidate bytes match. Reject missing current mandatory dimensions before publication; do not synthesize a permissive interpretation or postvalidate after a service opens.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** G1-V effective profile qualification requires exact candidate/profile and required host resource evidence, not arbitrary deployment-capability activation. Optional hosted/durable candidates need independent transport, provider and custody proof before activation. Without required current facts, no active profile proof; revalidate under exact evidence revision instead of using prior or development defaults.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

**Dependency guard:** Config can rely on core/resource/registry/error for inert typed capability and bounds, but not server, platform implementation or storage-native startup to prove candidate fields. Actual host evidence is supplied as admitted data. Lacking proof refuse validation; validation does not open endpoint/store or activate any validator-tested provider.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Host capability worksheet.** Fixture direct volatile profile has all required admitted host evidence but no network mode; exact supported candidate returns inert validation. Remove one mandatory storage/transport proof in corresponding qualified target variant, with otherwise identical settings. Independent owner counters must show no active profile or fallback startup. Record candidate/host-policy revisions and field-proof distinctions, not host secret values.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2006354824B341FE13F3-813FFB0E44 | 12 | requirement_group |
| REQ-2006354824B341FE13F3-6D2BA34116 | 17 | requirement_group |
| TEST-2006354824B341FE13F3-A2E94225D0 | 22 | evidence_group |
| TEST-2006354824B341FE13F3-FEAEA5B23F | 55 | evidence_group |
| TEST-2006354824B341FE13F3-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/config.md](../../../docs/implementation/crates/config.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: **ValidateCandidate(canonical config, profile requirements, measured host bounds) → typed validation evidence or refusal.** Check mandatory transport, backed resource and host capability dependencies together before issuing evidence. A compatible direct volatile configuration validates with network disabled; requiring an unsupported host storage primitive refuses without activating a weaker provider. Discard unpublished effective candidate on fail. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check lengths, domains, permissions and state prerequisites before effecting call; never add implied conversion; existing IDs REQ-2006354824B341FE13F3-813FFB0E44, REQ-2006354824B341FE13F3-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R126; L90: **Dependency guard:** Config can rely on core/resource/registry/error for inert typed capability and bounds, but not server, platform implementation or storage-native startup to prove candidate fields. Actual host evidence is supplied as admitted data. Lacking proof refuse validation; validation does not open endpoint/store or activate any validator-tested provider.; existing IDs TEST-2006354824B341FE13F3-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R114; L72: **Failure decisions:** Unsupported provider primitive or unverified required candidate scope results in no validation proof, no activation and retirement of candidate evaluation refs. A proof matched to another candidate or host-evidence generation cannot certify this proposal. Revalidate complete exact candidate using current approved facts; never substitute development fallback or publish validated field prefix. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: **Host capability worksheet.** Fixture direct volatile profile has all required admitted host evidence but no network mode; exact supported candidate returns inert validation. Remove one mandatory storage/transport proof in corresponding qualified target variant, with otherwise identical settings. Independent owner counters must show no active profile or fallback startup. Record candidate/host-policy revisions and field-proof distinctions, not host secret values.; existing IDs TEST-2006354824B341FE13F3-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-2006354824B341FE13F3-813FFB0E44, REQ-2006354824B341FE13F3-6D2BA34116 and existing verification identifiers TEST-2006354824B341FE13F3-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Whole typed candidate, expected profile/schema and observed bounds -> candidate-specific validated evidence or safe refusal.

Controlling and related design paths: [config.md](../../../docs/implementation/crates/config.md) · [config.contract.md](config.contract.md) · [reload.contract.md](reload.contract.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md).

### Normative behaviour and paired acceptance

**REQ-2006354824B341FE13F3-R153-01.** Validation MUST check dependencies across every required field before issuing a proof.

**TEST-2006354824B341FE13F3-R153-01 (NotRun; verifies REQ-2006354824B341FE13F3-R153-01).** NotRun: Create otherwise valid profile whose last field removes required transport while another field requires remote operation; refuse whole candidate.

**REQ-2006354824B341FE13F3-R153-02.** Validation MUST tie proof to canonical candidate identity and expected authority epochs; diagnostic MUST exclude secret field value.

**TEST-2006354824B341FE13F3-R153-02 (NotRun; verifies REQ-2006354824B341FE13F3-R153-02).** NotRun: Validate candidate A then present changed candidate B with secret sentinel in invalid field; require no reusable A proof and no sentinel in diagnostic.

### Applicability and remaining decisions

Validation cannot publish configuration, activate profile or establish platform proof.

**Open before D4:** Candidate identity representation and safe diagnostics need implementation evidence.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Perform validation over the full normalized candidate and selected dependency/profile registry; issue a proof only after each mandatory field constraint and cross-field relationship succeeds. Preserve first relevant failure category without exposing secret-valued operands; proof identifies exact candidate and authority snapshots rather than a mutable reference.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [config.contract.md](config.contract.md) · [reload.contract.md](reload.contract.md).

**REQ-2006354824B341FE13F3-R193-01.** No partially validated candidate or proof under a changed registry may enter reload admission.

**TEST-2006354824B341FE13F3-R193-01 (NotRun; verifies REQ-2006354824B341FE13F3-R193-01).** Candidate has valid storage settings but unresolved dependent policy profile; no proof. After registry rotation, a cached proof for same values is refused as mismatched basis.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact candidate fingerprint encoding and complete schema/constraint registry..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

### CFG0 typed layer shape and checked order

Normalize each borrowed layer independently into two fixed optional slots; entries are (FieldSelector, u64), Unsupported marker with no payload. len>2 impossible registry shape (LayerShape), no entry visits. Length 0–2: unsupported or duplicate flags recorded during one bounded pass; UnsupportedField precedes DuplicateField after each layer. Process layers deployment/session/operation. No string aliases or malformed numeric interpretation; outside typed API. Require both host cap Options present after all shapes and before value comparisons. Defaults basis validation precedes layers. Pass canonical complete maps/caps only to config, which owns scalar composition/relationship checks. Preserve data-before-operation widening and check active<=data after each layer. No reusable proof or serialization: bounded local inspection outcome, not transferable authority. Local refusal categories in Doc367 are not global diagnostic codes. No partial facts. Fixed slots, <=6 entry visits, safe iteration/comparison, no allocation or usize conversion of byte counts. Unknown, unsupported, absent prerequisites refuse even if Projection Neither.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [367-r054-config-and-readiness-contract.md](../../../docs/implementation/367-r054-config-and-readiness-contract.md) · [config.contract.md](config.contract.md) · [defaults.contract.md](defaults.contract.md).

**REQ-2006354824B341FE13F3-R194-01.** Validation MUST refuse malformed shape, unsupported/duplicate fields and absent host caps in that order before numeric composition and never admit partial maps.

**TEST-2006354824B341FE13F3-R194-01 (NotRun; verifies REQ-2006354824B341FE13F3-R194-01).** CFG0-V01 (proposed): overlength deployment with unsupported marker ⇒ LayerShape without entry visits; <=2 with unsupported ⇒ UnsupportedField; repeated data even same value ⇒ DuplicateField; absent cap valid shapes ⇒ MissingHostCap; reversed distinct entries produce same result. Neither still validates. u64::MAX requested value refuses if beyond seed without wrap.

**Design handoff disposition:** CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun.

**Remaining gate:** Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion crates/samueldb-config/src/validation.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): CFG0-BUDGET-INSPECT. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [config.contract.md](config.contract.md).

**REQ-2006354824B341FE13F3-R195-01.** Preserve the approved role boundary for CFG0-BUDGET-INSPECT; do not use its documented handoff to widen the component or assert execution.

**TEST-2006354824B341FE13F3-R195-01 (NotRun; verifies REQ-2006354824B341FE13F3-R195-01).** RV195-APPROVAL-validation.contract.md: verify this exact role against Rev194 scope membership CFG0-BUDGET-INSPECT; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 195 — Candidate design closure

CFG1 decoder rejects malformed syntax, shape and duplicate fields before typed normalization; existing CFG0 checks typed layer maps, host presence and scalar constraints independently, never bypassed by valid text. Fixture plan accepts complete typed Both report only.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [loader.contract.md](loader.contract.md) · [reload.contract.md](reload.contract.md).

**REQ-2006354824B341FE13F3-R195-02.** Valid text decoding MUST NOT replace CFG0 full validation or issue a plan under incomplete host evidence.

**TEST-2006354824B341FE13F3-R195-02 (NotRun; verifies REQ-2006354824B341FE13F3-R195-02).** Canonical data line valid but host cap missing ⇒ MissingHostCap, no fixture plan; duplicate parser fields rejected prior to composition; valid shape and compatible cap produce report.

**Design handoff disposition:** CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 233 — Fixed borrowed layer normalization

**REQ-2006354824B341FE13F3-R233-CFG-01.** Normalize each deployment/session/operation layer in order using two optional slots; overlength before entry visit, unsupported before duplicate, then require both caps before numerical composition. Explicit zero versus omission, no hidden projection bypass. CFG1 valid parsed entries do not bypass this validation. Scope remains the previously approved CFG0-BUDGET-INSPECT and/or CFG1-FIXTURE-TRANSITION exact local candidate only. No actual repository Cargo activation or deployment qualification.

**TEST-2006354824B341FE13F3-R233-CFG-01 (NotRun in design; verifies REQ-2006354824B341FE13F3-R233-CFG-01).** Shape ordering, unsupported and duplicate, missing cap versus widening, reversed order preserved, invalid Neither rejects. Standalone isolated exact source and feature build evidence recorded separately from this design.
