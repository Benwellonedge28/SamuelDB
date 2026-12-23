---
document_id: "SDB-DOC-D9004833E4ED0628A287"
title: "Contract: tests/integration/archive_format_parity.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 13
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/archive_format_parity.rs"
contract_level: 5
design_path: "tests/integration/archive_format_parity.contract.md"
implementation_path: "tests/integration/archive_format_parity.rs"
parent_contract: "docs/implementation/crates/archive-format.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D9004833E4ED0628A287-R153-01","REQ-D9004833E4ED0628A287-R153-02","REQ-D9004833E4ED0628A287-R162-01","REQ-D9004833E4ED0628A287-R165-01","REQ-D9004833E4ED0628A287-R167-01","REQ-D9004833E4ED0628A287-R173-01","REQ-D9004833E4ED0628A287-R173-02","REQ-D9004833E4ED0628A287-R175-01","REQ-D9004833E4ED0628A287-R177-01","REQ-D9004833E4ED0628A287-R181-01","REQ-D9004833E4ED0628A287-R193-01","REQ-D9004833E4ED0628A287-R196-01","REQ-D9004833E4ED0628A287-R197-01"]
test_ids: ["TEST-D9004833E4ED0628A287-1FF35D9FB2","TEST-D9004833E4ED0628A287-450A472585","TEST-D9004833E4ED0628A287-R153-01","TEST-D9004833E4ED0628A287-R153-02","TEST-D9004833E4ED0628A287-R162-01","TEST-D9004833E4ED0628A287-R165-01","TEST-D9004833E4ED0628A287-R167-01","TEST-D9004833E4ED0628A287-R173-01","TEST-D9004833E4ED0628A287-R173-02","TEST-D9004833E4ED0628A287-R175-01","TEST-D9004833E4ED0628A287-R177-01","TEST-D9004833E4ED0628A287-R181-01","TEST-D9004833E4ED0628A287-R193-01","TEST-D9004833E4ED0628A287-R196-01","TEST-D9004833E4ED0628A287-R197-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "0a47959a0498aac33f878bdc68ac9b459e648656b58b51b3f404176c8a7251f2"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4a173e62b744a2471514d6aa9aa21b1400344ac602c0aa5b073bce7529f2b1ed"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-D9004833E4ED0628A287-450A472585"],"verification":["TEST-D9004833E4ED0628A287-450A472585"]}}
paired_requirement_tests: [{"requirement":"REQ-D9004833E4ED0628A287-R153-01","test":"TEST-D9004833E4ED0628A287-R153-01","status":"NotRun"},{"requirement":"REQ-D9004833E4ED0628A287-R153-02","test":"TEST-D9004833E4ED0628A287-R153-02","status":"NotRun"},{"requirement":"REQ-D9004833E4ED0628A287-R162-01","test":"TEST-D9004833E4ED0628A287-R162-01","status":"NotRun"},{"requirement":"REQ-D9004833E4ED0628A287-R165-01","test":"TEST-D9004833E4ED0628A287-R165-01","status":"NotRun"},{"requirement":"REQ-D9004833E4ED0628A287-R167-01","test":"TEST-D9004833E4ED0628A287-R167-01","status":"NotRun"},{"requirement":"REQ-D9004833E4ED0628A287-R173-01","test":"TEST-D9004833E4ED0628A287-R173-01","status":"NotRun"},{"requirement":"REQ-D9004833E4ED0628A287-R173-02","test":"TEST-D9004833E4ED0628A287-R173-02","status":"NotRun"},{"requirement":"REQ-D9004833E4ED0628A287-R175-01","test":"TEST-D9004833E4ED0628A287-R175-01","status":"NotRun"},{"requirement":"REQ-D9004833E4ED0628A287-R177-01","test":"TEST-D9004833E4ED0628A287-R177-01","status":"NotRun"},{"requirement":"REQ-D9004833E4ED0628A287-R181-01","test":"TEST-D9004833E4ED0628A287-R181-01","status":"NotRun"},{"requirement":"REQ-D9004833E4ED0628A287-R193-01","test":"TEST-D9004833E4ED0628A287-R193-01","status":"NotRun"},{"requirement":"REQ-D9004833E4ED0628A287-R196-01","test":"TEST-D9004833E4ED0628A287-R196-01","status":"NotRun"},{"requirement":"REQ-D9004833E4ED0628A287-R197-01","test":"TEST-D9004833E4ED0628A287-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"U1-F app and exact digest closure unexecuted; public AP1 exact field/member registry, trust and logical-root authority remain unassigned."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"public AP1 parity, signed/typed restore and actual host input not approved."}
approved_design_scopes: ["VERIFY-ARCHIVE_FORMAT_PARITY: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/archive_format_parity.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: testkit. [Crate design](../../docs/implementation/crates/archive-format.md) and [Safe Rust policy](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
independent AP1 parity harness.

## Behavior and failure contract
Compare first-party format results to standalone reference verdicts using published fixtures only; do not share production parser or hash-preimage builder as the only oracle.

## Required verification
Exact wide numbers and explicit omissions match; invalid lengths, missing history and unsupported flags reject predictably. Do not return success on an unsupported mode or when evidence is missing.

## Independent integration oracles (R082)

Compare authorized known archive vectors against two independent readers for exact content, record counts, and omission declarations. A structurally valid archive with a required bound record omitted must fail the completeness verdict regardless of whether its remaining byte digests match; a verified export still cannot authorize restore.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M39-246](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-246).

Package test verifies exact entry names, required bytes, manifest and independently reproducible digest for the claimed artifact kind. Remove a required companion from a proposed design package and require a completeness failure even if hash matches its reduced manifest. A verified Markdown bundle proves no deployment payload readiness.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Use independently reviewed archive manifest containing logical keys K1,K2 and expected required extent coverage. Repack ordering only in an explicitly order-insensitive logical comparison; canonical byte comparison remains its own verdict. Drop only K2 coverage from second control and require no verified restore result regardless of remaining byte validity.

## Paired interface R091 · L08

[Integration rule L08](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l08) · [Counterpart](../../examples/backup_restore/src/main.contract.md).

L08 artifact half paired with backup_restore example: independent expected cut C includes typed k=4 and retained abort outcome F. Intact archive verifies canonical content and coverage. Repacked manifest lacking F can be internally consistent but fails independent coverage. Emit integrity, source-cut and receipt-coverage separately.

## Implementation acceptance R095-TESTS-15

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B15 setup: qualified AP1 fixture with numeric fields wide Integer 9007199254740993 and exact Rational 1/3 plus explicit authorized omission. Interrupt verification when active writer requests adopt based solely on hash matches and valid omissions syntax. No adoption authority, independently verify exact cut provenance and governed completeness separately. Emit byte parity/member verdict, provenance and no target effect.

## End-to-end schedule R098-V08-2

[Implementation schedule V08](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v08) · [Step 1](../../tests/integration/scientific_descriptors.contract.md#end-to-end-schedule-r098-v08-1) · [Step 3](../../tests/integration/portability.contract.md#end-to-end-schedule-r098-v08-3). Documentary acceptance only; not executed.

V08 controlled interruption: stage portable archive with byte-exact logical records, then remove required signal descriptor identity evidence while all remaining members and bytes independently verify. Reject semantic restore/portability before release; structurally valid opaque bytes may be noted independently only under admitted mode and no automatic adoption. Positive intact exact descriptor verifies independent manifest coverage; isolate failed candidate staging.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R098-V08 store same-target package/verifier identity, manifest and expected descriptor membership from an independent reviewed inventory. A structurally valid but incomplete descriptor challenge can pass byte integrity only; it cannot report typed HDL restore completeness. If required inventory witness or negative-stage status is unobserved, record Incomplete rather than treating raw hashes or an unsupported parser as success.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require samueldb-archive-format/src/ap1/manifest.rs for authorized structure and samueldb-backup/src/verification.rs for independent expected coverage witness. Load externally computed known manifest, digest and omission fixture before comparing standalone/owner readers. Restore and interchange signoff consume byte integrity and actual semantic coverage separately; missing golden reader/provenance hook blocks parity, not proof of source custody or namespace validity.

## Failure decisions R114

[Effect, cleanup and retry rules](../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R098-V08-2: structurally valid archive retaining remaining bytes but missing required signal descriptor cannot claim typed completeness or adoption. Reached typed success from lax scope is Fail; absent original completeness witness or final release observer is Incomplete. Preserve original and modified manifests and cursor-free exact bytes separately; rerun against fresh authorized verifier target without altering original archive proof.

## Local profile reconciliation R121

[Controlling local design](../../docs/implementation/25-independent-archive-reader.md) · [Per-file source and profile register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Use independent assembled archive with matching member hashes and valid structure but no trusted expected source cut. This can prove only structural/member parity, not freshness or completeness against original capture. Compare separate intact proof, unsigned structure and intentionally omitted required logical coverage; retain explicit omission flags and no implicit normal target Ready when one evidence column passes.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later AP1 exact archive or registered carrier profile. Independent expected manifest/cut, omissions and scoped descriptor coverage must accompany canonical byte proof; missing any required fact refuses qualified completeness/adoption and can at most permit separately admitted structural inspection. Requalify changed registries, signer/custody rules or archive version; absence of archive evidence never enables export/import under G1-V.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Compare qualified archive semantics across owner and standalone verifier using samueldb-archive-format/src/ap1/manifest.rs plus independent fixture-covered scope. The test does not treat standalone format verdict as backup trust/root or replace an absent owner digest with locally generated hash. Missing signed/expected cut, authorized omissions or exact carrier leaves semantic parity unqualified despite byte integrity.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP16 archive worksheet: independent AP1 named-cut inventory requires typed rows K1/K2 and declared retained outcome F. Repacked fixture with valid hashes but no F shows structural parity only, not complete source-equivalent restore. Capture canonical manifest member expectations, authoritative original cut and source binding or explicit absent proof; no restored-target capability earned by archive transport digest. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L28: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L76: literal candidate | Review context |
| Dependencies | L54: Build prerequisites and handoff R110 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L5: Interface and authority | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L1: Contract: tests/integration/archive_format_parity.rs | Review section |
| Concurrency | L40: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L22: literal candidate | Review context |
| Resource safety | L62: literal candidate | Review context |
| Security | L16: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L60: Failure decisions R114 | Review section |
| Serialization | L1: Contract: tests/integration/archive_format_parity.rs | Review section |
| Compatibility | L72: Release qualification relevance R124 | Review section |
| Observability | L48: Implementation sign-off evidence R103 | Review section |
| Testing | L1: Contract: tests/integration/archive_format_parity.rs | Review section |
| Acceptance criteria | L36: Implementation acceptance R095-TESTS-15 | Review section |
| Traceability | L18: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-D9004833E4ED0628A287-1FF35D9FB2 | 48 | evidence_group |
| TEST-D9004833E4ED0628A287-450A472585 | 84 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/archive-format.md](../../docs/implementation/crates/archive-format.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L25–30, Implementation handoff R087; L29: Use independently reviewed archive manifest containing logical keys K1,K2 and expected required extent coverage. Repack ordering only in an explicitly order-insensitive logical comparison; canonical byte comparison remains its own verdict. Drop only K2 coverage from second control and require no verified restore result regardless of remaining byte validity. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L79–84, Dependency and authority boundary R128; L83: Compare qualified archive semantics across owner and standalone verifier using samueldb-archive-format/src/ap1/manifest.rs plus independent fixture-covered scope. The test does not treat standalone format verdict as backup trust/root or replace an absent owner digest with locally generated hash. Missing signed/expected cut, authorized omissions or exact carrier leaves semantic parity unqualified despite byte integrity.; existing IDs TEST-D9004833E4ED0628A287-450A472585 | Review applicability and completeness |
| Failure/recovery | L61–66, Failure decisions R114; L65: R098-V08-2: structurally valid archive retaining remaining bytes but missing required signal descriptor cannot claim typed completeness or adoption. Reached typed success from lax scope is Fail; absent original completeness witness or final release observer is Incomplete. Preserve original and modified manifests and cursor-free exact bytes separately; rerun against fresh authorized verifier target without altering original archive proof. | Review applicability and completeness |
| Acceptance evidence | L85–91, Implementation evidence packet R133; L89: VP16 archive worksheet: independent AP1 named-cut inventory requires typed rows K1/K2 and declared retained outcome F. Repacked fixture with valid hashes but no F shows structural parity only, not complete source-equivalent restore. Capture canonical manifest member expectations, authoritative original cut and source binding or explicit absent proof; no restored-target capability earned by archive transport digest. NotRun.; existing IDs TEST-D9004833E4ED0628A287-450A472585 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Harness compares independently pinned AP1 inventory and source cut to structural/semantic member coverage; validates declared scope, typed logical records and required outcomes separately from each member hash or archive size.

Controlling and related design paths: [25-independent-archive-reader.md](../../docs/implementation/25-independent-archive-reader.md) · [archive-format.md](../../docs/implementation/crates/archive-format.md) · [migration.md](../../docs/implementation/crates/migration.md).

### Normative behaviour and paired acceptance

**REQ-D9004833E4ED0628A287-R153-01.** MUST require independent expected member and record inventory including logical rows and declared retained outcome coverage; re-packing bytes with valid self-consistent hashes cannot prove completeness against the original cut.

**TEST-D9004833E4ED0628A287-R153-01 (NotRun; verifies REQ-D9004833E4ED0628A287-R153-01).** Independent AP1 inventory requires K1/K2 and retained outcome F. Repack without F and recompute every affected hash and manifest. Structural verification may pass, exact source-equivalent coverage must refuse; no restore or destination admission. Correct F and independently verified complete scope can qualify only archive coverage.

**REQ-D9004833E4ED0628A287-R153-02.** MUST separate archive integrity, independent source lineage/cut proof, authorized destination and isolated restore verification; an untrusted manifest or matching row digest cannot create a restore target capability or reveal protected data.

**TEST-D9004833E4ED0628A287-R153-02 (NotRun; verifies REQ-D9004833E4ED0628A287-R153-02).** Swap equally sized valid archive from wrong store or cut, retaining matching displayed rows: scope/lineage proof fails. Corrupt required typed value in admitted original with recalculated transport hash: semantic comparison fails; no promotion or partial accepted destination. Preserve source bytes and independently report required evidence absence.

### Applicability and remaining decisions

Testkit verifies authorized offline synthetic archive via independent reference-reader boundary; neither actual migration, backup promotion nor authority grant.

**Open before D4:** Actual AP1/reader closure, member inventory and independently qualified restore acceptance remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Synthetic B1-ID1/H1-ID1 archive candidate only; not a runtime qualification or format freeze. The previous 1.0 mode 2 and other protected paths are unchanged.

Controlling design references: [77-d1c-b1-archive-byte-format.md](../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [94-d1c-h1-binary-extent.md](../../docs/implementation/94-d1c-h1-binary-extent.md) · [96-d1c-h1-fixtures-and-qualification.md](../../docs/implementation/96-d1c-h1-fixtures-and-qualification.md).

**REQ-D9004833E4ED0628A287-R162-01.** MUST pair preserved 1.0 byte fixtures with separate 1.1 mode3 fixture, independently check exact trusted cut and full ordered allocation ledger, and not infer readiness from a valid bundle digest.

**TEST-D9004833E4ED0628A287-R162-01 (NotRun; verifies REQ-D9004833E4ED0628A287-R162-01).** NotRun: At reservation-only F=0, H=2, compare qualified archive versus archive with same logical rows and regenerated footer but omitted allocation record; reject the latter without mutation. A detached valid archive remains structurally inspected only.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. Retain independent AP1 reference verification separately from B1-ID1/H1-ID1 mode3 archive candidate. A future B/H parity test requires independent expected encoded bytes and allocation/cut witnesses, not solely shared production hash/preimage builder. No new parity target selected by archive host or protected qualification.

Controlling design references: [25-independent-archive-reader.md](../../docs/implementation/25-independent-archive-reader.md) · [77-d1c-b1-archive-byte-format.md](../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [95-d1c-h1-exact-target-restore.md](../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-D9004833E4ED0628A287-R165-01.** MUST compare only format-specific independent expectations and preserve allocation coverage beyond row equivalence for proposed B/H parity.

**TEST-D9004833E4ED0628A287-R165-01 (NotRun; verifies REQ-D9004833E4ED0628A287-R165-01).** Proposed NotRun: two abstract same-row artifacts differ in required reserve-only allocation witness; independent parity distinguishes them even with structurally valid records.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Design-only existing AP1 logical verification boundary. Parity fixture MUST compare independently specified phase expectations before comparing implementation outputs; two matching decoders are not sufficient. No compatibility/profile extension, runtime activation or format change.

Controlling design references: [25-independent-archive-reader.md](../../docs/implementation/25-independent-archive-reader.md) · [archive-format.md](../../docs/implementation/crates/archive-format.md) · [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-D9004833E4ED0628A287-R167-01.** Parity fixture MUST compare independently specified phase expectations before comparing implementation outputs; two matching decoders are not sufficient.

**TEST-D9004833E4ED0628A287-R167-01 (NotRun; verifies REQ-D9004833E4ED0628A287-R167-01).** Expected structural pass but strict scope refusal for an explicitly omitted sub-scope. Two matching strict-success outputs must fail the parity test, not qualify corpus.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

Prospective AP1 logical offline/read-only verification only, no graph, wire format, code or public deployment change. Use synthetic owner-decoded descriptions with abstract scope/role/extent observations, not encoded AP1 bytes or wire goldens. No real credential, signing, trust provider, protected state, import/restore, runtime, extraction, repair or network action. AP1 structural validity, optional independently qualified provenance/freshness and typed logical coverage are separate verdict dimensions; physical B1/H1/ID1/F1/WAL are not equivalent inputs. Keep original parity rows unchanged. Until exact AP1 normative wire registry/framing/root preimage and independently authored complete archive goldens are available, label synthetic model fixtures `DecodedRoleObservation` (documentation label only, not an API). Reference must not reuse the production parser, encoder, checked counts or digest-preimage generator as sole expected outcome. The synthetic vectors use:
- A0 declared externally expected scope S, exact cut C, one schema descriptor T and two row-member descriptions in the same scope and kind, ordinals 1 then 2. Recorded declared stored lengths 3 and 5, bounded observed bytes/complete frame consumption 3 and 5, independently described matching member digest observations, present expected member identities and typed coverage for both repeated in independent expected inventory. This is an eligible decoded-scope structural witness; source provenance/freshness remain unqualified there, and neither observed digest nor display equality is a durable/receiver operation. Digests are inert observation labels, not wire bytes or live crypto calls.
- A1 exact single-variable variants: first actual length 2, 4, declared 3 but decoder consumed 2, or byte/grant budget denies third byte. Reject incomplete/wrong/trailing frame extent or report explicit insufficient evidence/grant; no structural completion from a matching digest label. No public result from partial member.
- A2 role inventory variants: duplicate (S, rows, ordinal 1) despite matching observed bytes, reverse same-kind 2→1 under canonical order rule, and substitute required ordinal 2 scoped S' with identical display label and observed digest. Each refuses independently. An ordinal gap such as 1→3 is not automatically a wire violation from this recipe; expected inventory missing ordinal 2 is separately incomplete coverage. Do not assign wire enum values or mandated ordinal origin.
- A3 omit a required independently listed receipt role and supply internally consistent reduced structural observations. Expected structural scope only where actually proved; strict expected typed coverage remains incomplete. Extra unauthorized scope is refusal, not a coverage expansion.
- A4 expected AP1, observed unsupported mandatory profile/codec marker or B1/H1 descriptor: early unsupported, no semantic/application dispatch or parser fallback. Labels are not assigned feature bits.
- A5 separately observe typed Integer(9007199254740993), Rational(1/3), Decimal value and independent authorized display metadata, explicit absence versus typed Null. Compare exact type, row identity, occurrence order, source cut and omissions before claiming covered equality; no host float, omission-to-Null, receiver commit or import act. Same expected input without current qualified trust/freshness observation stays unqualified in that dimension even with matching content.

Record expected and observed phase, exact input classification, source scope/cut, member role/ordinal and extent, completed/released resource indications, and outcome. Structural decoded fixture evidence and actual wire independent parity are separate; actual bounded source access/delivery and first/second implementation parity are NotRun. Reused output from an independent but nonselected abstract test cannot qualify complete runtime AP1.

Controlling design references: [25-independent-archive-reader.md](../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md) · [archive-format.md](../../docs/implementation/crates/archive-format.md) · [portability.contract.md](portability.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md).

**REQ-D9004833E4ED0628A287-R173-01.** MUST distinguish independent decoded role/extent expectations from actual AP1 wire parity, and reject mismatched lengths, duplicate/order or scope before declaring complete structural coverage.

**TEST-D9004833E4ED0628A287-R173-01 (NotRun; verifies REQ-D9004833E4ED0628A287-R173-01).** Proposed NotRun: exercise A0 then A1 and A2 toggles independently. Matching observed digest label cannot repair short length, extra extent, duplicate ordinal or scopes. Ensure no malformed result is treated as a member/qualified archive.

**REQ-D9004833E4ED0628A287-R173-02.** MUST report coverage, trust/freshness and format-admission outcomes separately without inferring effects or completion from internal consistency.

**TEST-D9004833E4ED0628A287-R173-02 (NotRun; verifies REQ-D9004833E4ED0628A287-R173-02).** Proposed NotRun: reduced but internally consistent A3 missing required receipt, A4 unsupported marker, and A5 typed Missing vs Null compare against external independent expectations; no synthetic result reports verified import or current authenticated freshness.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 175 — Immutable source admission for U1-F

U1-F fixture parity compares only the private test corpus against its separately authored expectation. Never let two parsers agreeing on a raw digest qualify a real-host path. Verify claimed kind, actual extent and no object open before scope mismatch is resolved.

Controlling design references: [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md) · [reader.contract.md](../../apps/samueldb-archive-verify/src/reader.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [coverage.contract.md](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md).

**REQ-D9004833E4ED0628A287-R175-01.** U1-F parity MUST NOT serve as a substitute for host-source admission or portable AP1 qualification.

**TEST-D9004833E4ED0628A287-R175-01 (NotRun; verifies REQ-D9004833E4ED0628A287-R175-01).** Compare two copies of the golden bytes observed through unrelated unqualified path opens. Even if both produce the same digest, report no coherent source or portable-format conformance.


## Revision 177 — Offline U1-F build qualification and digest evidence

Future parity evidence compares one fixture-enabled isolated build with its independent byte and verdict oracle, not output equality of two production decoders. Do not report a broad host, formats, protected provider, public deployment or interoperability claim. Use exact evidence tuples and separate NotRun for unexecuted tests.

Controlling design references: [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md).

**REQ-D9004833E4ED0628A287-R177-01.** Parity MUST NOT borrow compiled or passing evidence from a different fixture, target, provider or source class.

**TEST-D9004833E4ED0628A287-R177-01 (NotRun; verifies REQ-D9004833E4ED0628A287-R177-01).** Reuse predicted positive structural verdict under the same bytes but a different build tuple without requalification; no pass to report.


## Revision 181 — Offline verifier qualification review checklist

Scope reviewer can accept U1-F evidence only after exact selected unit, fixture oracle, effect/cleanup traces and independent review all match. Evidence for real-directory provider, signing, protected mode, native backup or source/destination adoption is excluded. Preserve local delivery status separate from an actual scoped structural assertion.

Controlling design references: [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md).

**REQ-D9004833E4ED0628A287-R181-01.** Final parity review MUST NOT use either a fixture verdict or a completed qualification record as authority for U1-H, public or protected mode.

**TEST-D9004833E4ED0628A287-R181-01 (NotRun; verifies REQ-D9004833E4ED0628A287-R181-01).** QA-09: future exact U1-F tests pass, then a review record attempts to label live-directory support Passed. Reject out-of-scope promotion and retain original fixture result only.


## Revision 193 — Remaining source-companion contract reconciliation

Keep unsigned U1-F structural verdict separate from public AP1, using independently fixed raw manifest and member bytes rather than shared implementation oracle. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [archive-format.md](../../docs/implementation/crates/archive-format.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [main.contract.md](../../examples/backup_restore/src/main.contract.md) · [426-r095-implementation-acceptance-evidence-round-two.md](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md) · [429-r098-end-to-end-implementation-schedules.md](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md) · [scientific_descriptors.contract.md](scientific_descriptors.contract.md) · [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md) · [reader.contract.md](../../apps/samueldb-archive-verify/src/reader.contract.md).

**REQ-D9004833E4ED0628A287-R193-01.** A matching U1 fixture verdict MUST NOT be relabeled public AP1, authenticated, or restore-ready.

**TEST-D9004833E4ED0628A287-R193-01 (NotRun; verifies REQ-D9004833E4ED0628A287-R193-01).** Use exact Rev174 member 07 03 61 62 63 digest b45d5063c11f1c7e73f45309b1e75d3195eea5d07ea2b4536f012a040eb719f6 and frozen 432-byte manifest with independent expected StructurallyValidUnauthenticated (U1). Remove final member byte; no positive parity. Compare both readers only when separately qualified for same exact draft. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** U1-F app and exact digest closure unexecuted; public AP1 exact field/member registry, trust and logical-root authority remain unassigned..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

U1-F exact sealed private synthetic fixture parity against independently authored expected verdict table, no second AP1 parser claim. New independently proposed verification-only attachment: existing source tests/integration/archive_format_parity.rs as one private child module of apps/samueldb-archive-verify/src/reader.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector u1-f (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/archive_format_parity.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [archive-format.md](../../docs/implementation/crates/archive-format.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [reader.contract.md](../../apps/samueldb-archive-verify/src/reader.contract.md) · [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-D9004833E4ED0628A287-R196-01.** The U1-F oracle MUST return only structurally valid unauthenticated for exact original sealed fixture and reject incomplete extent; not public AP1 parity.

**TEST-D9004833E4ED0628A287-R196-01 (NotRun; verifies REQ-D9004833E4ED0628A287-R196-01).** NotRun: Rev174 manifest hash 2fe0155d74161e17f79c6daaeb1d7500e11ab035443c6318d4c4338110f601f6, member bytes 0703616263 hash b45d5063c11f1c7e73f45309b1e75d3195eea5d07ea2b4536f012a040eb719f6, independent expected scope/role ordinal7 yields StructurallyValidUnauthenticated. Remove final byte Invalid with complete original extent/EOF proof; unavailable provider or grant Indeterminate. Preserve immutable fixture and exact out-of-band role inventory, no actual AP1 authority. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** public AP1 parity, signed/typed restore and actual host input not approved..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/archive_format_parity.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-ARCHIVE_FORMAT_PARITY. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [archive-format.md](../../docs/implementation/crates/archive-format.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D9004833E4ED0628A287-R197-01.** Preserve exact approved role tests/integration/archive_format_parity.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D9004833E4ED0628A287-R197-01 (NotRun; verifies REQ-D9004833E4ED0628A287-R197-01).** RV197-APPROVAL: compare exact tests/integration/archive_format_parity.contract.md membership and scope VERIFY-ARCHIVE_FORMAT_PARITY with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — Independent local U1-F implementation evidence

Private child of reader.rs only under u1-f test unit. Five executed local test functions use the exact independent 432-byte literal Rev174 manifest, exact object bytes and independent scope/role, P01–P06, digest/length/scope role/admission/incomplete source, duplicate closure, metadata denial, single terminal winner, cancel and sink outcome; all pass, grant held zero on completed fixtures. Not cross-version parity with AP1-S1 (different wire profiles). Remaining scheduled fine-grained faults and actual host qualification NotRun.
