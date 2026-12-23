---
document_id: "SDB-DOC-E00A3CF6FC7656B5456D"
title: "Rust contract: tests/integration/portability.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "tests/integration/portability.rs"
contract_level: 5
design_path: "tests/integration/portability.contract.md"
implementation_path: "tests/integration/portability.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E00A3CF6FC7656B5456D-813FFB0E44","REQ-E00A3CF6FC7656B5456D-6D2BA34116","REQ-E00A3CF6FC7656B5456D-R154-01","REQ-E00A3CF6FC7656B5456D-R154-02","REQ-E00A3CF6FC7656B5456D-R167-01","REQ-E00A3CF6FC7656B5456D-R173-01","REQ-E00A3CF6FC7656B5456D-R193-01","REQ-E00A3CF6FC7656B5456D-R196-01","REQ-E00A3CF6FC7656B5456D-R197-01"]
test_ids: ["TEST-E00A3CF6FC7656B5456D-A2E94225D0","TEST-E00A3CF6FC7656B5456D-DCB9B47944","TEST-E00A3CF6FC7656B5456D-374CE85C3B","TEST-E00A3CF6FC7656B5456D-R154-01","TEST-E00A3CF6FC7656B5456D-R154-02","TEST-E00A3CF6FC7656B5456D-R167-01","TEST-E00A3CF6FC7656B5456D-R173-01","TEST-E00A3CF6FC7656B5456D-R193-01","TEST-E00A3CF6FC7656B5456D-R196-01","TEST-E00A3CF6FC7656B5456D-R197-01"]
referenced_requirement_ids: ["F61","F64","P099"]
prior_document_sha256: "54108640611c86a92e224da6f49dddd206ee610ceebee51e0a34c62634980e6f"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "57952cb7491cd3aafb14265f66ead85dcc75d48bb4ee22ba95826fa25da4cdb8"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E00A3CF6FC7656B5456D-813FFB0E44","REQ-E00A3CF6FC7656B5456D-6D2BA34116"],"dependency":["TEST-E00A3CF6FC7656B5456D-374CE85C3B"],"verification":["TEST-E00A3CF6FC7656B5456D-374CE85C3B"]}}
paired_requirement_tests: [{"requirement":"REQ-E00A3CF6FC7656B5456D-R154-01","test":"TEST-E00A3CF6FC7656B5456D-R154-01","status":"NotRun"},{"requirement":"REQ-E00A3CF6FC7656B5456D-R154-02","test":"TEST-E00A3CF6FC7656B5456D-R154-02","status":"NotRun"},{"requirement":"REQ-E00A3CF6FC7656B5456D-R167-01","test":"TEST-E00A3CF6FC7656B5456D-R167-01","status":"NotRun"},{"requirement":"REQ-E00A3CF6FC7656B5456D-R173-01","test":"TEST-E00A3CF6FC7656B5456D-R173-01","status":"NotRun"},{"requirement":"REQ-E00A3CF6FC7656B5456D-R193-01","test":"TEST-E00A3CF6FC7656B5456D-R193-01","status":"NotRun"},{"requirement":"REQ-E00A3CF6FC7656B5456D-R196-01","test":"TEST-E00A3CF6FC7656B5456D-R196-01","status":"NotRun"},{"requirement":"REQ-E00A3CF6FC7656B5456D-R197-01","test":"TEST-E00A3CF6FC7656B5456D-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Public AP1 exact schema, logical-root authority, signature/trust and typed import are still held."}
r196_review: {"disposition":"Positive joint narrow verification candidate; owner scope and private attachment approval pending; NotRun","remaining_gate":"Separate same-version independent cross-reader interoperability, signed/typed logical AP1, real archive source, trust and import/restore remain held."}
approved_design_scopes: ["VERIFY-PORTABILITY: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/integration/portability.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/integration/portability.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** [26-universality-work-packages](../../docs/implementation/26-universality-work-packages.md).  
**Feature obligations:** [F61](../../docs/implementation/features/F61.md), [F64](../../docs/implementation/features/F64.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
AP1 typed schema and imported origin evidence fixture: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Verify scoped signed archive independently, hold missing companion and corrupt source as explicit failed equivalence.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Independent integration oracles (R082)

Use exact wide integer 9007199254740993, rational 1/3, and explicit absence under two supported target profiles. Compare canonical frames and logical types, not only display. A target lacking one required typed carrier must refuse closed; it cannot claim portable success by narrowing or conflating absence.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M50-020](../../docs/implementation/414-r083-master-clause-contract-audit.md#m50-020).

Read two independently produced release-evidence packets for the exact same target, source, dependency lock, build inputs and canonical artifact policy. Compare expected normalized archive contents and declared artifact digest; unexplained payload-byte differences or missing recipe provenance fail reproducibility rather than being treated as benign host variance. Markdown ZIP repeatability is not evidence of produced Rust binary reproducibility.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M34-009](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m34-009), [M39-248](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-248), [M39-256](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-256).

Accept release reproducibility evidence only from two isolated builds of the same approved artifact identity, with source, dependency lock, resolved feature map, target, recipe and actual tool identities matched. Alter one resolved dependency or artifact byte and require mismatch, not equivalence via a matching version string. Content-normalized design ZIP is not Rust artifact attestation.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Represent explicit sparse zero at (0,1) with default 7 for shape [2,2] and preserve exact axis IDs in qualified typed transport A→B→A. A comparator of canonical type, shape, explicit coordinate map and fill distinguishes this from all-default representation. An opaque carrier may preserve bytes without claiming semantic round-trip, and disjoint scopes never map solely on matching labels.

## Paired interface R089 · V08

[Integration rule V08](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v08) · [Counterpart](../../tests/integration/scientific_descriptors.contract.md).

V08 interchange half paired with scientific_descriptors: round-trip the exact admitted HDL descriptor/chunk sequence across supported target and back; compare signal IDs, 1/10 tick period, ordered changes and same read oracle. Opaque carrier intentionally tested in separate mode can preserve bytes but cannot claim HDL semantic portability. Emit carrier competence, byte fidelity and independent typed verdict.

## Implementation acceptance R097-TESTS-13

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D13 positive: export authorized exact timestamp/descriptor and value carrier under one pinned profile and verify namespace-independent typed identity at target using declared mapping. Negative matching display timestamp under unqualified timebase does not decode as original semantics; opaque carriage may preserve bytes only under explicitly separate supported mode. Record bytes and semantics independently, release failed import staging.

## End-to-end schedule R098-V08-3

[Implementation schedule V08](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v08) · [Step 1](../../tests/integration/scientific_descriptors.contract.md#end-to-end-schedule-r098-v08-1) · [Step 2](../../tests/integration/archive_format_parity.contract.md#end-to-end-schedule-r098-v08-2). Documentary acceptance only; not executed.

V08 independent observable: approved exact round-trip verifies descriptor identity, tick period 1/10, ordered tuples and UNSET/10 reference observations; altered bundle cannot return typed HDL success merely because remaining bytes hash. Separate opaque transport and typed scientific parity; record bounded scope and cleanup with no assumed provider approval.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R098-V08-3 capture both exact source/target portability profiles and independent HDL identity/order oracle: width two, tick period 1/10, UNSET at 3 and 10 at 4. Byte fidelity alone does not authorize typed equivalence after descriptor loss. Missing semantic carrier, descriptor binding or historic read witness marks Incomplete, not fully portable by archive integrity.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Wire only after samueldb-encoding/src/interchange.rs qualified transport and samueldb-migration/src/portable_archive.rs named carrier obligations exist. Load independently expected typed descriptor/opaque distinctions and compare archive fidelity before authorized semantic read-back, never source authority from bytes alone. Portable profiles reviewer consumes byte and semantic verdict separately; unavailable carrier or descriptor proof blocks corresponding claim.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R098-V08-3: absent exact HDL descriptor prevents typed parity, although explicitly admitted opaque transport may preserve bytes. Reached typed success despite unknown role/tick order is Fail. Missing canonical source/target or read-oracle evidence is Incomplete. Preserve original/altered archive versions and scope, close isolated typed import candidate, rerun same pinned target profile with qualified typed carrier rather than silently accepting a lossy alternate.

## Master clause reconciliation R118 M50-020

[Pinned master clause M50-020](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3000-L3000) · [Reconciliation register](../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m50-020). Reviewed-partial; design only, runtime NotRun.

Require two independently generated release artifacts under same pinned source, locked dependencies, target/feature tuple, approved environment and canonicalization policy. Compare normalized artifact name/content inventory and payload digest after declared allowable metadata normalization; extra compiled bytes, profile drift or unknown tool provenance prevents reproducibility signoff. Design ZIP repeatability is tracked separately from future binary artifacts.

## Release qualification relevance R123

[Named release boundaries](../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later exact typed archive/scientific/carrier profiles require independently bound source/target and exact logical descriptors plus byte- and semantics-level evidence. Missing compatible carrier yields defined refusal or separately admitted opaque transport, not coercion. First build supports its narrow typed embedded values independently, with no claim of generalized cross-target semantic portability.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use admitted portable carrier via samueldb-encoding/src/interchange.rs and canonical archive/schema evidence through samueldb-migration/src/portable_archive.rs. Internal byte-equality oracle cannot decode unknown type using a matching display or take data/restore authority from manifest hash. Missing semantic carrier/descriptor proof leaves explicit opaque handling where separately authorized or scoped refusal, with no typed success projection.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR16 fixture: exact sparse shape [2,2] default fill 7 and explicit stored zero at (0,1), stable ordered axis IDs. Independently verify authorized carrier A→B→A preserves shape, axes and explicit coordinate map; opaque carrier may preserve bytes while not qualifying semantic recovery. Retain source/target descriptor and carrier/profile tuple plus independently derived logical and byte checks. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: tests/integration/portability.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L1: Rust contract: tests/integration/portability.rs | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R115 | Review section |
| Serialization | L59: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R123 | Review section |
| Observability | L67: Implementation sign-off evidence R106 | Review section |
| Testing | L1: Rust contract: tests/integration/portability.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E00A3CF6FC7656B5456D-813FFB0E44 | 12 | requirement_group |
| REQ-E00A3CF6FC7656B5456D-6D2BA34116 | 17 | requirement_group |
| TEST-E00A3CF6FC7656B5456D-A2E94225D0 | 22 | evidence_group |
| TEST-E00A3CF6FC7656B5456D-DCB9B47944 | 67 | evidence_group |
| TEST-E00A3CF6FC7656B5456D-374CE85C3B | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R086; L48: Represent explicit sparse zero at (0,1) with default 7 for shape [2,2] and preserve exact axis IDs in qualified typed transport A→B→A. A comparator of canonical type, shape, explicit coordinate map and fill distinguishes this from all-default representation. An opaque carrier may preserve bytes without claiming semantic round-trip, and disjoint scopes never map solely on matching labels. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-E00A3CF6FC7656B5456D-813FFB0E44, REQ-E00A3CF6FC7656B5456D-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R129; L102: Use admitted portable carrier via samueldb-encoding/src/interchange.rs and canonical archive/schema evidence through samueldb-migration/src/portable_archive.rs. Internal byte-equality oracle cannot decode unknown type using a matching display or take data/restore authority from manifest hash. Missing semantic carrier/descriptor proof leaves explicit opaque handling where separately authorized or scoped refusal, with no typed success projection.; existing IDs TEST-E00A3CF6FC7656B5456D-374CE85C3B | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R115; L84: R098-V08-3: absent exact HDL descriptor prevents typed parity, although explicitly admitted opaque transport may preserve bytes. Reached typed success despite unknown role/tick order is Fail. Missing canonical source/target or read-oracle evidence is Incomplete. Preserve original/altered archive versions and scope, close isolated typed import candidate, rerun same pinned target profile with qualified typed carrier rather than silently accepting a lossy alternate. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R134; L108: WR16 fixture: exact sparse shape [2,2] default fill 7 and explicit stored zero at (0,1), stable ordered axis IDs. Independently verify authorized carrier A→B→A preserves shape, axes and explicit coordinate map; opaque carrier may preserve bytes while not qualifying semantic recovery. Retain source/target descriptor and carrier/profile tuple plus independently derived logical and byte checks. NotRun.; existing IDs TEST-E00A3CF6FC7656B5456D-374CE85C3B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E00A3CF6FC7656B5456D-813FFB0E44, REQ-E00A3CF6FC7656B5456D-6D2BA34116 and existing verification identifiers TEST-E00A3CF6FC7656B5456D-374CE85C3B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Portability harness compares exact typed canonical source/target frames and scoped signed origin evidence, not display-only equality.

Controlling and related design paths: [26-universality-work-packages.md](../../docs/implementation/26-universality-work-packages.md) · [F61.md](../../docs/implementation/features/F61.md) · [F64.md](../../docs/implementation/features/F64.md).

### Normative behaviour and paired acceptance

**REQ-E00A3CF6FC7656B5456D-R154-01.** Typed portability MUST refuse when target lacks a required carrier rather than narrowing semantics.

**TEST-E00A3CF6FC7656B5456D-R154-01 (NotRun; verifies REQ-E00A3CF6FC7656B5456D-R154-01).** NotRun: Export absent field, explicit Null and exact value 0 in same synthetic archive; target without Null distinction refuses instead of merging values.

**REQ-E00A3CF6FC7656B5456D-R154-02.** Archive byte fidelity MUST NOT imply typed equivalence without required descriptor and origin evidence.

**TEST-E00A3CF6FC7656B5456D-R154-02 (NotRun; verifies REQ-E00A3CF6FC7656B5456D-R154-02).** NotRun: Preserve HDL payload bytes but remove tick-period/width descriptor; assert no typed portability success despite matching payload digest.

### Applicability and remaining decisions

Archive signatures and exact semantic interpretation require distinct evidence.

**Open before D4:** Actual portable profile qualification, codec verification and source preservation remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Design-only existing AP1 logical verification boundary. Portability fixture MUST separate logical equivalence and transferred source provenance from receiving-runtime execution. No compatibility/profile extension, runtime activation or format change.

Controlling design references: [25-independent-archive-reader.md](../../docs/implementation/25-independent-archive-reader.md) · [archive-format.md](../../docs/implementation/crates/archive-format.md) · [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-E00A3CF6FC7656B5456D-R167-01.** Portability fixture MUST separate logical equivalence and transferred source provenance from receiving-runtime execution.

**TEST-E00A3CF6FC7656B5456D-R167-01 (NotRun; verifies REQ-E00A3CF6FC7656B5456D-R167-01).** Verify one archived receipt in source-coordinate scope. An import mock attempts to label it a receiver commit; reject receiver commit label despite exact decoded values.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

Prospective AP1 logical offline/read-only verification only, no graph, wire format, code or public deployment change. Use synthetic owner-decoded descriptions with abstract scope/role/extent observations, not encoded AP1 bytes or wire goldens. No real credential, signing, trust provider, protected state, import/restore, runtime, extraction, repair or network action. AP1 structural validity, optional independently qualified provenance/freshness and typed logical coverage are separate verdict dimensions; physical B1/H1/ID1/F1/WAL are not equivalent inputs. Independent expected descriptor and typed coverage inventory are external fixture inputs; check source identity/cut, exact row and authorized receipt occurrences separately from receiver mapping. A locally valid structural/repacked model with omitted required record is not domain equivalence. Different selected scope with equal row values refuses; identical archived receipt in receiver coordinates remains original source provenance only. Structural proof, current authenticity/freshness and typed coverage not interchangeable. Actual AP1 wire decoding and receiving import not measured.

Controlling design references: [25-independent-archive-reader.md](../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md) · [archive-format.md](../../docs/implementation/crates/archive-format.md) · [archive_format_parity.contract.md](archive_format_parity.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md).

**REQ-E00A3CF6FC7656B5456D-R173-01.** MUST preserve original receipt/cut provenance and distinguish exact typed coverage from qualified receiver effects or scope-equivalent display.

**TEST-E00A3CF6FC7656B5456D-R173-01 (NotRun; verifies REQ-E00A3CF6FC7656B5456D-R173-01).** Proposed NotRun: same exact wide Integer/Rational rows with receipt origin O at cut C. One model omits that required receipt, one labels it receiver commit under new coordinate; neither demonstrates required coverage plus valid source provenance and no classification grants import.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Separate logical source/cut completeness, structure and trusted signature from target import authority. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [26-universality-work-packages.md](../../docs/implementation/26-universality-work-packages.md) · [F61.md](../../docs/implementation/features/F61.md) · [F64.md](../../docs/implementation/features/F64.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md).

**REQ-E00A3CF6FC7656B5456D-R193-01.** Matching archive bytes MUST NOT prove trusted author or complete selected source/cut.

**TEST-E00A3CF6FC7656B5456D-R193-01 (NotRun; verifies REQ-E00A3CF6FC7656B5456D-R193-01).** Use fixed known-good member bytes and remove required companion; independent manifest expectation remains unchanged, no full portability success. Unsigned U1 structural positive cannot satisfy authenticated AP1 request or open target writer. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Public AP1 exact schema, logical-root authority, signature/trust and typed import are still held..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

First-party proposed unsigned companion-only structural AP1 fixture verification; compare exact independent source/role/vector constants, not cross-reader interoperability or typed portability. U1-F private app remains independent and cannot serve as same-version parser. Joint proposal with underlying Rev196 candidate AP1-S1 with exact stored-byte digest Encoding subcell: one private cfg(test)-only child tests/integration/portability.rs (relative ../../../../../tests/integration/portability.rs) from crates/samueldb-archive-format/src/ap1/verify/mod.rs only in exact isolated ap1-s1 native unit selector. Preserve earlier inline tests and ordinary graph; exact underlying owner source and normal dependency role set jointly approved first. No additional package, dev/build edge, separate Cargo integration target or public export; verify actual source resolution independently, no duplicated path inclusion.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [mod.contract.md](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-archive-format/Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E00A3CF6FC7656B5456D-R196-01.** Selected AP1-S1 fixture MUST validate its exact structural companion extent and inventory without inferring logical root/history, source authenticity or restore permission.

**TEST-E00A3CF6FC7656B5456D-R196-01 (NotRun; verifies REQ-E00A3CF6FC7656B5456D-R196-01).** NotRun: exact independently fixed AS-01 627-byte manifest SHA-256 b0d2494c9366843ac99fa7053326c50363b964ec2cd81646664922ba32754bf9 with external 16×11 scope, 16×22 schema, 16×33 origin, cut42, expected companion ordinal7 and object bytes 0703616263 length5 digest b45d5063c11f1c7e73f45309b1e75d3195eea5d07ea2b4536f012a040eb719f6 yields structural positive only, logical_root Null and coverage not-claimed. Wrong scope/role, altered stored length/digest or omitted required original member refuses; denied last byte or incomplete inventory yields Indeterminate rather than absence verdict. Compare independently authored complete literal vector and source closure, not same parser and not U1-F as AP1-S1.

**Design handoff disposition:** Positive joint narrow verification candidate; owner scope and private attachment approval pending; NotRun.

**Remaining gate:** Separate same-version independent cross-reader interoperability, signed/typed logical AP1, real archive source, trust and import/restore remain held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/portability.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-PORTABILITY. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E00A3CF6FC7656B5456D-R197-01.** Preserve exact approved role tests/integration/portability.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-E00A3CF6FC7656B5456D-R197-01 (NotRun; verifies REQ-E00A3CF6FC7656B5456D-R197-01).** RV197-APPROVAL: compare exact tests/integration/portability.contract.md membership and scope VERIFY-PORTABILITY with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Selected private unit attachment

Exact independent documentary 627-byte AP1-S1 manifest and stored companion fixture, wrong scope/digest, missing/incomplete source and denied context refuse. Selected private AP1-S1 child only, not same-version independent decoder. Actual local test and selected unit source evidence recorded separately.
