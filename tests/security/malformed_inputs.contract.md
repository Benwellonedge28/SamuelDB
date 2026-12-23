---
document_id: "SDB-DOC-C17D6D89323D5701B8F5"
title: "Rust contract: tests/security/malformed_inputs.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "tests/security/malformed_inputs.rs"
contract_level: 5
design_path: "tests/security/malformed_inputs.contract.md"
implementation_path: "tests/security/malformed_inputs.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C17D6D89323D5701B8F5-813FFB0E44","REQ-C17D6D89323D5701B8F5-6D2BA34116","REQ-C17D6D89323D5701B8F5-R154-01","REQ-C17D6D89323D5701B8F5-R154-02","REQ-C17D6D89323D5701B8F5-R163-01","REQ-C17D6D89323D5701B8F5-R173-01","REQ-C17D6D89323D5701B8F5-R193-01","REQ-C17D6D89323D5701B8F5-R195-01","REQ-C17D6D89323D5701B8F5-R196-01"]
test_ids: ["TEST-C17D6D89323D5701B8F5-A2E94225D0","TEST-C17D6D89323D5701B8F5-55116AEEF9","TEST-C17D6D89323D5701B8F5-83E15902D6","TEST-C17D6D89323D5701B8F5-R154-01","TEST-C17D6D89323D5701B8F5-R154-02","TEST-C17D6D89323D5701B8F5-R163-01","TEST-C17D6D89323D5701B8F5-R173-01","TEST-C17D6D89323D5701B8F5-R193-01","TEST-C17D6D89323D5701B8F5-R195-01","TEST-C17D6D89323D5701B8F5-R196-01"]
referenced_requirement_ids: ["F02","F08","F24","F82"]
prior_document_sha256: "753b34a7f084b3665a9ca9bdd9ebb9ec27852455e09d632e04a79b944e6d2f4a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5bed9db2576a8cb0cb935068627b40fecce838ea056f7eb7d8ebfc01287b530a"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C17D6D89323D5701B8F5-813FFB0E44","REQ-C17D6D89323D5701B8F5-6D2BA34116"],"dependency":["TEST-C17D6D89323D5701B8F5-83E15902D6"],"verification":["TEST-C17D6D89323D5701B8F5-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-C17D6D89323D5701B8F5-R154-01","test":"TEST-C17D6D89323D5701B8F5-R154-01","status":"NotRun"},{"requirement":"REQ-C17D6D89323D5701B8F5-R154-02","test":"TEST-C17D6D89323D5701B8F5-R154-02","status":"NotRun"},{"requirement":"REQ-C17D6D89323D5701B8F5-R163-01","test":"TEST-C17D6D89323D5701B8F5-R163-01","status":"NotRun"},{"requirement":"REQ-C17D6D89323D5701B8F5-R173-01","test":"TEST-C17D6D89323D5701B8F5-R173-01","status":"NotRun"},{"requirement":"REQ-C17D6D89323D5701B8F5-R193-01","test":"TEST-C17D6D89323D5701B8F5-R193-01","status":"NotRun"},{"requirement":"REQ-C17D6D89323D5701B8F5-R195-01","test":"TEST-C17D6D89323D5701B8F5-R195-01","status":"NotRun"},{"requirement":"REQ-C17D6D89323D5701B8F5-R196-01","test":"TEST-C17D6D89323D5701B8F5-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified selected framing and resource admission target, each codec tested separately."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"General W1/F1/multi-format live defensive assurance"}
approved_design_scopes: ["VERIFY-EMBEDDED-g1-v: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/security/malformed_inputs.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/security/malformed_inputs.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../docs/implementation/features/F02.md), [F08](../../docs/implementation/features/F08.md), [F24](../../docs/implementation/features/F24.md), [F82](../../docs/implementation/features/F82.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded structural rejection fixtures for untrusted inputs: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reject nonminimal length/invalid enum before excess allocation, terminal failure type and no data mutation.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Defensive scope and parser properties (R082)

For each registered benign test-frame family, compare accepted complete frame and intentionally incomplete prefix under tight synthetic grants. Incomplete inputs never publish a row or outcome; failures are deterministic at fixed context. Log bounded test fixture IDs, not raw input bytes from outside the harness.

## Implementation handoff R088

[Build order and qualification evidence](../../docs/implementation/419-r088-complete-file-implementation-handoff.md#fixtures). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

From one published canonical fully supported small typed record, validate independent size ceiling and deterministic parse verdict. Run its exact cumulative input at grant limit, and then same good byte record under grant short by one, distinguishing structural validity from resource refusal. Separately drop final input octet and require no complete accepted message or dispatch. Record consumed/charged units, disclosure-safe category and effect count without external data or network.

## Paired interface R092 · V12

[Integration rule V12](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v12) · [Counterpart](../../tests/integration/security_isolation.contract.md).

V12 structural half: compare same registered legal synthetic payload and one-byte-short prefix under two independently entitled contexts. Structural verdict depends on pinned grammar and complete bytes, never A/B identity by itself, but subsequent authorized dispatch is scope-bound. Record accepted decoded type, retained budget, refusal category and zero published effects for the incomplete case; no target network.

## Implementation acceptance R094-TESTS-26

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A26 condition: same registered local typed frame runs under exact admissible grant, then one-under grant and a distinct shortened prefix case. Interrupt before any operation routing. Structural validity and resource rejection stay distinguishable; all denied branches, including incomplete frame, release private buffers with no transaction, outbound data or durable receipt. Emit independent completion and allocation observations plus scoped typed error.

## End-to-end schedule R100-V03-3

[Implementation schedule V03](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v03) · [Step 1](../../fuzz/fuzz_targets/protocol_decode.contract.md#end-to-end-schedule-r100-v03-1) · [Step 2](../../tests/compatibility/driver_protocol.contract.md#end-to-end-schedule-r100-v03-2). Documentary acceptance only; not executed.

V03 independent observable: compare independent frame byte count and syntactic result, authorization attempt count and protected release count. Shortened frame never yields complete decoded message or outbound success; valid framed input that lacks admitted session is a separate denied class; fully entitled control may reach typed fixture. Reproducible offline seed and bounded trace retained only. Scenario NotRun.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R100-V03-3 compare full frame and controlled short EOF under the exact same declared codec/target and bounded synthetic credit. Record independent byte count, full-frame verdict, authorization attempts, dispatch and output. Distinguish structurally incomplete from complete but denied session. Missing actual EOF, credit release or receiver hook makes Incomplete, not a pass from a zero-effect stub or a target security exploit claim.

## Build prerequisites and handoff R112

[Design review rules](../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Build with exact reader registry through samueldb-protocol/src/framing.rs and samueldb-protocol/src/codec.rs, plus immutable legal and synthetic shortened frames from independent fixtures. Execute pure bounded decode first, then a separate offline no-dispatch observer; security assurance consumes structured rejection and zero egress evidence as distinct. Unavailable EOF/credit or effect witness blocks test proof, not authorization to attach a real listener or lower the variant to an accepted type.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R100-V03-3: exact synthetic short EOF cannot produce a complete frame or qualified emission; reached dispatch despite named refusal condition is Fail. Missing actual EOF, grant-release or receiver count remains Incomplete, separate from a fully framed request denied session. Preserve deterministic bounded fixture and event offsets, release owned decoder credit, rerun fresh offline same registry/grant without any connected target.

## Master clause reconciliation R119 M44-011

[Pinned master clause M44-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2883-L2883) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m44-011). Reviewed-partial; design only, runtime NotRun.

Exercise bounded defensive admission with one legitimate synthetic frame at exact resource ceiling and a one-unit-short grant control, separately from intentionally incomplete frame. Accepted structure cannot overdraw protected scope; under-budget branch refuses before body/effect allocation and releases associated credit. Independent accounting checks another authorized fixture scope stays within its own grant; no real endpoint traffic or proof of arbitrary denial-of-service resistance.

## Release qualification relevance R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Release requirement attaches to named admitted decoder boundary, never a generic attack-resistance claim or an external target. G1-V typed narrow decode and optional W1 framing have independent grants, registries and measured observers. Unsupported/no complete typed frame means refusal before effects; missing EOF/credit/dispatch witness is Incomplete. Requalify decoder edition, working limits/provider and intended admission boundary independently.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use bounded synthetic frames against samueldb-protocol/src/framing.rs and samueldb-protocol/src/codec.rs; no real listener, credential, storage or device endpoint is within this runner. Observer may confirm zero downstream dispatch but cannot suppress actual authority checks or use short decoded prefixes to forge good frame. Missing EOF, bound-work or effect witness yields Incomplete rather than pass.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR30 fixture: one fixed legal synthetic frame exactly within grant, then shorter prefix and separate complete frame under insufficient grant. Independent check tracks EOF, charged body/credit and typed decode/refusal; no authorized dispatch for either negative. Keep capped bytes digest and dispatch sentinel, not real target/credential data or broad exploit/robustness claims. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L1: Rust contract: tests/security/malformed_inputs.rs | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L59: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L1: Rust contract: tests/security/malformed_inputs.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C17D6D89323D5701B8F5-813FFB0E44 | 12 | requirement_group |
| REQ-C17D6D89323D5701B8F5-6D2BA34116 | 17 | requirement_group |
| TEST-C17D6D89323D5701B8F5-A2E94225D0 | 22 | evidence_group |
| TEST-C17D6D89323D5701B8F5-55116AEEF9 | 55 | evidence_group |
| TEST-C17D6D89323D5701B8F5-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: From one published canonical fully supported small typed record, validate independent size ceiling and deterministic parse verdict. Run its exact cumulative input at grant limit, and then same good byte record under grant short by one, distinguishing structural validity from resource refusal. Separately drop final input octet and require no complete accepted message or dispatch. Record consumed/charged units, disclosure-safe category and effect count without external data or network. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-C17D6D89323D5701B8F5-813FFB0E44, REQ-C17D6D89323D5701B8F5-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Use bounded synthetic frames against samueldb-protocol/src/framing.rs and samueldb-protocol/src/codec.rs; no real listener, credential, storage or device endpoint is within this runner. Observer may confirm zero downstream dispatch but cannot suppress actual authority checks or use short decoded prefixes to forge good frame. Missing EOF, bound-work or effect witness yields Incomplete rather than pass.; existing IDs TEST-C17D6D89323D5701B8F5-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: R100-V03-3: exact synthetic short EOF cannot produce a complete frame or qualified emission; reached dispatch despite named refusal condition is Fail. Missing actual EOF, grant-release or receiver count remains Incomplete, separate from a fully framed request denied session. Preserve deterministic bounded fixture and event offsets, release owned decoder credit, rerun fresh offline same registry/grant without any connected target. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: WR30 fixture: one fixed legal synthetic frame exactly within grant, then shorter prefix and separate complete frame under insufficient grant. Independent check tracks EOF, charged body/credit and typed decode/refusal; no authorized dispatch for either negative. Keep capped bytes digest and dispatch sentinel, not real target/credential data or broad exploit/robustness claims. NotRun.; existing IDs TEST-C17D6D89323D5701B8F5-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C17D6D89323D5701B8F5-813FFB0E44, REQ-C17D6D89323D5701B8F5-6D2BA34116 and existing verification identifiers TEST-C17D6D89323D5701B8F5-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Malformed input harness drives bounded parser/codec and official public feature entry points with synthetic invalid inputs and observes allocation/effects.

Controlling and related design paths: [F02.md](../../docs/implementation/features/F02.md) · [F08.md](../../docs/implementation/features/F08.md) · [F24.md](../../docs/implementation/features/F24.md) · [F82.md](../../docs/implementation/features/F82.md).

### Normative behaviour and paired acceptance

**REQ-C17D6D89323D5701B8F5-R154-01.** Structural noncanonical length MUST reject before excessive allocation and unrelated state mutation.

**TEST-C17D6D89323D5701B8F5-R154-01 (NotRun; verifies REQ-C17D6D89323D5701B8F5-R154-01).** NotRun: Feed a nonminimal encoded length in small synthetic frame; assert typed invalid result and allocated work within admitted budget, no object mutation.

**REQ-C17D6D89323D5701B8F5-R154-02.** Unknown required enum MUST fail closed without fallback interpretation or resource leak.

**TEST-C17D6D89323D5701B8F5-R154-02 (NotRun; verifies REQ-C17D6D89323D5701B8F5-R154-02).** NotRun: Use valid outer frame with unsupported mandatory enum selector; assert unsupported/invalid typed failure, no dispatch or retained reservations.

### Applicability and remaining decisions

Synthetic parser rejection is scoped test evidence; no production traffic or exploit execution.

**Open before D4:** Actual wire parser implementation, budget instrumentation and failure typing remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Keep benign synthetic typed fixture descriptions only: incomplete declared range, unsupported profile/version metadata, missing required authenticated allocation observation and inconsistent independent expected coverage. Test only declared rejection/no output, not crafting hostile payloads or cryptographic bypass. A structurally accepted record remains insufficient absent current authority and authenticated complete coverage.

Controlling design references: [168-p1r1-protected-object-format.md](../../docs/implementation/168-p1r1-protected-object-format.md) · [171-p1r1-conformance-and-paths.md](../../docs/implementation/171-p1r1-conformance-and-paths.md) · [batch.contract.md](../../crates/samueldb-storage-api/src/batch.contract.md) · [error.contract.md](../../crates/samueldb-storage-api/src/error.contract.md).

**REQ-C17D6D89323D5701B8F5-R163-01.** MUST withhold successful protected qualification when bounded structural observation or complete authenticated coverage is missing.

**TEST-C17D6D89323D5701B8F5-R163-01 (NotRun; verifies REQ-C17D6D89323D5701B8F5-R163-01).** Proposed NotRun: abstract declared range contains three required observations but only two available; expected incomplete result and no exposed decoded data or archive success.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 173 — Portable archive structural verification

Prospective AP1 logical offline/read-only verification only, no graph, wire format, code or public deployment change. Use synthetic owner-decoded descriptions with abstract scope/role/extent observations, not encoded AP1 bytes or wire goldens. No real credential, signing, trust provider, protected state, import/restore, runtime, extraction, repair or network action. AP1 structural validity, optional independently qualified provenance/freshness and typed logical coverage are separate verdict dimensions; physical B1/H1/ID1/F1/WAL are not equivalent inputs. Use benign synthetic typed bounds/control records only: declared extent exceeds already available consumed read-only range by one unit; declared count exceeds approved capacity; observed decoder completion absent; archive marker unsupported. No oversized allocating input or payload constructed, no vulnerability reproduction. These decoded verification cases do not activate a new fuzz target, frame family, parser or binary wire corpus. Reject or mark incomplete without emitting archive member or disclosed diagnostic payload.

Controlling design references: [25-independent-archive-reader.md](../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md) · [archive-format.md](../../docs/implementation/crates/archive-format.md) · [archive_format_parity.contract.md](../integration/archive_format_parity.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md).

**REQ-C17D6D89323D5701B8F5-R173-01.** MUST verify bounded decoded AP1 refusal without implying actual parser/wire acceptance or leaking raw payload.

**TEST-C17D6D89323D5701B8F5-R173-01 (NotRun; verifies REQ-C17D6D89323D5701B8F5-R173-01).** Proposed NotRun: declared length 5, actual eligible range length 4 and no approved expansion; refusal/incomplete before any claimed complete member and sanitized fixture ID only. Separately unknown marker refuses without payload dispatch.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Use defensive known-answer framing tests, not attack inputs against a live service; check budget before decode and observe resource custody. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F02.md](../../docs/implementation/features/F02.md) · [F08.md](../../docs/implementation/features/F08.md) · [F24.md](../../docs/implementation/features/F24.md) · [F82.md](../../docs/implementation/features/F82.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [419-r088-complete-file-implementation-handoff.md](../../docs/implementation/419-r088-complete-file-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-C17D6D89323D5701B8F5-R193-01.** A structurally incomplete or noncanonical selected frame MUST not become a partial successful value.

**TEST-C17D6D89323D5701B8F5-R193-01 (NotRun; verifies REQ-C17D6D89323D5701B8F5-R193-01).** Use known CV1 07 03 61 62 63 and incomplete 07 03 61 62; compare expected complete versus incomplete. Independently record allocation/disposal and zero owner mutations, including tightened grant case. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified selected framing and resource admission target, each codec tested separately..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Defensive synthetic exact CV1 validation via approved public owner decoder, bounded input and work, no untrusted live endpoint. Parsed frame shape and typed value distinct; no fallback parser or effect. Oracle fixed literal records, not same encoder alone. New explicit verification target proposal in existing samueldb-example-embedded manifest: target malformed_inputs, exact relative path ../../tests/security/malformed_inputs.rs, existing selector g1-v defaults off; use only exact corresponding host normal and test graph from current root/host records (dev testkit and encoding, zero build, no extra owner edges), explicit selected test name; unrelated automatic discovery and mixed profiles excluded. Test invokes public owner and separately frozen oracle; no private-state access. Root/host manifest amendment for this exact target must be explicitly approved.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [decoder.contract.md](../../crates/samueldb-encoding/src/decoder.contract.md).

**REQ-C17D6D89323D5701B8F5-R195-01.** Every invalid or incomplete selected scalar MUST fail before publishing typed value and must retain independently measured resource accounting.

**TEST-C17D6D89323D5701B8F5-R195-01 (NotRun; verifies REQ-C17D6D89323D5701B8F5-R195-01).** NotRun: 030100 canonical zero, 06026162 authorized Text ab positive; 03020000 alternate zero, 06810061 nonminimal length, 060261 truncated and 0601ff invalid UTF8 no result. Declared LEB128 2^64 with fully inspected absent body InvalidValue not allocation overflow; stop grant before prefix complete => resource refusal. Independent expected outcomes, inspected extent and scratch disposal; zero storage calls.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** General W1/F1/multi-format live defensive assurance.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion tests/security/malformed_inputs.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): VERIFY-EMBEDDED-g1-v. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C17D6D89323D5701B8F5-R196-01.** Preserve exact approved role tests/security/malformed_inputs.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C17D6D89323D5701B8F5-R196-01 (NotRun; verifies REQ-C17D6D89323D5701B8F5-R196-01).** RV196-APPROVAL: compare exact tests/security/malformed_inputs.contract.md membership and scope VERIFY-EMBEDDED-g1-v with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 233 — Registered defensive CV1 source candidate

The exact registered verification source uses the original Registry's inert negotiation and public Type/Encoding owners, without acquiring a provider lease or opening a database. The fixtures compare independent literal zero and Text ab, reject alternate zero/nonminimal length/truncation/invalid UTF-8/wrong type/trailing bytes, and independently distinguish a fully observed declared 2^64 length with absent body from prefix-observation work or input exhaustion. Every successful typed value and every grant is explicitly settled and the owner ledger checked after each case. This is defensive synthetic decoding evidence, not external transport or authentication.

Selected evidence: both registered tests executed against the actual locked G1-V libraries with strict compiler warnings; all expected classifications and cleanup assertions passed. Only a scratch explicit invocation was performed. Host manifest target activation and runtime endpoint qualification remain NotRun.
