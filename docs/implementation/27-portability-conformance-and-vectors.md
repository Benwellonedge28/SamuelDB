---
document_id: "SDB-DOC-731FBF3305206BD6BE77"
title: "Portability conformance and archive verification vectors"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 15
package_revision: 194
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/27-portability-conformance-and-vectors"
contract_level: 3
design_path: "docs/implementation/27-portability-conformance-and-vectors.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-731FBF3305206BD6BE77-R167-01","REQ-731FBF3305206BD6BE77-R173-01","REQ-731FBF3305206BD6BE77-R174-01","REQ-731FBF3305206BD6BE77-R175-01","REQ-731FBF3305206BD6BE77-R176-01","REQ-731FBF3305206BD6BE77-R177-01","REQ-731FBF3305206BD6BE77-R178-01","REQ-731FBF3305206BD6BE77-R179-01","REQ-731FBF3305206BD6BE77-R181-01","REQ-731FBF3305206BD6BE77-R183-01","REQ-731FBF3305206BD6BE77-R184-01","REQ-731FBF3305206BD6BE77-R185-01","REQ-731FBF3305206BD6BE77-R194-01"]
test_ids: ["TEST-731FBF3305206BD6BE77-R167-01","TEST-731FBF3305206BD6BE77-R173-01","TEST-731FBF3305206BD6BE77-R174-01","TEST-731FBF3305206BD6BE77-R175-01","TEST-731FBF3305206BD6BE77-R176-01","TEST-731FBF3305206BD6BE77-R177-01","TEST-731FBF3305206BD6BE77-R178-01","TEST-731FBF3305206BD6BE77-R179-01","TEST-731FBF3305206BD6BE77-R181-01","TEST-731FBF3305206BD6BE77-R183-01","TEST-731FBF3305206BD6BE77-R184-01","TEST-731FBF3305206BD6BE77-R185-01","TEST-731FBF3305206BD6BE77-R194-01"]
referenced_requirement_ids: []
prior_document_sha256: "b5c5f95d83e1a2283d75dd0267be8b54a45957681e3da7ac2e1fd234847b78f3"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4b7792598e0b30cdc1b03be4955cc88031e6028f2007d7707859f4ad1f89682a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-731FBF3305206BD6BE77-R167-01","test":"TEST-731FBF3305206BD6BE77-R167-01","status":"NotRun"},{"requirement":"REQ-731FBF3305206BD6BE77-R173-01","test":"TEST-731FBF3305206BD6BE77-R173-01","status":"NotRun"},{"requirement":"REQ-731FBF3305206BD6BE77-R174-01","test":"TEST-731FBF3305206BD6BE77-R174-01","status":"NotRun"},{"requirement":"REQ-731FBF3305206BD6BE77-R175-01","test":"TEST-731FBF3305206BD6BE77-R175-01","status":"NotRun"},{"requirement":"REQ-731FBF3305206BD6BE77-R176-01","test":"TEST-731FBF3305206BD6BE77-R176-01","status":"NotRun"},{"requirement":"REQ-731FBF3305206BD6BE77-R177-01","test":"TEST-731FBF3305206BD6BE77-R177-01","status":"NotRun"},{"requirement":"REQ-731FBF3305206BD6BE77-R178-01","test":"TEST-731FBF3305206BD6BE77-R178-01","status":"NotRun"},{"requirement":"REQ-731FBF3305206BD6BE77-R179-01","test":"TEST-731FBF3305206BD6BE77-R179-01","status":"NotRun"},{"requirement":"REQ-731FBF3305206BD6BE77-R181-01","test":"TEST-731FBF3305206BD6BE77-R181-01","status":"NotRun"},{"requirement":"REQ-731FBF3305206BD6BE77-R183-01","test":"TEST-731FBF3305206BD6BE77-R183-01","status":"NotRun"},{"requirement":"REQ-731FBF3305206BD6BE77-R184-01","test":"TEST-731FBF3305206BD6BE77-R184-01","status":"NotRun"},{"requirement":"REQ-731FBF3305206BD6BE77-R185-01","test":"TEST-731FBF3305206BD6BE77-R185-01","status":"NotRun"},{"requirement":"REQ-731FBF3305206BD6BE77-R194-01","test":"TEST-731FBF3305206BD6BE77-R194-01","status":"NotRun"}]
r194_review: {"disposition":"U1-F narrow design candidate — approval pending; no runtime qualification","remaining_gate":"Exact private U1-F design candidate; full owner scope approval pending (Rev179 approved only digest edge). Actual source/build/host/acceptance qualification separately NotRun."}
---

# Portability conformance and archive verification vectors

**Revision 079:** [Scientific role portability](../../crates/samueldb-model/src/interoperability.contract.md) distinguishes exact typed round trips from opaque transport and from scientific validation.

**Revision 049:** [Scoped design refinement](330-r049-platform-qualification-contract.md); this takes precedence for its named first profiles only.
**Design fixture recipes, not runtime tests.** Use synthetic records; no actual Vimbai Book, service credentials or live connector. Report test outputs with profile, source cut, typed mappings, fixture hash and strict/converted/verdict flags.

## AP1 deterministic comparison profile
All meta structures use CV1 maps with UTF-8 ASCII field keys; IDs are opaque 16-byte CV1 byte payloads except integer ordinals/coordinates. CV1 map order is strictly raw UTF-8 key order. All numbers for syntax metadata are CV1 exact integers in documented nonnegative range; bounded file descriptors have u64 logical lengths independent from per-frame CV1 length. Physical archive path is objects/ + lowercase unprefixed 64 hex member digest. Frame concatenation consumes exactly declared member bytes; trailing bytes fail. Inspect fails before allocation if budgets cannot admit materialization; streaming check may be offered without claiming semantic verification for unsupported values.

For the first ExactLogical equality domain, form a CV1 root preimage map with fields version (AP1-root1), scope, schema, source coverage, records and relationships, optional authorized receipts. Exclude archive filename, local import IDs, local transaction coordinates, timestamps of export, transport byte layout, signature, diagnostics, and digest fields from the logical root. Keep original positions/IDs within verified history evidence. Canonical row tuple contains origin object ID, typed origin key, exact origin version/coordinate, a map of field ID in lowercase hex to typed value including explicit absent by omission, plus authenticated presentation-scale/time metadata where present. Row order is origin object bytes then bytewise canonical exact key bytes then origin record version; no semantic sorting implied. Structured receipts, if included, order by origin domain, commit coordinate then identity/digest. Reject duplicates after canonical representation before computing root. SHA-256("SDB-AP1-LOGICAL" || zero octet || exact canonical preimage) is logical digest. Implement streamable root generation only if emitted bytes are exactly the same as canonical preimage; otherwise use bounded temporary stage or fail. Archive member/object/manifest hashes and signatures remain separate claims. Restore compares by authorized origin mappings and declared coverage; destination re-keying does not itself change source history.

## Worked fixture
Portable field examples in one synthetic Book scope:
- exact allocation ratio Rational(1,3), CV1 hex **05 08 03 02 01 01 03 02 01 03**, an auxiliary quantity rather than an instruction to post fractional currency;
- Decimal 12.30 with scale metadata 2, exact value bytes **04 08 03 02 01 7B 03 02 02 01**;
- large integer 9007199254740993 preserved as a positive 7-byte magnitude, CV1 hex **03 08 01 20 00 00 00 00 00 01**;
- local wall time 2026-11-01 01:30 in America/New_York represented as two instants, distinct UTC instants 05:30Z and 06:30Z paired with source offset (-04:00 vs -05:00) and precision; preserve timestamp metadata, do not reinterpret using a phone timezone;
- one absent optional field, present NULL field, one source link and one durable synthetic commit receipt in scope. Compare key/typed semantics and coverage, not just displayed strings.

| Evidence case | Procedure | Required observation |
|---|---|---|
| U-61-a | Export/import both type-preserving and converter mode | Exact digest stable in type-preserving; converted mode explicitly differs with field-level conversion report |
| U-61-b | Drop companion or corrupt relation/collation/field constraint | Refuse lossless status and publication; do not infer omitted schema or nominal equivalence |
| U-62-a | Join bounded local and read-only remote/file datasets, one incompatible comparator | Source-bound snapshot/capability report, safe local refine or explicit Unsupported, exact typed result |
| U-62-b | Remote authorization revoked, transport drops or returns partial | No remote or local side effect; terminal incomplete/failure; no “complete” preliminary streamed rows |
| U-63-a | Verify pinned pure transform on certified CPU and second target | Same typed output bytes and scoped decision. Approximate or mismatched target disabled/refused |
| U-63-b | Wrong signer, undeclared effect, bad output or exhausted fuel | No side effect, no commit evidence accepted, runtime resources released |
| U-64-a | Create signed scope snapshot with recorded historical receipt range, verify independently on second offline machine, import once and repeat | Trust based on externally provisioned key, same logical digest/covered receipts, new store IDs and one durable import |
| U-64-b | Verify unsigned trust mismatch, missing history member, duplicate name, substituted scope or unsupported codec | Appropriate structural/integrity/unsupported verdict; no authenticated or semantic-proof overclaim |
| U-64-c | Signed snapshot valid but intentionally excludes earlier history | Verified only within declared scope, does not imply verified complete history |

Independent reader is qualified only after a separately implemented verifier passes shared/independent red-team-style defensive fixtures, offline execution with no server or external calls, and malformed archive/resource-limit evidence. Keep fixture/proof evidence links separate from architecture signoff and no runtime readiness claims until executed.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L9: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L6: literal candidate | Review context |
| Interfaces | L1: Portability conformance and archive verification vectors | Review section |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L9: literal candidate | Review context |
| Determinism | L11: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L6: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Testing | L1: Portability conformance and archive verification vectors | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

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
| Acceptance evidence | L2–8, Portability conformance and archive verification vectors; L7: **Design fixture recipes, not runtime tests.** Use synthetic records; no actual Vimbai Book, service credentials or live connector. Report test outputs with profile, source cut, typed mappings, fixture hash and strict/converted/verdict flags. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Design-only existing AP1 logical verification boundary. Corpus MUST store independent inputs and expected structural, trust/freshness and typed coverage verdicts; pin the existing AP1 version without adding a compatibility case as a qualified profile. No compatibility/profile extension, runtime activation or format change.

Controlling design references: [25-independent-archive-reader.md](25-independent-archive-reader.md) · [archive-format.md](crates/archive-format.md).

**REQ-731FBF3305206BD6BE77-R167-01.** Corpus MUST store independent inputs and expected structural, trust/freshness and typed coverage verdicts; pin the existing AP1 version without adding a compatibility case as a qualified profile.

**TEST-731FBF3305206BD6BE77-R167-01 (NotRun; verifies REQ-731FBF3305206BD6BE77-R167-01).** One omitted scope and one unsupported required codec: expect logical scope refusal and early unsupported respectively, with no verified import in either.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

No new AP1 field, label, encoding, feature bit, digest domain, trust algorithm, graph edge, import activation or profile claim. Existing immutable source and unsigned structural boundary remain read-only; unavailable evidence stays explicit.

Controlling design references: [25-independent-archive-reader.md](25-independent-archive-reader.md) · [manifest.contract.md](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) · [member.contract.md](../../crates/samueldb-archive-format/src/ap1/member.contract.md).

**REQ-731FBF3305206BD6BE77-R173-01.** Portability verification MUST keep stored-byte checks, qualified structural parsing, logical-root scope and signature status separate. Hold exact logical qualification until all canonical required field IDs/types, version/features and ordering/tie cases are fixed, and independent fixtures supply complete preimage bytes rather than labels alone. Preserve every existing domain and byte assignment without adding a hash or signed path.

**TEST-731FBF3305206BD6BE77-R173-01 (NotRun; verifies REQ-731FBF3305206BD6BE77-R173-01).** NotRun: Provide matching exact object bytes, a high-level logical tuple list and no registered encoding for its source-coverage field. Verify only the permitted stored-byte observation; no exact preimage/root or complete logical equality is reported.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 174 — Unsigned AP1 structural draft U1

### U1 exact byte fixture (draft only)

Out-of-band expected scope = 16 repetitions of hex 11; expected roles = [(scope, companion, 7)]. Claimed schema = 16 repetitions of hex 22; origin = 16 repetitions of hex 33; cut = 42. The immutable synthetic source lists exactly two regular members: `manifest.cv1` and `objects/b45d5063c11f1c7e73f45309b1e75d3195eea5d07ea2b4536f012a040eb719f6`. The complete object bytes (one opaque frame) are `07 03 61 62 63`; declared length = 5. No clock, trust-policy verdict, real input or database needed.

Complete manifest, 432 bytes. Concatenate hexadecimal lines in order; line breaks are display-only. SHA-256 of these exact manifest bytes for fixture identity: `2fe0155d74161e17f79c6daaeb1d7500e11ab035443c6318d4c4338110f601f6` (not a signature or logical root).

```text
09ad030605636f64656306075344422d4356310608636f766572616765060d73
6e617073686f742d6f6e6c790611637269746963616c5f666561747572657308
0006036375740302012a060664696765737406075348412d32353606076d656d
6265727308ae0109ab0106066469676573740720b45d5063c11f1c7e73f45309
b1e75d3195eea5d07ea2b4536f012a040eb719f606076672616d696e67061963
76312d62797465732d73657175656e63652d64726166743106046b696e640609
636f6d70616e696f6e06066c656e6774680302010506076f7264696e616c0302
01070606736368656d6107102222222222222222222222222222222206057363
6f706507101111111111111111111111111111111106066f726967696e071033
3333333333333333333333333333330606706f6c696379061073796e74686574
69632d7075626c6963060770726f66696c6506075344422d4150310606736368
656d61071022222222222222222222222222222222060573636f706507101111
1111111111111111111111111111060776657273696f6e06176170312d756e73
69676e65642d64726166742d72313734
```

Expected verdict for admitted immutable source and adequate grant: StructurallyValidUnauthenticated (U1). Change the expected role to ordinal 8 without changing bytes: refuse role coverage. Append hex 00 to the object: Invalid (excess stored extent). Replace 63 by 64 without changing name/descriptor: Invalid (stored digest mismatch). Recompute the descriptor digest and member filename for bytes 07 04 61 62 63 but keep length 5: Invalid (incomplete inner frame), not structural success. A completely observed valid fixture with a denied byte grant before verification is Indeterminate, not malformed. A fully framed unregistered version is Unsupported; never retry as AP1 public/native. A candidate manifest with one extra trailing byte is Invalid. A local output-sink failure after verification changes delivery state only.

The inert hex, decoded fields, object bytes and SHA-256 values were checked while drafting. Real verifier builds, source isolation and documented acceptance cases remain NotRun.

Controlling design references: [manifest.contract.md](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) · [member.contract.md](../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [coverage.contract.md](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md).

**REQ-731FBF3305206BD6BE77-R174-01.** Recorded U1 fixtures MUST bind independent expected scope/roles, full manifest bytes and exact original object bytes independently of the implementation under test.

**TEST-731FBF3305206BD6BE77-R174-01 (NotRun; verifies REQ-731FBF3305206BD6BE77-R174-01).** Keep the fixture package fixed; change only the expected scope first octet from 11 to 12. Refuse without opening any object. The original explicit scope and role still yield unauthenticated structure once run.


## Revision 175 — Immutable source admission for U1-F

### U1-F independent synthetic controls

Use the exact R174 manifest (432 bytes), object (5 bytes) and independently declared scope/role (sixteen hex 11 octets, companion ordinal 7). The two raw names have lengths 12 and 72. Name and payload bytes total 521 before metadata, excess backing capacity, scratch, and the redacted verdict; 521 is not an allocation grant. Fixtures supply inputs and oracle facts, not authority tokens. Do not import testkit into the verifier runtime.

- F-ORDER: move the exact pair in reverse capture order into a fresh owner. The independent U1 structural verdict and checked counts agree; source identity differs.
- F-ALIAS: make an independent staging copy and change the object from hex 07 03 61 62 63 to 07 03 61 62 64. Prior admitted A cannot see that change; attempting to substitute B's same-name object into A is refused at the source boundary. In an independently admitted B the original digest claim does not pass.
- F-BOUND: sealed object has exactly hex 07 03 61 62 against declared length 5. If actual finite length is admitted and observed, Invalid even with no payload-copy budget. If the observation is denied or cancelled first, Indeterminate. No read beyond span.
- F-FENCE: cancel before the final verdict move and in a separate schedule after it. The first creates no structural success, the second preserves the settled result while a failing sink reports local delivery failure. Observe original reservation custody and one actual release, no work refund and no source backing carried by the report.
- F-DUP: include a second manifest record, byte-identical to the original, before admitting a complete capture. Check duplicate-preserving enumeration; a complete checked duplicate is Invalid, not a repaired two-member snapshot. Compare with an independently rebuilt exact pair.

All are design acceptance cases, NotRun. Do not use real host files, paths, credentials, device-specific schedules or production decoder output for expected results.

Controlling design references: [reader.contract.md](../../apps/samueldb-archive-verify/src/reader.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [member.contract.md](../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [coverage.contract.md](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [budget.contract.md](../../crates/samueldb-resource/src/budget.contract.md).

**REQ-731FBF3305206BD6BE77-R175-01.** The fixture oracle MUST separate exact logical byte arithmetic, source identity, resource admission and terminal implementation evidence.

**TEST-731FBF3305206BD6BE77-R175-01 (NotRun; verifies REQ-731FBF3305206BD6BE77-R175-01).** In F-BASE use the correct 521 visible bytes but deny metadata backing reservation. Hidden overhead cannot be silently absorbed; no structural success.


## Revision 176 — Real-source qualification boundary for U1-H

### Host qualification evidence matrix (proposed; all NotRun)

Use a synthetic authority and R174's inert manifest/object bytes only. The independent schedule fixes expected scope/role, generation A binding, exactly two visible members, one complete listing, two exact extents and one confirmed source release. A schedule event expresses control flow, not a host attack test. Do not interpret success against a simulated provider as evidence for any actual platform.

| Case | Independent observation | Expected result |
|---|---|---|
| H0 | A lease, complete listing and exact members from A, both views drained, A sealed and still eligible at final settlement | Only StructurallyValidUnauthenticated for U1; no data/materialized path output |
| H1 | Entries were observed through two individually stable generations; both payloads happen to match | No complete binding, no structural success; Indeterminate not malformed content |
| H2 | Complete same-generation listing definitely lacks the companion; compare separate incomplete listing ending before absence is proved | Invalid in first case; Indeterminate in second |
| H3 | Enumeration slot is not a regular member; compare an unknown/unrepresentable kind from unqualified provider | With supported direct evidence, Invalid; without trustworthy evidence, Indeterminate or unsupported admission, no open |
| H4 | Complete stable length is known to be 4 against 5; contrast observation stopping after 4 without provider closure | Invalid for proved truncation; Indeterminate for unknown remaining extent |
| H5 | All bytes and digests match but source-seal withheld or lease fenced at drain | No success, no second source, unresolved obligation retained until confirmed drain |
| H6 | Valid seal, cancellation wins settlement; contrast settlement wins before failed sink | No published success in first; settled fact and failed delivery in second, no new read |
| H7 | Exact two expected names project from display-normalized native entries; raw-name provenance is unavailable | No native target qualification or silent projection; an independently supported lossless provider remains required |

A future qualification record must pin provider identity and supported configurations, target/build/toolchain/lock and feature/source closure under P-SAFE, source-mode authorization, filesystem/snapshot semantics and lifecycle bounds, exact raw-name/type mapping, qualified resource model, complete phase traces, cleanup/fencing outcomes, and independent conformance results. Fixture tests are neither that record nor authority to turn on a feature.

Controlling design references: [reader.contract.md](../../apps/samueldb-archive-verify/src/reader.contract.md) · [25-independent-archive-reader.md](25-independent-archive-reader.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [archive_format_parity.contract.md](../../tests/integration/archive_format_parity.contract.md) · [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md).

**REQ-731FBF3305206BD6BE77-R176-01.** Qualification fixtures MUST distinguish each independent host observation phase from implementation conformance for a real platform.

**TEST-731FBF3305206BD6BE77-R176-01 (NotRun; verifies REQ-731FBF3305206BD6BE77-R176-01).** Run prospective H0 and H5 against synthetic authority only; retain NotRun for actual host/provider matrix regardless of fixture outcomes.


## Revision 177 — Offline U1-F build qualification and digest evidence

### Functional digest and adapter controls

| Input | Length (bytes) | Independently checked SHA-256 hex |
|---|---:|---|
| D-EMPTY: zero bytes | 0 | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 |
| D-ABC: ASCII abc | 3 | ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad |
| D-MEMBER: exact stored frame | 5 | b45d5063c11f1c7e73f45309b1e75d3195eea5d07ea2b4536f012a040eb719f6 |
| D-OTHER: other complete stored frame | 5 | b1b3087da72b54d2f4a644cc9dde6b8c101e1fccda16c97a26fe5c6bef9e93f4 |
| D-MANIFEST: exact 432-byte Rev174 manifest | 432 | 2fe0155d74161e17f79c6daaeb1d7500e11ab035443c6318d4c4338110f601f6 |

D-MEMBER bytes: hex 07 03 61 62 63. D-OTHER bytes: hex 07 03 61 62 64. D-ABC is also the decoded body of D-MEMBER; its different expected digest prevents substituting a body-only check. In separate future runs split D-MEMBER after each individual byte, inject an explicit zero-length progress event without clearing the boundary, and compare exact output with the single-span control. Withhold the last granted byte in another run: no verified digest or structural success. D-OTHER with unchanged expected D-MEMBER digest yields Invalid after exact closure, not provider-unavailable. A provider failure on the original D-MEMBER is Indeterminate, not mismatch.

D-EMPTY tests only the established digest function; it does not make an empty stored member valid. D-MANIFEST is fixture identity evidence, not an extra AP1 manifest field or a signature. Documentary hashes were computed twice for these inert inputs; no selected Rust provider, qualified build, actual verifier, or feature test ran.

Controlling design references: [member.contract.md](../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [checksum.contract.md](../../crates/samueldb-encoding/src/checksum.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [archive_format_parity.contract.md](../../tests/integration/archive_format_parity.contract.md) · [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md).

**REQ-731FBF3305206BD6BE77-R177-01.** The U1-F corpus MUST anchor expected digests in independent literals, and must distinguish complete digest mismatch from missing extent, provider or budget evidence.

**TEST-731FBF3305206BD6BE77-R177-01 (NotRun; verifies REQ-731FBF3305206BD6BE77-R177-01).** Compare D-MEMBER, D-OTHER and absent approved provider under the same fixed fixture intent. Only the fully observed unequal digest is Invalid; absence of qualification stays blocked.


## Revision 178 — Published SHA-256 provider source screening

The five inert independent digest literals from Rev178 remain the expected answers. Static package inspection is not a run against any candidate. Future tests additionally record the exact approved dependency tuple, standard input-length preflight, initial/private context custody, no prefix finalization, output resolved at only one owner gate, and clear separation between U1-F correctness and provider closure. Keep accepted Rust trace evidence absent until actually run.

Controlling design references: [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [member.contract.md](../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md).

**REQ-731FBF3305206BD6BE77-R178-01.** The evidence register MUST keep verified artifact/source checks, documentary digest literals and actual provider-fixture runs in separate states.

**TEST-731FBF3305206BD6BE77-R178-01 (NotRun; verifies REQ-731FBF3305206BD6BE77-R178-01).** Given matching registry bytes and five independently known digests without the compiled selected verifier, keep actual provider closure and fixture runs NotRun.


## Revision 179 — Approved design-only U1-F SHA-256 dependency

The proposed U1-F functional cases now identify the exact compute-sha256 0.0.4 package and features selected in design. Keep D-value oracle fixed from independent fixture bytes, unrelated to any runtime return of that package. Report inert cross-check, exact provider selection in design, and selected provider execution as distinct evidence. No prior check substitutes for an observed separately qualified Rust verifier run.

Controlling design references: [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [member.contract.md](../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md).

**REQ-731FBF3305206BD6BE77-R179-01.** The evidence register MUST distinguish a design-approved provider pin from actual same-build vector, sealed-fixture, and P-SAFE conformance.

**TEST-731FBF3305206BD6BE77-R179-01 (NotRun; verifies REQ-731FBF3305206BD6BE77-R179-01).** Record the approved design provider, exact prior known answers and no observed Rust command. Documentary comparisons remain valid; selected provider and verifier acceptance remain NotRun.


## Revision 181 — Offline verifier qualification review checklist

### U1-F review controls and tangible acceptance observations

All cases below are proposed NotRun. Use published fixture bytes and bounded synthetic observation sequences only. The current artifact checks validate that these cases have distinct owners and prerequisites; they are not trajectory or verifier tests.

| Case | Earliest gate | Given | Required recorded result |
|---|---|---|---|
| QA-01 | A | Design approval text names the dependency only | Build request Blocked; no installer, compiler, graph or test run; no workspace change |
| QA-02 | B | Same requested release but differing resolved source/lock identity | Refuse contaminated baseline and its descendants; do not overwrite the approved record |
| QA-03 | C | Release metadata matches, but installed linker/sysroot or effective offline settings are unknown | Target qualification Blocked; no selected build evidence from metadata |
| QA-04 | D normal | Exact expected normal graph with explicit completion, no unexpected unit | Observe only normal graph result; private test and fixture acceptance still NotRun |
| QA-05 | D test | Normal units match; one unapproved extra feature or pre-build unit appears only in test | Test graph Fail on the observed mismatch; U1-F acceptance withheld, normal evidence retained separately |
| QA-06 | E eligibility | Exact D-MEMBER answer is reported from an earlier or different produced build identity | Current fixture evidence rejected for tuple mismatch; it cannot supply a pass or actual failure for this new build |
| QA-07 | E execution | Same admitted run starts but evidence stops after the last read before terminal/drain proof | Interrupted observation; qualification Blocked; do not mark archive invalid or assert failed cleanup |
| QA-08 | E delivery | Original run qualifies structurally, then local report sink fails; independent scoped evidence remains readable | Verification fact retained, delivery failed. Reviewer grants only the case assertions actually supported; never infer rollout/import or a success for the delivery expectation |
| QA-09 | F | Required same-tuple observations and cases pass, but attempted promotion includes U1-H or protected mode | Review remains U1-F only; unauthorized expanded claim refused |
| QA-10 | F | Approved U1-F tuple changed only by compiler unit or fixture hash | Require a new record with explicit linkage to the old one. Prior scoped pass stays historical, not current evidence |

Required future gate owners: build authority captures A/B/C, CI captures D without activation authority, verifier application and Resource produce E observations within their boundaries, and designated independent reviewer decides F. Logs may be summarized for display, but redaction and unavailable logging cannot fill evidentiary gaps. Any later machine-readable representation is a separate governance decision; this artifact is Markdown only.

Controlling design references: [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [archive_format_parity.contract.md](../../tests/integration/archive_format_parity.contract.md) · [BUILD.md](../ci-cd/BUILD.md) · [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md) · [327-r048-workspace-activation-and-authority.md](327-r048-workspace-activation-and-authority.md).

**REQ-731FBF3305206BD6BE77-R181-01.** Qualification controls MUST explicitly tie observed phases to supported result categories, with no automatic carry-over to host or protected verification.

**TEST-731FBF3305206BD6BE77-R181-01 (NotRun; verifies REQ-731FBF3305206BD6BE77-R181-01).** QA-10: vary just the fixture hash in a review that previously passed. Retain old evidence as historical and withhold all affected passes until exact fixture qualification recurs.


## Revision 183 — U1-F deterministic structural decision order

### Exact phase-precedence fixture variants

Each case starts with the existing 432-byte literal U1 manifest. Offsets are zero-based decimal byte positions. Replacements are hex octets. The independent expected scope and roles stay at the original values unless noted. Do not use these fixtures to alter a live archive or qualify other version rules. The SHA-256 values bind only the documentary fixture bytes. No verifier was run.

| Case | Specimen derivation or admission control | Expected manifest SHA-256 | Expected result (NotRun) |
|---|---|---|---|
| P-01 | Offset 431: 34→35, then append 00 after the manifest. | `278bf58f3d43c04e9fb306f9ab61138f5081d60af754369f11352e1eaa7da3f3` | Invalid; outer closure precedes selector admission. |
| P-02 | Offset 431: 34→35; offset 103: 09→08. | `9bea55b63c3547214775de2a8080f0a0f5005fd0c60dccf72aa8ceb1153a3dd7` | Unsupported; foreign version after outer scan, do not parse nested body. |
| P-03 | Change only offset 103: 09→08. | `3ea7aefe7abdbc43efda8ac28e4e41aa5c7aab316f4edf4d253c8e0cebc1d21e` | Invalid; selected U1 member entry has wrong outer tag. |
| P-04 | Offset 192: 63→78, spelling a different well-framed kind. | `3e8143129974b69c3e0a94f5e8afcf73bff73806d9022769fcf4505eff9bd891` | Unsupported; selected form closes, unsupported kind is observed. |
| P-05 | Offset 192: 63→78 and offset 209: 03→06 (declared length carrier). | `fbfdc39cee44c485455068e042e0093c90ba455b5156acab45eb69580df4c224` | Invalid at selected shape, before unsupported kind. |
| P-06 | No byte change. Independently require ordinal 8, not 7. | `2fe0155d74161e17f79c6daaeb1d7500e11ab035443c6318d4c4338110f601f6` | Refused binding; no member opens, not Invalid. |
| P-07 | Use P-03 as explicit synthetic input. Stop the inspection grant before the selected member entry tag is observed, after the outer frame was established. | `3ea7aefe7abdbc43efda8ac28e4e41aa5c7aab316f4edf4d253c8e0cebc1d21e` | Indeterminate; test schedules denied needed semantic inspection after opaque top-level bounds. |

P-08: use the original manifest bytes and inject a second identical manifest entry in the synthetic inventory. With a confirmed complete enumeration the duplicate is Invalid. If the enumeration is interrupted after the duplicate but before completion, withhold the namespace verdict and return Indeterminate. The duplicate observation remains private; never discard it or repair the source. This selects full enumeration over the earlier early-stop note for this cell only.

Controlling design references: [manifest.contract.md](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) · [reader.contract.md](../../apps/samueldb-archive-verify/src/reader.contract.md) · [coverage.contract.md](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [main.contract.md](../../apps/samueldb-archive-verify/src/main.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [archive_format_parity.contract.md](../../tests/integration/archive_format_parity.contract.md).

**REQ-731FBF3305206BD6BE77-R183-01.** Fixture vectors MUST bind exact inert byte changes and independent expected results without allowing earlier closure stages or unread fields to establish speculative diagnoses.

**TEST-731FBF3305206BD6BE77-R183-01 (NotRun; verifies REQ-731FBF3305206BD6BE77-R183-01).** Compare P-01 through P-08 using the independently built variant bytes and exact grants, capture object-opens=0 on every refusal, with actual execution left NotRun.


## Revision 184 — U1-F terminal arbitration and cleanup evidence

### Controlled terminal schedules

Use the Rev174 golden fixture and P-03 selected malformed nested tag in separately admitted invocations, with a fresh owned source and independent expectations. Observe the actual private composition in any later authorized run. Synchronize on the indicated gate or lifecycle boundary, not on a sleep or a substitute decoder.

| Case | Schedule | Required observations |
|---|---|---|
| T-01 | Golden candidate; hold last source view; accept cancel; then dispose source | Accepted cancel wins; charge remains held with live view; exact release once; no published archive result. |
| T-02 | Golden selection wins after cleanup; request cancel before sink | Same single structural-only result; later request cannot revoke it; one sink attempt; no read restart. |
| T-03 | P-03 Invalid candidate; accept cancel before selection | Zero object opens; no published Invalid; independently confirmed cleanup. |
| T-04 | Golden candidate; last view gone; cleanup confirmation unavailable | No settled result or sink attempt; unresolved source obligation retained. |
| T-05 | Golden selection and cleanup proved; sink refuses | Settled result unchanged; delivery refusal distinct; no unrequested retry or new source. |
| T-06 | Deny result slot before starting reader; compare to separately admitted control | Denied run has no object read, no candidate or fabricated record; control uses the actual reader and makes one sink attempt. |
| T-07 | Stop collector after last byte and before observed selection and cleanup | Interrupted evidence; neither Pass nor Failed can be inferred from observed prefix. |

Record original invocation identity through the authorized collector, exact selected build tuple, reached phase, ordering of cancel and select, source cleanup confirmation, and real sink attempt/disposition as distinct facts. The ordinary result does not carry raw names, bytes, scope or digests. QA-07/08 govern evidence distinctions; P cases remain structural oracles. Every T case is NotRun.

Controlling design references: [25-independent-archive-reader.md](25-independent-archive-reader.md) · [main.contract.md](../../apps/samueldb-archive-verify/src/main.contract.md) · [reader.contract.md](../../apps/samueldb-archive-verify/src/reader.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [BUILD.md](../ci-cd/BUILD.md).

**REQ-731FBF3305206BD6BE77-R184-01.** T-01 through T-07 MUST exercise real application and resource boundaries with independent schedules in a future authorized run.

**TEST-731FBF3305206BD6BE77-R184-01 (NotRun; verifies REQ-731FBF3305206BD6BE77-R184-01).** Require all seven controlled schedules, no credit from documentary expectations alone.


## Revision 185 — U1-F ordered handoff and qualification evidence join

### Acceptance coverage crosswalk

| Held or proposed evidence | Existing case or authority | Credit rule |
|---|---|---|
| Provenance, frozen units, review scope | FQ0–FQ3 and QA-01–QA-10 | Build provenance and executed runtime cases cannot stand in for each other. |
| Golden extent and functional digest | Rev174 golden and Rev177 digest vectors | Documentary expected bytes and answers remain oracles; observe actual frame and whole-byte comparison for runtime credit. |
| Complete captured source and held obligations | Rev175 F-ORDER, F-DUP, F-ALIAS, F-BOUND, F-FENCE | No custody credit without actual owner and release observations. |
| Structural phase order | P-01–P-08 | Compare expected earliest authoritative observation, object opens and request refusal independently of terminal scheduling. |
| Terminal outcome and sink | T-01–T-07 | Compare the accepted cancellation/selection order, source disposition, one sink attempt and observed delivery separately. |
| Ordinary entry | Proposed normal unit and negative surface in application companion | Private test case success is not negative-surface evidence. |
| Real host namespace and bytes | Rev176 H0–H7 | Excluded; no U1-F case qualifies live-source closure. |

Proposed review controls, all **NotRun**: EJ-01 adds an unapproved unit only to the test configuration; EJ-02 removes the observation for host I/O while retaining an otherwise complete negative result; EJ-03 independently observes one out-of-scope effect in the attributed interval; EJ-04 replaces P-07 with P-03 evidence because bytes match; EJ-05 supplies only test evidence for the ordinary entry. Expected: reject added unit; leave missing observation unqualified; fail the observed effect assertion; reject cross-case reuse; leave ordinary-entry evidence NotRun, respectively. These cases test review decisions and do not require producing actual forbidden effects against a host.

Controlling design references: [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [BUILD.md](../ci-cd/BUILD.md) · [25-independent-archive-reader.md](25-independent-archive-reader.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [archive_format_parity.contract.md](../../tests/integration/archive_format_parity.contract.md).

**REQ-731FBF3305206BD6BE77-R185-01.** The U1-F acceptance inventory MUST separate actual same-tuple implementation evidence from design vectors, negative ordinary-entry checks and future host cases.

**TEST-731FBF3305206BD6BE77-R185-01 (NotRun; verifies REQ-731FBF3305206BD6BE77-R185-01).** EJ-04: merge two P cases with identical bytes and different expectations or grants; the remaining evidence cannot qualify the omitted case.


## Revision 194 — Scoped design closure

### R194 review controls (independent design facts, all NotRun)
| Case | Independently expected observation |
|---|---|
| U-194-01 | Original fixture name sizes 12+72 plus payload 432+5 =521 visible bytes; metadata/expected-role vector actual capacity and fixed records remain additional obligations. |
| U-194-02 | Name length 72 with actual capacity 80 counts 80; held only 72 cannot adopt 80. Dispose excess before refund original 72. S/R refusal zero reader visits. |
| U-194-03 | Complete selected shape Invalid beats framed unsupported capability; foreign edition Unsupported after outer framing without nested observation. |
| U-194-04 | exact empty roles and singleton closed manifest means N−1=0, no hash contexts; extra unique slot invalid. |
| U-194-05 | R174 object 07 03 61 62 63, five one-byte updates then one finalize; deny fifth update/finalize, no prefix result. |
| U-194-06 | denied R → no reader dispatch, original ownership settles exactly once. |
| U-194-07 | drain all source/expectation/S then select, late cancel and sink failure leave Selected, one sink, R held until disposed. |
| U-194-08 | Invalid private candidate then cancel before selection, no Invalid publication or sink; unresolved cleanup held. |
| U-194-09 | ordinary no args and fixture-looking path both bounded refusal, independent no-external-effect monitoring. |
| U-194-10 | full design approval without source/build, actual evidence NotRun. |
| U-194-11 | same bytes through foreign real host/public AP1 not U1-F. |
| U-194-12 | N=3, pair order (0,1),(0,2),(1,2); deny before (0,2) leaves Indeterminate, duplicate found at (0,2) after closed enumeration yields Invalid, no lookup map. |
| U-194-13 | extent end=64,cursor=64,length=1 fails checked subtraction bound; u64 max shortest LEB128 ten octets, final payload 1 no continuation; redundant last zero/overflow invalid; Integer zero only sign 00. |
All earlier F/P/T/QA/EJ controls remain; new controls demand actual inspected capacities separate from visible length, fixed S/R, observed work and source/terminal/delivery schedule with exact selected tuple. Expected facts cannot originate from implementation output. Logical work not CPU or physical memory; no actual build/verifier run during design.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [25-independent-archive-reader.md](25-independent-archive-reader.md) · [reader.contract.md](../../apps/samueldb-archive-verify/src/reader.contract.md) · [main.contract.md](../../apps/samueldb-archive-verify/src/main.contract.md) · [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [manifest.contract.md](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) · [member.contract.md](../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [coverage.contract.md](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md).

**REQ-731FBF3305206BD6BE77-R194-01.** Acceptance MUST independently bind exact fixture bytes, measured logical backing, bounded phase/charge schedule and distinct terminal/delivery observations to actual future selected scope; expected facts are not runtime evidence.

**TEST-731FBF3305206BD6BE77-R194-01 (NotRun; verifies REQ-731FBF3305206BD6BE77-R194-01).** U-194-12/13 independent pair and bound arithmetic checked documentarily; future exact selected-reader evidence still NotRun and no pass claimed.

**Design handoff disposition:** U1-F narrow design candidate — approval pending; no runtime qualification.

**Remaining gate:** Exact private U1-F design candidate; full owner scope approval pending (Rev179 approved only digest edge). Actual source/build/host/acceptance qualification separately NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
