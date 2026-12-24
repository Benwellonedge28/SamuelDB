---
document_id: "SDB-DOC-04A166B9876C1B3636DA"
title: "Rust contract: fuzz/fuzz_targets/schema_parse.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 226
status: "draft"
implementation_status: "not-started"
component: "fuzz/fuzz_targets/schema_parse.rs"
contract_level: 5
design_path: "fuzz/fuzz_targets/schema_parse.contract.md"
implementation_path: "fuzz/fuzz_targets/schema_parse.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-04A166B9876C1B3636DA-813FFB0E44","REQ-04A166B9876C1B3636DA-6D2BA34116","REQ-04A166B9876C1B3636DA-R149-01","REQ-04A166B9876C1B3636DA-R149-02","REQ-04A166B9876C1B3636DA-R193-01","REQ-04A166B9876C1B3636DA-R197-01","REQ-04A166B9876C1B3636DA-R198-01","REQ-04A166B9876C1B3636DA-R226-01"]
test_ids: ["TEST-04A166B9876C1B3636DA-A2E94225D0","TEST-04A166B9876C1B3636DA-054E306228","TEST-04A166B9876C1B3636DA-65BCA1FC25","TEST-04A166B9876C1B3636DA-R149-01","TEST-04A166B9876C1B3636DA-R149-02","TEST-04A166B9876C1B3636DA-R193-01","TEST-04A166B9876C1B3636DA-R197-01","TEST-04A166B9876C1B3636DA-R198-01","TEST-04A166B9876C1B3636DA-R226-01"]
referenced_requirement_ids: ["F02","F14","P099"]
prior_document_sha256: "0afd776cc0b0e7a2fea2c1be20b7c27c2769960eb004389384a208e876f793d6"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "278af7277de085c1f34c5f5f77824ac3436a5324b326ba9957e51c8f838e554c"
paired_requirement_tests: [{"requirement":"REQ-04A166B9876C1B3636DA-R149-01","test":"TEST-04A166B9876C1B3636DA-R149-01","status":"NotRun"},{"requirement":"REQ-04A166B9876C1B3636DA-R149-02","test":"TEST-04A166B9876C1B3636DA-R149-02","status":"NotRun"},{"requirement":"REQ-04A166B9876C1B3636DA-R193-01","test":"TEST-04A166B9876C1B3636DA-R193-01","status":"NotRun"},{"requirement":"REQ-04A166B9876C1B3636DA-R197-01","test":"TEST-04A166B9876C1B3636DA-R197-01","status":"NotRun"},{"requirement":"REQ-04A166B9876C1B3636DA-R198-01","test":"TEST-04A166B9876C1B3636DA-R198-01","status":"NotRun"},{"requirement":"REQ-04A166B9876C1B3636DA-R226-01","test":"TEST-04A166B9876C1B3636DA-R226-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Exact schema descriptor codec and isolated parser harness."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Generic raw schema grammar parser, schema DDL and SCHEMA-DRAFT1 migration authority remain distinct; typed descriptor validation beyond selected codec belongs to owner."}
approved_design_scopes: ["FUZZ-SCHEMA-ID1-FRAME: D4 scoped; runtime NotRun"]
---

# Rust contract: fuzz/fuzz_targets/schema_parse.rs

**Status:** proposed design; source not included. **Target type:** Bounded fuzz target.  
**Source:** `fuzz/fuzz_targets/schema_parse.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../docs/implementation/features/F02.md), [F14](../../docs/implementation/features/F14.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Schema/canonical descriptor fuzz entry point: consume declared scoped synthetic inputs and return a typed "fuzz target" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reject malformed IDs, duplicates, recursion/resource excess and unauthorized unsupported diffs before publication.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Defensive scope and parser properties (R082)

Generate bounded inert schema descriptors with disjoint stable IDs, then produce duplicate ID and missing-reference variants. Compare accepted canonical descriptor to independent ID/reference set; malformed or over-budget input yields no publishable object or catalog call.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M45-004](../../docs/implementation/414-r083-master-clause-contract-audit.md#m45-004).

Generate inert descriptors with independent finite sets of declared and referenced IDs. Verify accepted descriptors' exact references; reject duplicates, dangling references and cycles only where the pinned descriptor grammar forbids them, and keep required version mismatches distinct. Use actual freeze budget and check catalog remains unchanged on all parser verdicts.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Generate an admitted schema vector with independent referent graph. Keep field names same while swapping stable IDs only in a foreign binding: graph must reject unresolved reference even if displayed names match. Record accepted canonical identity map or scoped failure; no mutable catalog available to fuzzer.

## Paired interface R090 · E02

[Integration rule E02](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e02) · [Counterpart](../../tests/compatibility/schema_versions.contract.md).

E02 pure-validation half paired with tests/compatibility/schema_versions: generate inert two-field definitions with field identities 0x21, 0x22 and primary reference 0x21 under fixed catalog profile. Swap only display names (reference still 0x21); normalized IDs must remain intact. Negative changes primary referent to undeclared 0x23 while preserving matching-looking name; shape and semantic checks produce separate evidence and no catalog write.

## Implementation acceptance R097-TESTS-07

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D07 positive: accept inert qualified descriptor with IDs 0x21,0x22 and independent referent 0x22. Negative duplicate stable ID 0x21 with differing display label as synthetic validation fixture; cannot become canonical via display-name uniqueness. Return bounded parser state, record exact violation and zero catalog mutations; do not infer configuration/parsing proof as schema authority.

## End-to-end schedule R099-V07-1

[Implementation schedule V07](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v07) · [Step 2](../../tests/compatibility/schema_versions.contract.md#end-to-end-schedule-r099-v07-2) · [Step 3](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#end-to-end-schedule-r099-v07-3). Documentary acceptance only; not executed.

V07 setup: generate tiny inert descriptor with stable fields A/B and primary reference A, using declared grammar/profile. Positive parsed mapping preserves identifiers independent of display name; dangling A' fixture refuses semantic validity before catalog tests. Record exact descriptor fingerprint and authorized target-independent parse evidence.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R099-V07-1 sign-off binds parser build and exact schema grammar/descriptor registry, with independent stable A/B map and declared primary reference. Dangling A' must not qualify because a display alias matches. Instrument bounded node/work checks and zero catalog publication; missing immutable mapping oracle or phase observer yields Incomplete, not schema migration approval.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build pure bounded target only after samueldb-schema/src/validation.rs and approved canonical descriptor grammar can validate independent generated stable ID/reference sets. Feed valid and dangling referent fixtures before any staged catalog operation; schema-version compatibility consumes inert verdict, not permission to publish. Missing registered grammar or completed-reference observation blocks this fuzz lane, and there is no mutable catalog port.

## Failure decisions R113

[Effect, cleanup and retry rules](../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R099-V07-1: dangling field reference under declared immutable identity registry must refuse; reached acceptance based on approximate name/label match is Fail. If the duplicate/missing-reference mutation wasn't generated or no independent reference map is retained, mark Incomplete, not parser pass. Custody includes canonical seeds and exact selected schema edition; rerun pure bounded syntax/semantic fixture without attaching a mutable catalog.

## Master clause reconciliation R119 M45-004

[Pinned master clause M45-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2891-L2891) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m45-004). Reviewed-partial; design only, runtime NotRun.

Generate bounded inert synthetic schema descriptors from independent sets of stable IDs and reference edges. Mutate one required reference to dangling or one stable ID duplicate under same labels; expected strict rejection cannot be repaired by alias substitution. For accepted descriptors independent reference map and full-consumption oracle match canonical projection; capture seed/grant with no catalog authority or mutable source attached.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Exact schema parser robustness evidence can support approved schema target when grammar/profile and grants match, but does not qualify migration or catalog transactions. Schema owner independently checks stable IDs/references and zero publication from inert parser. Missing complete-reference or edition evidence leaves that parser claim incomplete; requalify for structural schema/profile changes, never try a loose-cast reader or mutable catalog to repair rejected input.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Target only inert parsing and samueldb-schema/src/validation.rs for the qualified descriptor grammar, with independent generated stable IDs and reference graph. No mutable catalog or migration executor allowed to turn an invalid descriptor into an apparent successful fixture. Missing exact grammar/bounded-reference observation blocks verdict without treating display aliases as identity.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ03 schema worksheet: independent finite ID set {0x21,0x22} with key reference 0x21, then same names and missing reference 0x23. Record exact grammar, bounded budget and expected accepted/refused structure without mutable catalog. Reviewer retains ID/reference map and no-publish evidence; structure does not approve a migration. Only synthetic vectors, reflect unsupported version separately from invalid reference. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L1: Rust contract: fuzz/fuzz_targets/schema_parse.rs | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-04A166B9876C1B3636DA-813FFB0E44 | 12 | requirement_group |
| REQ-04A166B9876C1B3636DA-6D2BA34116 | 17 | requirement_group |
| TEST-04A166B9876C1B3636DA-A2E94225D0 | 22 | evidence_group |
| TEST-04A166B9876C1B3636DA-054E306228 | 61 | evidence_group |
| TEST-04A166B9876C1B3636DA-65BCA1FC25 | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Bounded synthetic schema/canonical descriptor fuzz input includes negotiated profile, scope, bytes/spec, deterministic seed and finite budget. Codec validates framing only; Schema and Catalog validate exact logical descriptors and staged uniqueness. Harness observes refusal and no active publication.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../docs/implementation/71-d1c-catalog-records.md) · [02-core-api-identities.md](../../docs/implementation/02-core-api-identities.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [validation.contract.md](../../crates/samueldb-schema/src/validation.contract.md) · [validation.contract.md](../../crates/samueldb-catalog/src/validation.contract.md) · [decoder.contract.md](../../crates/samueldb-encoding/src/decoder.contract.md).

### Normative behaviour and paired verification

**REQ-04A166B9876C1B3636DA-R149-01.** MUST mutate malformed and invalid descriptors independently from valid alternate UTF-8 spellings. Required relation primary field must resolve exactly once with admitted nonnullable key domain, exact field IDs unique within object and field/object names unique within respective scope. Do not normalize names or silently fill missing fields.

**TEST-04A166B9876C1B3636DA-R149-01 (NotRun; verifies REQ-04A166B9876C1B3636DA-R149-01).** Seed relation fields A Integer PK and nullable price Decimal. Mutate to duplicate FieldID, duplicate exact name, empty/NUL name, nullable PK, missing PK, unsupported Rational key; each refuses after applicable admission. Valid composed é vs decomposed e+combining acute names remain distinct, not merged by a fuzzer normalization.

**REQ-04A166B9876C1B3636DA-R149-02.** MUST enforce bounded decoder extent, recursion and descriptor work before expensive allocation. A valid but overbudget spec is ResourceExhausted, malformed child or wrong exact tag is typed refusal after sufficient admission. Record existing catalog root/epochs and owner poll to establish no publication.

**TEST-04A166B9876C1B3636DA-R149-02 (NotRun; verifies REQ-04A166B9876C1B3636DA-R149-02).** Seed a 16-octet ID with valid nonzero bytes, truncate to 15, replace with zero, and construct valid long field name over allowed grant. First two invalid identity representations, third resource refusal rather than fabricated invalid UTF-8. Fuzz rejected create leaves no descriptor, epoch change or owned reservation.

### Applicability and open decisions

No production schema, provider, protected data or remote calls. Test fixture uses actual declared owner surfaces; fuzz parser success does not confer write permission.

**Open before D4:** Need reviewed fuzz/runtime closure and deterministic seeded/minimized corpus with scope/budget and owner visibility instrumentation. NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

Use independently authored schema descriptors and compare accepted identities without reusing schema validation as oracle. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F02.md](../../docs/implementation/features/F02.md) · [F14.md](../../docs/implementation/features/F14.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [schema_versions.contract.md](../../tests/compatibility/schema_versions.contract.md).

**REQ-04A166B9876C1B3636DA-R193-01.** Duplicate field IDs MUST not become two distinct fields or overwrite the first declaration.

**TEST-04A166B9876C1B3636DA-R193-01 (NotRun; verifies REQ-04A166B9876C1B3636DA-R193-01).** Clone a valid descriptor and duplicate its field identity with a different name/type. Record independent list cardinality and ID collisions; malformed descriptor must not become catalog revision, including after depth/size budget refusal. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Exact schema descriptor codec and isolated parser harness..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

Use actual selected mode3 Encoding descriptor codec documented in lib and Doc71; bounded defensive synthetic byte framing of one registered logical create descriptor (not arbitrary user schema/JSON parser or Catalog authority). Independent fixture is original literal ID1-B bytes from Doc67: 106 octets, SHA-256 cc3654f1fa02fda633fed99a74dc764cf9fba421d59f6515262fd30316affbfc, complete Sequence with declared items name and ordered fields id and price, primary FieldID ...01, known Integer/Decimal codes and nullable bits. Owner codec output is inert exact decoded representation subject to caller admitted descriptor context, not creation or recovery admission. Reuse existing mode3 structural/descriptor decode role (no private bypass of bootstrap evidence). For detached fixture branch require exact framed structural result only, no fabricated trusted owner context. Generate deterministic finite mutation corpus: original, every strict prefix length 0..105, appended 00, nonminimal length outer 08 e8 00 (same declared 104 length), and known invalid original type tag 0xff; all malformed mutated frame outcomes must be evaluated only once inspected completely as appropriate. No whole-descriptor arbitrary grammar, no provider, no successful structural-only stale scope extension. New private verification source proposal: exact fuzz/fuzz_targets/schema_parse.rs relative ../../../fuzz/fuzz_targets/schema_parse.rs to crates/samueldb-encoding/src/decoder.rs as one private cfg(test)-only child under existing native d1c-id1 selected owner unit target. No standalone Cargo integration/fuzz target, dependency, production module, public export, changed previous ordinary graph or relocation. Preserve existing owner inline tests; exact independent future compiler path, owner role/feature closure, and P-SAFE unit graph must be confirmed; duplicate target or ordinary inclusion refuses. Keep previously approved fuzz package matrix unchanged: this is an Encoding-owner private unit child, not another Cargo fuzz feature.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-encoding/Cargo.toml.contract.md) · [decoder.contract.md](../../crates/samueldb-encoding/src/decoder.contract.md) · [67-g2-durable-golden-vectors.md](../../docs/implementation/67-g2-durable-golden-vectors.md) · [71-d1c-catalog-records.md](../../docs/implementation/71-d1c-catalog-records.md) · [lib.contract.md](../../crates/samueldb-encoding/src/lib.contract.md).

**REQ-04A166B9876C1B3636DA-R197-01.** An admitted exact descriptor frame MUST produce original complete bounded field sequence or reject; a malformed/truncated frame cannot yield partial descriptor or authority.

**TEST-04A166B9876C1B3636DA-R197-01 (NotRun; verifies REQ-04A166B9876C1B3636DA-R197-01).** NotRun: exact ID1-B literal from Doc67 and expected fields [id Integer nonnull, price Decimal nullable], ordinal order and exact full consumption, verify independently frozen length/hash. Strict prefixes and appended octet refuse; redundant LEB128 08 e8 00 invalid, same prefix denied before completion yields ResourceExhausted, not malformed conclusion. Never allocate or publish partial schema; no Catalog create, epoch or writer. For byte mutations lacking independently decidable semantics, require no panic, no prefix and no leaked backing rather than falsely establish validity.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Generic raw schema grammar parser, schema DDL and SCHEMA-DRAFT1 migration authority remain distinct; typed descriptor validation beyond selected codec belongs to owner..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion fuzz/fuzz_targets/schema_parse.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): FUZZ-SCHEMA-ID1-FRAME. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-04A166B9876C1B3636DA-R198-01.** Preserve exact approved role fuzz/fuzz_targets/schema_parse.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-04A166B9876C1B3636DA-R198-01 (NotRun; verifies REQ-04A166B9876C1B3636DA-R198-01).** RV198-APPROVAL: compare exact fuzz/fuzz_targets/schema_parse.contract.md membership and scope FUZZ-SCHEMA-ID1-FRAME with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev226 — canonical durable create bytes

**REQ-04A166B9876C1B3636DA-R226-01.** Implement only approved FUZZ-SCHEMA-ID1-FRAME as private selected Encoding decoder unit child. Deterministic independent literal ID1-B 106-byte fixture with expected raw SHA256, every strict prefix 0..105, appended byte, outer length nonminimal, invalid version tag, cancellation and original resource settlement. The verifier is inert selected descriptor shape, not owner-qualified schema, provider, recovery or publication.

**TEST-04A166B9876C1B3636DA-R226-01 (NotRun in design; verifies REQ-04A166B9876C1B3636DA-R226-01).** Run exact synthetic corpus and selected compiler test-only dependency proof; no standalone fuzz target, no ordinary dependency, no external fuzz package changes. Actual selected local evidence in separate register. No production qualification.
