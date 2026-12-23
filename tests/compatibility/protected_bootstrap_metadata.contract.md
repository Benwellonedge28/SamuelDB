---
document_id: "SDB-DOC-6836A0621293FD1E99FB"
title: "Contract: tests/compatibility/protected_bootstrap_metadata.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 198
status: "draft"
implementation_status: "not-started"
component: "tests/compatibility/protected_bootstrap_metadata.rs"
contract_level: 5
design_path: "tests/compatibility/protected_bootstrap_metadata.contract.md"
implementation_path: "tests/compatibility/protected_bootstrap_metadata.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6836A0621293FD1E99FB-R154-01","REQ-6836A0621293FD1E99FB-R154-02","REQ-6836A0621293FD1E99FB-R193-01","REQ-6836A0621293FD1E99FB-R197-01","REQ-6836A0621293FD1E99FB-R198-01"]
test_ids: ["TEST-6836A0621293FD1E99FB-17CB705FB6","TEST-6836A0621293FD1E99FB-57066B8AE1","TEST-6836A0621293FD1E99FB-BE6F09720D","TEST-6836A0621293FD1E99FB-R154-01","TEST-6836A0621293FD1E99FB-R154-02","TEST-6836A0621293FD1E99FB-R193-01","TEST-6836A0621293FD1E99FB-R197-01","TEST-6836A0621293FD1E99FB-R198-01"]
referenced_requirement_ids: ["P011"]
prior_document_sha256: "09b0addd7d96aa4bb5de121bc701233348ac975fca41e2e60ab754b1281863a2"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "eac5a5a48ae17925c2a812dc5ffb738e87a933e18ca753b1925f7ecc7e13fbce"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-6836A0621293FD1E99FB-BE6F09720D"],"verification":["TEST-6836A0621293FD1E99FB-BE6F09720D"]}}
paired_requirement_tests: [{"requirement":"REQ-6836A0621293FD1E99FB-R154-01","test":"TEST-6836A0621293FD1E99FB-R154-01","status":"NotRun"},{"requirement":"REQ-6836A0621293FD1E99FB-R154-02","test":"TEST-6836A0621293FD1E99FB-R154-02","status":"NotRun"},{"requirement":"REQ-6836A0621293FD1E99FB-R193-01","test":"TEST-6836A0621293FD1E99FB-R193-01","status":"NotRun"},{"requirement":"REQ-6836A0621293FD1E99FB-R197-01","test":"TEST-6836A0621293FD1E99FB-R197-01","status":"NotRun"},{"requirement":"REQ-6836A0621293FD1E99FB-R198-01","test":"TEST-6836A0621293FD1E99FB-R198-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P011 exact protected metadata registry and qualified trust/provider."}
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"Owner approval exact provider-independent P011 structural parser/match and private test scope. Real P1R1 cipher, detached authenticated root/current freshness provider, key custody, live open and restore remain held; actual source/runtime NotRun."}
approved_design_scopes: ["VERIFY-P011-STRUCT-F1: D4 scoped; runtime NotRun"]
---

# Contract: tests/compatibility/protected_bootstrap_metadata.rs

**Proposed Safe Rust test source, not implemented.** Owner: testkit. [Controlling acceptance](../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Independent fixtures
Validate exact framing and current root proof; valid foreign store or stale generation cannot open live. Include negative, interruption and recovery cases in the controlling design; assert no unauthorized output, duplicate effect or unaccounted resource where relevant.

## Scoped compatibility and fault schedules (R082)

For P011 v1.0 use an independently prepared 141-byte envelope with 125-byte metadata; check header and six ordered fields. Generation 4 maps A and 5 maps B under independent authority. Truncate one byte or present valid proof for the other generation: no authorized open or local promotion, even when a different slot remains readable.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

For initial P011 fixture compare declared metadata length 125 and file 141 with independent field width sum. Run both intact authority binding and identical valid bytes under nonmatching independently provisioned proof context. First may pass bootstrap-structure and authenticated context checks separately; second refuses before opening live root. The envelope never mints a new trust root.

## Paired interface R091 · L01

[Integration rule L01](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l01) · [Counterpart](../../tests/fault/storage_failure.contract.md).

L01 bootstrap half paired with storage_failure: use independently valid P011 generation-4 slot A and generation-5 slot B envelopes. With current trusted 5, slot 4 parses but cannot act as live authority. Unknown trust proof cannot select by integer. Emit framing, context binding and current-authority decisions independently.

## Implementation acceptance R095-TESTS-05

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B05 setup: P011 generation 4 requires slot A, independently pinned StoreID P and context C. Use complete 141-byte envelope with otherwise valid fields but context Q at proof admission; refuse live open despite framing and matching store label. Iterate exact P/C as positive control with separately verified authority; report structure, pinned context and construction count, no file modification on refusal.

## End-to-end schedule R099-V02-1

[Implementation schedule V02](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v02) · [Step 2](../../crates/samueldb-testkit/src/storage.contract.md#end-to-end-schedule-r099-v02-2) · [Step 3](../../tests/fault/storage_failure.contract.md#end-to-end-schedule-r099-v02-3). Documentary acceptance only; not executed.

V02 setup: precompute independently valid P011 bootstrap envelopes for slot A generation 4 and B generation 5, matching provisioned store/context. Record both framing results and an independent trusted-root witness selecting generation 5; compare candidate parsing separately from actual namespace publication.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Signoff evidence for R099-V02 carries exact P011 141-byte vector and independently pinned store/context/current generation witnesses. Compare framing verdict for both slots against trusted selection, then independently verify no live activation when higher authoritative root is incomplete. Missing current-authority observer yields Incomplete, not a valid old-slot fallback or a failed parser label.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Compile only with the selected P1R1/P011 registry evidence and samueldb-recovery/src/protected_authority.rs able to consume independently trusted scope context alongside samueldb-storage-native/src/manifest.rs. Stage exact bootstrap golden before checking trusted selected root; downstream storage-recovery evidence reads framing and authorization as separate gates. Missing root proof observer blocks open verdict; codec acceptance cannot start protected provider silently.

## Failure decisions R113

[Effect, cleanup and retry rules](../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R099-V02-1: intact P011 bytes under stale/mismatched trust evidence must refuse live selection; reached activation simply because generation 5 compares greater than 4 fails. Missing independent current-root witness marks Incomplete, not successful fallback. Preserve exact original fixture envelopes and trusted context records separately, repeat on read-only clone and never heal by changing source slot authority.

## Master clause reconciliation R119 M41-007

[Pinned master clause M41-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2829-L2829) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m41-007). Reviewed-partial; design only, runtime NotRun.

Testkit stages synthetically readable lower and higher protected bootstrap descriptors and independent trusted current selection for the higher. Corrupt only the higher required manifest or remove its named member; structural frame or valid lower slot cannot authorize earlier ready fallback. Verify no mutation/reclaim and record typed integrity/authority status; intact higher control needs every qualified child and proof, not merely a compatible bootstrap version.

## Release qualification relevance R123

[Named release boundaries](../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later P1R1/P011 bootstrap and trusted-current authority gate. Known exact envelope bytes and scoped source proof must be verified separately; treating a readable valid signature or slot label as current is forbidden. Lack of provisioned proof/qualified provider leaves ordinary protected open disabled even if structural inspection can run. This gate is not required for and not implied by isolated G1-V.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Observe qualified bootstrap and authoritative selected root through samueldb-recovery/src/protected_authority.rs and samueldb-storage-native/src/manifest.rs using independently pinned synthetic authority. The fixture codec cannot mint protection or fallback lower slot authority from exact bytes. Missing proof scope or root observer leaves protected ready unqualified; test preserves candidate images and cannot open live provider for convenience.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ07 protected bootstrap worksheet: independently encode P011 141-byte bootstrap and trusted slot proofs for E4/A and E5/B; choose externally established E5. Retain both envelope checks, named Required profile, trusted context and member witness; candidate coherent E4 cannot overwrite current authority if E5 required member is absent. Mark structurally valid, root verified and allowed ready as different evidence classes. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: Scoped compatibility and fault schedules (R082) | Review section |
| Ownership | L66: Dependency and authority boundary R127 | Review section |
| Does not own | L66: Dependency and authority boundary R127 | Review section |
| Requirements | L52: literal candidate | Review context |
| Invariants | L16: literal candidate | Review context |
| Dependencies | L42: Build prerequisites and handoff R109 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L12: Implementation handoff R087 | Review section |
| Behaviour | L6: literal candidate | Review context |
| Integration | L12: Implementation handoff R087 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L6: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L48: Failure decisions R113 | Review section |
| Recovery | L48: Failure decisions R113 | Review section |
| Serialization | L46: literal candidate | Review context |
| Compatibility | L1: Contract: tests/compatibility/protected_bootstrap_metadata.rs | Review section |
| Observability | L36: Implementation sign-off evidence R103 | Review section |
| Testing | L1: Contract: tests/compatibility/protected_bootstrap_metadata.rs | Review section |
| Acceptance criteria | L24: Implementation acceptance R095-TESTS-05 | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-6836A0621293FD1E99FB-17CB705FB6 | 5 | evidence_group |
| TEST-6836A0621293FD1E99FB-57066B8AE1 | 36 | evidence_group |
| TEST-6836A0621293FD1E99FB-BE6F09720D | 72 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L13–18, Implementation handoff R087; L17: For initial P011 fixture compare declared metadata length 125 and file 141 with independent field width sum. Run both intact authority binding and identical valid bytes under nonmatching independently provisioned proof context. First may pass bootstrap-structure and authenticated context checks separately; second refuses before opening live root. The envelope never mints a new trust root. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L67–72, Dependency and authority boundary R127; L71: Observe qualified bootstrap and authoritative selected root through samueldb-recovery/src/protected_authority.rs and samueldb-storage-native/src/manifest.rs using independently pinned synthetic authority. The fixture codec cannot mint protection or fallback lower slot authority from exact bytes. Missing proof scope or root observer leaves protected ready unqualified; test preserves candidate images and cannot open live provider for convenience.; existing IDs TEST-6836A0621293FD1E99FB-BE6F09720D | Review applicability and completeness |
| Failure/recovery | L49–54, Failure decisions R113; L53: R099-V02-1: intact P011 bytes under stale/mismatched trust evidence must refuse live selection; reached activation simply because generation 5 compares greater than 4 fails. Missing independent current-root witness marks Incomplete, not successful fallback. Preserve exact original fixture envelopes and trusted context records separately, repeat on read-only clone and never heal by changing source slot authority. | Review applicability and completeness |
| Acceptance evidence | L73–79, Implementation evidence packet R132; L77: VQ07 protected bootstrap worksheet: independently encode P011 141-byte bootstrap and trusted slot proofs for E4/A and E5/B; choose externally established E5. Retain both envelope checks, named Required profile, trusted context and member witness; candidate coherent E4 cannot overwrite current authority if E5 required member is absent. Mark structurally valid, root verified and allowed ready as different evidence classes. NotRun.; existing IDs TEST-6836A0621293FD1E99FB-BE6F09720D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic P011 bootstrap bytes plus independently provisioned trust context → structural and current-root evidence.

Controlling and related design paths: [protected_authority.contract.md](../../crates/samueldb-recovery/src/protected_authority.contract.md) · [manifest.contract.md](../../crates/samueldb-storage-native/src/manifest.contract.md).

### Normative behaviour and paired acceptance

**REQ-6836A0621293FD1E99FB-R154-01.** MUST require exact structural parsing separately from matching trusted current root

**TEST-6836A0621293FD1E99FB-R154-01 (NotRun; verifies REQ-6836A0621293FD1E99FB-R154-01).** NotRun: Compare intact 141-byte fixture with declared metadata length 125 under matching vs mismatched trust context; same bytes may parse but latter refuses live selection.

**REQ-6836A0621293FD1E99FB-R154-02.** MUST never treat numerically higher generation as trust authority

**TEST-6836A0621293FD1E99FB-R154-02 (NotRun; verifies REQ-6836A0621293FD1E99FB-R154-02).** NotRun: Provide generation 5 image under stale proof and generation 4 with separately recorded context; assert no activation solely from generation comparison, preserve both images.

### Applicability and remaining decisions

Read-only synthetic bootstrap compatibility harness, no actual root opening or storage repair.

**Open before D4:** Independent current-root witness and exact field width observer remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use two separately identified protected store fixtures, not altered live production objects; compare trusted registered scope and current root evidence. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [204-p011-protected-bootstrap-byte-registry.md](../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [storage_failure.contract.md](../fault/storage_failure.contract.md) · [426-r095-implementation-acceptance-evidence-round-two.md](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md) · [430-r099-end-to-end-schedules-round-two.md](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md) · [storage.contract.md](../../crates/samueldb-testkit/src/storage.contract.md).

**REQ-6836A0621293FD1E99FB-R193-01.** Structurally valid metadata from store B MUST NOT open store A or change root generation.

**TEST-6836A0621293FD1E99FB-R193-01 (NotRun; verifies REQ-6836A0621293FD1E99FB-R193-01).** Supply B's previously admitted synthetic bootstrap object with request for A and same displayed generation; independently verify scope mismatch and zero root-open/write actions. Missing required current-root evidence yields no successful open. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P011 exact protected metadata registry and qualified trust/provider..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

One private cfg(test)-only child of crates/samueldb-recovery/src/protected_authority.rs under exact default-off rec-boot-struct1 selected native library/unit invocation, relative path ../../../tests/compatibility/protected_bootstrap_metadata.rs resolves to original tests/compatibility/protected_bootstrap_metadata.rs. Preserve inline fixtures. No separate Cargo target, dependency or source relocation; no ordinary module or public reexport; verify future compiler unit graph and exact private path. Only same selected semantic role allowed, not feature-union; actual compile and Rust test NotRun.

Positive P011 structural test. Independently literal exact 141-byte R163 fixture:
534442424f4f5431010000007d00000001000100040000005031523102000100100000000102030405060708090a0b0c0d0e0f100300010008000000020000000000000004000100010000000005000100200000001111111111111111111111111111111111111111111111111111111111111111060001001000000022222222222222222222222222222222
. Independent metadata expected from design registry, not parser: records begin 16,28,52,68,77,117, end141. StoreID 01..10, generation2, slot0, digest [0x11;32], context [0x22;16]. Feed complete admitted span with sufficient bounded inspection; actual owner structural parser must return exact original borrow and these six typed values; independently supplied matching expected fixture yields StructuralMatch (not a cryptographic verdict). Change expected context to 0x23 or generation3 and slot1 with original bytes unchanged: StructuralMismatch, no live open. Make valid generation3/slot1 in a new immutable fixture and compare to independently expected generation3 to pass syntax/match separately. Change byte76 slot to1 against generation2, field flags byte18 to0, duplicate field ID at offset28 to1, final byte removed, or append byte after exact extent: each complete malformed snapshot refused. Foreign minor version with valid header extent Unsupported. Prestop or short inspection allowance cannot make unsupported inner claims; no private view on refusal. Record actual parse result, exact borrowed extent identity and comparison, structural disposition only. No digest implementation or tag/authentication tested, no provider or live key/root access possible within selected graph. Existing broader P011/P1R1 trust, real authenticated current decision and root open remain explicitly unqualified.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [204-p011-protected-bootstrap-byte-registry.md](../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [protected_authority.contract.md](../../crates/samueldb-recovery/src/protected_authority.contract.md) · [lib.contract.md](../../crates/samueldb-recovery/src/lib.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-recovery/Cargo.toml.contract.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-6836A0621293FD1E99FB-R197-01.** Verification MUST call actual selected REC-BOOT-STRUCT1 parser and independent expected-claim matcher on exact P011 bytes, distinguishing structural match from auth/open.

**TEST-6836A0621293FD1E99FB-R197-01 (NotRun; verifies REQ-6836A0621293FD1E99FB-R197-01).** PB01 independently expected six offsets/values and original extent; PB02 generation/context mismatch; PB03 reserved/parity/length/duplicate faults; PB04 preinspection refusal. Actual Rust NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** Owner approval exact provider-independent P011 structural parser/match and private test scope. Real P1R1 cipher, detached authenticated root/current freshness provider, key custody, live open and restore remain held; actual source/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion tests/compatibility/protected_bootstrap_metadata.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): VERIFY-P011-STRUCT-F1. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6836A0621293FD1E99FB-R198-01.** Preserve exact approved role tests/compatibility/protected_bootstrap_metadata.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-6836A0621293FD1E99FB-R198-01 (NotRun; verifies REQ-6836A0621293FD1E99FB-R198-01).** RV198-APPROVAL: compare exact tests/compatibility/protected_bootstrap_metadata.contract.md membership and scope VERIFY-P011-STRUCT-F1 with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Actual isolated P011 structural fixture evidence

Actual registered selected private child runs three independent literal fixture tests, including exact same original borrowed slice and expected six metadata fields, independently changed valid generation/slot, mismatch, malformed slot/flag/field ID/truncated/trailing, foreign minor Unsupported before fields, denied/incomplete/stop/short inspection or comparison. Strict Clippy and local selected tests pass. This is structural metadata matching only, not authenticated root/protected bootstrap/live provider or full recovery qualification.
