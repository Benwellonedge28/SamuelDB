---
document_id: "SDB-DOC-237F1E627262DB3342C9"
title: "Contract: crates/samueldb-archive-format/src/ap1/manifest.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 183
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-archive-format/src/ap1/manifest.rs"
contract_level: 4
design_path: "crates/samueldb-archive-format/src/ap1/manifest.contract.md"
implementation_path: "crates/samueldb-archive-format/src/ap1/manifest.rs"
parent_contract: "docs/implementation/crates/archive-format.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-237F1E627262DB3342C9-R153-01","REQ-237F1E627262DB3342C9-R153-02","REQ-237F1E627262DB3342C9-R165-01","REQ-237F1E627262DB3342C9-R173-01","REQ-237F1E627262DB3342C9-R174-01","REQ-237F1E627262DB3342C9-R183-01"]
test_ids: ["TEST-237F1E627262DB3342C9-E2D51FA9E8","TEST-237F1E627262DB3342C9-9F9797D6C9","TEST-237F1E627262DB3342C9-R153-01","TEST-237F1E627262DB3342C9-R153-02","TEST-237F1E627262DB3342C9-R165-01","TEST-237F1E627262DB3342C9-R173-01","TEST-237F1E627262DB3342C9-R174-01","TEST-237F1E627262DB3342C9-R183-01"]
referenced_requirement_ids: []
prior_document_sha256: "5e56a8768f462d0e4b99a0926cad4593c963ed0d51e66047166f31dca920c8f9"
source_revision: "Rev145"
coverage_status: "U1-F structural decision order design; no activation"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d12997b91dfc4487b55478f051844b7ffb3f25282bbdda9bb807c6c6da33cc73"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-237F1E627262DB3342C9-9F9797D6C9"],"verification":["TEST-237F1E627262DB3342C9-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-237F1E627262DB3342C9-R153-01","test":"TEST-237F1E627262DB3342C9-R153-01","status":"NotRun"},{"requirement":"REQ-237F1E627262DB3342C9-R153-02","test":"TEST-237F1E627262DB3342C9-R153-02","status":"NotRun"},{"requirement":"REQ-237F1E627262DB3342C9-R165-01","test":"TEST-237F1E627262DB3342C9-R165-01","status":"NotRun"},{"requirement":"REQ-237F1E627262DB3342C9-R173-01","test":"TEST-237F1E627262DB3342C9-R173-01","status":"NotRun"},{"requirement":"REQ-237F1E627262DB3342C9-R174-01","test":"TEST-237F1E627262DB3342C9-R174-01","status":"NotRun"},{"requirement":"REQ-237F1E627262DB3342C9-R183-01","test":"TEST-237F1E627262DB3342C9-R183-01","status":"NotRun"}]
---

# Contract: crates/samueldb-archive-format/src/ap1/manifest.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: archive-format. [Crate design](../../../../docs/implementation/crates/archive-format.md) and [Safe Rust policy](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
CV1 bytes to ManifestView.

## Behavior and failure contract
Verify exact canonical map, scoped unique member descriptors and approved required versions before access to members; no inferred defaults.

## Required verification
Reject duplicate descriptor, unsupported feature, scope mismatch and length/count reservation failure. Do not return success on an unsupported mode or when evidence is missing.

## Portable archive and independently witnessed drills (R078)

Standalone inventory fixes supported required capability and member kinds independent of exporter. Repeated reference can share one entry only when exact class, identity, scope, length and digest agree. Refuse unknown required profile before any protected member listing.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AP1 manifest parsing receives bounded candidate bytes and expected format role. Validate exact registered fields, member identity uniqueness and referenced requirements before producing a structured inventory for coverage verification. Release temporary entries on refusal. Fixture duplicate member appears to fill count but cannot satisfy two role obligations; a parsed manifest alone never adopts a backup.

## Paired interface R089 · S10

[Integration rule S10](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s10) · [Counterpart](../../../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md).

S10 producer to archive-format/src/ap1/verify/coverage: provide only bounded exact AP1 role/member requirements and scoped descriptors after version/required-feature and canonical uniqueness validation. Parsing establishes expected requirements, not actual coverage or authority; unwind partially admitted descriptors on duplicate. Fixture one expected role cannot be silently removed or repeated to make actual member count agree.

## Implementation acceptance R094-STORAGE-24

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate AP1-MEMBER-INVENTORY: check explicit AP1 version/scope, bounded canonical manifest and exact required descriptors before member streaming. Fixture declared valid member count with one duplicated role/identity and missing required reference: fail actual completeness even if gross count fits budget. Release transient manifest storage on failure; no credential discovery or B1/H1 format fallback.

## End-to-end schedule R098-S07-1

[Implementation schedule S07](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s07) · [Step 2](../../../../crates/samueldb-archive-format/src/ap1/member.contract.md#end-to-end-schedule-r098-s07-2) · [Step 3](../../../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#end-to-end-schedule-r098-s07-3). Documentary acceptance only; not executed.

S07 AP1 inventory, phase 1: bounded exact logical AP1 manifest names two scoped required members with distinct roles; one malformed control swaps role requirements to duplicate a role. Parse and reject invalid inventory without touching destination or physical profile. Valid manifest yields expected descriptors only, not member verification; release partial parser state after malformed input.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: AP1 read-only verifier target records bounded manifest extent, declared descriptors and unique exact admitted requirements. Independent malformed fixture repeats one member identity or role and omits another while keeping total count and byte limits plausible. Any accepted complete inventory, late dispatch to F1/B1 or diagnostic payload leak blocks signoff. Well-scoped canonical control creates descriptive member requirements only, not provenance or import authority.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: after encoding/types resources supply canonical bounded scalar and length decoding, admit only chosen AP1 manifest profile and capture exact role/member requirements within read-only evidence. Return bounded descriptive inventory for AP1 member/coverage steps; trust authority and controlled import are external owners. Do not require backup/recovery/WAL crates, and reject unknown required metadata rather than falling through to physical F1/B1 interpretation.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: supported canonical exact AP1 manifest yields descriptive member expectations only. Duplicate identity/role ambiguity or required unknown feature blocks complete manifest despite matching count; never try B1/F1 parser automatically. Return bounded parse reservations and leave read-only bytes untouched; verifier may accept newly qualified inputs separately, but rejected manifest issues no provenance, storage or import authority.

## Master clause reconciliation R120 M39-077

[Pinned master clause M39-077](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2564-L2564) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-077). Reviewed-partial; design only, runtime NotRun.

Canonical AP1 manifest validation must use exact parsed order and identity uniqueness prescribed for the admitted profile before deriving member requirements. Do not normalize a duplicated or noncanonical equivalent-looking manifest into a canonical one, because its exact artifact identity/provenance differs. Where provenance is independently supplied, bind it to the exact admitted bytes rather than a regenerated manifest. No physical format or AP1 version is added.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: optional logical AP1 manifest processing is scoped to admitted version, bounded canonical bytes and exact caller-authorized member requirements. Duplicate/wrong role and unknown required feature refuse a qualified inventory; parser drains partial work and cannot supply provenance or imports. Requalify by presenting complete canonical scoped manifest under an explicitly supported AP1 target, not another format.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: AP1 manifest parsing uses approved encoding/types/resource/error and caller's authorized bounded input descriptor, no storage/WAL/backup, catalog lookup or live key discovery. Output exact structural member obligations only; unknown required feature or duplicate/noncanonical entry refuses. Missing independent provenance remains a later verdict concern, never trust from archive-provided key field or substitute physical parser.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet AP1-DESCRIPTOR-ORDER, NotRun: independently supply one permitted canonical member inventory and one count/length-preserving noncanonical descriptor order or repeated role. Expected control yields exact descriptive obligations and negative typed refusal before member I/O. Reviewer captures parsed extent, rejected occurrence and bounded allocations; verifier must not repair order, infer trust from own manifest or substitute physical archive format.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L12: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L22: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L5: Interface and authority | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L18: Implementation handoff R087 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L22: literal candidate | Review context |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L12: literal candidate | Review context |
| Security | L12: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L54: Failure decisions R113 | Review section |
| Serialization | L1: Contract: crates/samueldb-archive-format/src/ap1/manifest.rs | Review section |
| Compatibility | L66: Release qualification relevance R124 | Review section |
| Observability | L42: Implementation sign-off evidence R104 | Review section |
| Testing | L11: Required verification | Review section |
| Acceptance criteria | L30: Implementation acceptance R094-STORAGE-24 | Review section |
| Traceability | L12: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-237F1E627262DB3342C9-E2D51FA9E8 | 42 | evidence_group |
| TEST-237F1E627262DB3342C9-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/archive-format.md](../../../../docs/implementation/crates/archive-format.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R087; L23: AP1 manifest parsing receives bounded candidate bytes and expected format role. Validate exact registered fields, member identity uniqueness and referenced requirements before producing a structured inventory for coverage verification. Release temporary entries on refusal. Fixture duplicate member appears to fill count but cannot satisfy two role obligations; a parsed manifest alone never adopts a backup. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R127; L77: Dependency and authority boundary: AP1 manifest parsing uses approved encoding/types/resource/error and caller's authorized bounded input descriptor, no storage/WAL/backup, catalog lookup or live key discovery. Output exact structural member obligations only; unknown required feature or duplicate/noncanonical entry refuses. Missing independent provenance remains a later verdict concern, never trust from archive-provided key field or substitute physical parser.; existing IDs TEST-237F1E627262DB3342C9-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R113; L59: Failure decisions: supported canonical exact AP1 manifest yields descriptive member expectations only. Duplicate identity/role ambiguity or required unknown feature blocks complete manifest despite matching count; never try B1/F1 parser automatically. Return bounded parse reservations and leave read-only bytes untouched; verifier may accept newly qualified inputs separately, but rejected manifest issues no provenance, storage or import authority. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R132; L83: Worksheet AP1-DESCRIPTOR-ORDER, NotRun: independently supply one permitted canonical member inventory and one count/length-preserving noncanonical descriptor order or repeated role. Expected control yields exact descriptive obligations and negative typed refusal before member I/O. Reviewer captures parsed extent, rejected occurrence and bounded allocations; verifier must not repair order, infer trust from own manifest or substitute physical archive format.; existing IDs TEST-237F1E627262DB3342C9-9F9797D6C9 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bounded canonical CV1 candidate, qualified AP1 role/version and expected scope -> ManifestView with exact required occurrences, or typed parsing refusal.

Controlling and related design paths: [archive-format.md](../../../../docs/implementation/crates/archive-format.md) · [member.contract.md](member.contract.md) · [mod.contract.md](mod.contract.md) · [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md).

### Normative behaviour and paired acceptance

**REQ-237F1E627262DB3342C9-R153-01.** The manifest decoder MUST distinguish duplicate member identity from two distinct required role occurrences, regardless of ordering or equal content digests.

**TEST-237F1E627262DB3342C9-R153-01 (NotRun; verifies REQ-237F1E627262DB3342C9-R153-01).** NotRun: Send two descriptors with identical member identity but different claimed size alongside another required member; reject duplicate identity before reading member streams.

**REQ-237F1E627262DB3342C9-R153-02.** The manifest decoder MUST reject unknown critical feature declarations before presenting any descriptors as a consumable view.

**TEST-237F1E627262DB3342C9-R153-02 (NotRun; verifies REQ-237F1E627262DB3342C9-R153-02).** NotRun: Send an otherwise valid AP1 declaration with unknown required version; verify member-stream open count zero.

### Applicability and remaining decisions

This is structural manifest authority only; no filesystem, provenance decision or import side effect.

**Open before D4:** CV1 field registry, typed representation and bounded parser conformance remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only existing owner reconciliation. The AP1 manifest verdict MUST report its own exact member/format scope independently of native restore or active writer authority; it cannot certify mode-3 B1-ID1/H1-ID1 by format analogy. No profile activation, writer promotion, byte/registry or provider qualification change.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../../docs/implementation/79-d1c-restore-and-promotion.md) · [409-r067-restore-governance-barrier.md](../../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-237F1E627262DB3342C9-R165-01.** The AP1 manifest verdict MUST report its own exact member/format scope independently of native restore or active writer authority; it cannot certify mode-3 B1-ID1/H1-ID1 by format analogy.

**TEST-237F1E627262DB3342C9-R165-01 (NotRun; verifies REQ-237F1E627262DB3342C9-R165-01).** A complete AP1 manifest is given as evidence for mode-3 native relocation; retain eligible AP1 verification result and refuse native writer or profile substitution.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

The manifest is a completely consumed canonical CV1 Text-key map: tag 09, shortest unsigned LEB128 payload length, tag-06 Text key frames strictly ordered by raw UTF-8 bytes, exact payload and no top-level trailing bytes. Doc25 supplies SDB-AP1 profile label, conceptual required fields, six semantic member kinds, u64 stored length, and separate descriptor ordering scope→kind→ordinal. CV1 key order is not descriptor array order. No complete literal per-field key/tag/type registry, member kind codes, nested descriptors or canonical comparator for scope/kind encoding was found. Do not infer from prose, Rust names, exporter behavior or native F1/B1/H1 fields. Structural byte validity can be reported only on its own level; unknown critical capability, required schema or unavailable admitted format never produce qualified consumable manifest.

Controlling design references: [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md) · [22-canonical-value-profile-draft.md](../../../../docs/design/22-canonical-value-profile-draft.md) · [archive-format.md](../../../../docs/implementation/crates/archive-format.md) · [member.contract.md](member.contract.md).

**REQ-237F1E627262DB3342C9-R173-01.** Manifest reader MUST independently reject malformed CV1, unsupported or unavailable field registry, duplicate logical descriptor identities and unqualified extent, without yielding partial manifest/member eligibility. Distinguish structurally decoded CV1 map from qualified AP1 manifest.

**TEST-237F1E627262DB3342C9-R173-01 (NotRun; verifies REQ-237F1E627262DB3342C9-R173-01).** NotRun: Use doc22 map golden 09 0B 06 01 61 02 00 06 02 62 62 00 00 as valid CV1, never as qualified AP1. Use repeated keys with unchanged lengths, non-shortest length and a trailing byte as structural refusals, with no member opened or AP1 default fields inferred.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 174 — Unsigned AP1 structural draft U1

### Scope: unsigned private structural candidate U1

This is an exact proposal for independent, offline design fixtures; it is not a registered AP1 wire profile. Admit it only by explicit, out-of-band agreement to the U1 draft and an already admitted immutable source. Neither the text SDB-AP1 nor the draft version string may enable parsing by itself. No active/default auto-detection, writer, container/ZIP backend, signature, protected-data processing, AP1-root1, history, typed comparison, export or restore. The source interface enumerates a pinned flat logical directory of regular members with stable opaque handles; directory traversal and immutable host-handle acquisition are separate prerequisites. Archive policy, scope and allowed mode come from the caller, not from the file.

### Exact proposed U1 fixture registry

Use a single complete CV1 map with all and only the following literal ASCII keys; map order is raw UTF-8 byte order. Notation: T = tag 06 text, B(n) = tag 07 with exactly n bytes, I = canonical tag 03 nonnegative with mathematical value at most 2^64−1, S = tag 08 sequence of complete frames, M = tag 09 map. All frame lengths use shortest unsigned LEB128 and consume exactly their enclosing extent. These keys/values are specific to this private draft and are not assignments for registered AP1:

| Required key | Value |
|---|---|
| `codec` | T, exact `SDB-CV1` |
| `coverage` | T, exact `snapshot-only`; assertion label only, no completeness of snapshot or history |
| `critical_features` | S of T, empty only for U1; no feature-bit numbers assigned |
| `cut` | I, opaque claimed origin-local nonnegative cut number; ordering against another origin is undefined |
| `digest` | T, exact `SHA-256`; unkeyed digest of exact stored member bytes only |
| `members` | S of M matching the member registry below; an empty sequence is allowed only with exact empty expected roles |
| `origin` | B(16); opaque asserted identifier bytes |
| `policy` | T, exact `synthetic-public`; label does not authorize disclosure or prove classification |
| `profile` | T, exact `SDB-AP1`; existing family name, not standalone admission |
| `schema` | B(16); opaque asserted schema identity, not a resolved type table |
| `scope` | B(16); must equal independently expected exact bytes before opening any object |
| `version` | T, exact `ap1-unsigned-draft-r174`; private candidate discriminant, not a public version or an assigned feature |

Member map keys and exact values: `digest` B(32); `framing` T exact `cv1-bytes-sequence-draft1`; `kind` T exact `companion`; `length` I exact stored-byte length; `ordinal` I; `schema` B(16) equal to top-level schema; `scope` B(16) equal to top-level scope. Descriptors are strictly ordered by tuple (unsigned lexicographic scope bytes, raw kind bytes, numeric ordinal), never by member filename or lexicographic integer encoding. Ordinal gaps are allowed only if exactly present in the independent expected role set. Duplicate role or duplicate digest among descriptors is not admitted by this narrow profile; no general claim is made about public AP1 deduplication.

By design U1 omits public AP1's typed identity tables and row/relationship/receipt semantics, source history, parent provenance and derived logical root. None can be reconstructed from the illustrative scope, cut, schema or coverage scalars. A submitted well-formed map with unrecognized profile/version/capability or a requested feature outside U1 is Unsupported; for admitted exact U1, required-field absence, bad field type, unknown field or wrong fixed value other than capability selectors is Invalid. Nonempty completely framed critical feature names and unrecognized recognized-field framing/kind/codec/digest selectors are Unsupported, with no fallback. Malformed candidate CV1 is Invalid only where directly observed under allowed inspection; cancellation, I/O failure, unavailable source immutability and resource denial cannot establish invalidity of unseen bytes.

Controlling design references: [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../../docs/implementation/27-portability-conformance-and-vectors.md) · [member.contract.md](member.contract.md) · [22-canonical-value-profile-draft.md](../../../../docs/design/22-canonical-value-profile-draft.md).

**REQ-237F1E627262DB3342C9-R174-01.** The U1 manifest reader MUST enforce the exact selected field registry, roles and canonical CV1 consumption before member eligibility.

**TEST-237F1E627262DB3342C9-R174-01 (NotRun; verifies REQ-237F1E627262DB3342C9-R174-01).** Replace the draft version text with an equal-length unregistered value without altering its CV1 framing; select U1 out of band and observe Unsupported, no fallback or member open.


## Revision 183 — U1-F deterministic structural decision order

### Private U1-F decision order for manifest observation

The revision specializes the existing U1 draft and does not add keys, change encodings, select a public profile or make the private fixture verifier executable. Observations run only after the caller has selected U1-F and the source has been admitted. The verifier may record at most one primary outcome, with separate cleanup and delivery state. It settles from conclusively reached evidence, never guesses about an unreached step. Check cancellation/deadline and actual authorized work before each bounded step and at the owner settlement boundary. Where a scope/resource stop prevents a needed observation, outcome is ineligible admission or Indeterminate, not a diagnosis of unseen bytes.

| Phase | What the verifier establishes | What can stop it |
|---|---|---|
| 1. Use-case admission | Explicit U1-F, one sealed source, independent expected scope/roles and original grant. Obtain exact source-local manifest slot under bounded inventory. | Missing authority → Refused admission. Use the closed-inventory rule: record duplicates or nonregular entries privately, but require complete enumeration before settling a namespace defect. Interrupting enumeration with a known duplicate still returns Indeterminate for this private cell; never erase the duplicate. |
| 2. Manifest outer framing | Exactly one bounded tag-09 frame with no suffix. Scan the complete outer key/value framing, shortest checked lengths and strictly increasing raw ASCII Text keys. Canonical Text framing for the three selectors profile, version and codec is required; all three occur once. Record only checked spans for non-selector values before dispatch, not their meaning. | Confirmed outer truncation, nonminimal frame length, trailing byte, bad/order/duplicate key or absent/invalid selector carrier → Invalid. A grant stop before reaching the decisive bytes → Indeterminate. Framed spans are not decoded CV1 or evidence of whole-document wire validity. |
| 3. Selector admission | Compare exact supported profile, then version, then codec. Only all-three selected values proceed. | An unsupported selector value → Unsupported for the presented draft; no interpretation of skipped value bodies or fallback. |
| 4. Full selected U1 shape | Require exact R174 map/array fields and literal required types. Check nested framing and canonical integers, byte lengths, same-manifest scope/schema membership, duplicate role/digest and sort order. Complete this stage before checking capability values; the existing U1 descriptor comparator is unchanged. | A known malformed field/type/extent or internal shape inconsistency → Invalid; an external funding stop remains Indeterminate. |
| 5. Selected capability | Validate the admitted critical-feature list and digest/framing/kind selector values. In a structurally admitted map only, choose top-level critical features, then digest, then descriptor-order kind/framing when more than one unsupported value is found. Unknown or nonempty capabilities do not enable a different branch. | Unsupported for an otherwise completed selected structural shape; a confirmed invalidity at phase 4 wins. |
| 6. Independent binding and expected inventory | Compare authorized scope and ordered role set to the completed declarations; then prove exact required inventory from the sealed original enumeration. | Well-formed different independently expected scope or role → Refused binding (not a malformed archive claim); same-scope declared-but-missing original object under a complete admitted enumeration → Invalid. Never open an object until all these requirements succeed. |
| 7. Original objects | In descriptor order, exact source-local binding, confirmed size/frame consumption, known EOF, then complete stored-byte digest. | Same-view resolved mismatch → Invalid. A grant stop, incomplete read/custody observation or provider failure before definitive outcome → Indeterminate. |
| 8. Terminal selection and delivery | Original source closes, no eligibility escape, structured verdict settled under the owner, bounded redacted delivery attempted separately. | Cancellation before settlement withholds successful result. If cleanup remains unresolved, no positive verdict may be returned; known invalid evidence does not assert release. Delivery failure does not overwrite already settled verification facts. |

Only phase 4 interprets selected nested values. Phase 2 may bound an opaque value frame without claiming its tag or body is valid for a foreign version; it never uses opaque content to accept a U1 manifest. If space or work cannot hold the currently observed outer key, bounded span or descriptor cursor, refuse without fallback. Existing generic CV1's typed decode rules are not relaxed. Within selected U1 structure inspection validates each local framing fact before comparing that record's internal equality/order. These decisions are local to the private candidate and do not define other formats' error precedence, numeric exit codes or public Error serialization.

Controlling design references: [reader.contract.md](../../../../apps/samueldb-archive-verify/src/reader.contract.md) · [main.contract.md](../../../../apps/samueldb-archive-verify/src/main.contract.md) · [member.contract.md](member.contract.md) · [coverage.contract.md](verify/coverage.contract.md) · [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-237F1E627262DB3342C9-R183-01.** The private U1-F reader MUST separate fully checked outer framing, selector admission, full selected nested shape and independent role/scope binding without parsing foreign bodies.

**TEST-237F1E627262DB3342C9-R183-01 (NotRun; verifies REQ-237F1E627262DB3342C9-R183-01).** P-01 vs P-02 vs P-03: malformed outer suffix wins over foreign edition; canonical outer frame with foreign edition does not load nested members; selected edition with bad nested entry is Invalid.
