---
document_id: "SDB-DOC-B5C8574BADFA9BC253C1"
title: "Implementation contract: samueldb-archive-format"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 173
status: "draft"
implementation_status: "not-assessed"
component: "archive-format"
contract_level: 2
design_path: "docs/implementation/crates/archive-format.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["encoding","types","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-B5C8574BADFA9BC253C1-R153-01","REQ-B5C8574BADFA9BC253C1-R153-02","REQ-B5C8574BADFA9BC253C1-R173-01"]
test_ids: ["TEST-B5C8574BADFA9BC253C1-R153-01","TEST-B5C8574BADFA9BC253C1-R153-02","TEST-B5C8574BADFA9BC253C1-R173-01"]
referenced_requirement_ids: ["F61","F64","F70"]
prior_document_sha256: "4d23aaa0febcf868f792e659423e77f67f904f0c8f09e6d68db7fdee604ff55a"
source_revision: "Rev145"
coverage_status: "R173 AP1 structural verification and closed-scope evidence; exact wire/build registry held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "eaced8c404b30ee327ba0fdd18feafcefde3ad30b424b157a7d1ccd7de7983d1"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-B5C8574BADFA9BC253C1-R153-01","test":"TEST-B5C8574BADFA9BC253C1-R153-01","status":"NotRun"},{"requirement":"REQ-B5C8574BADFA9BC253C1-R153-02","test":"TEST-B5C8574BADFA9BC253C1-R153-02","status":"NotRun"},{"requirement":"REQ-B5C8574BADFA9BC253C1-R173-01","test":"TEST-B5C8574BADFA9BC253C1-R173-01","status":"NotRun"}]
---

# Implementation contract: samueldb-archive-format

**Revision 016 proposal.** Gate G3 for first-party logical AP1 structural and scoped semantic verification when the corresponding format and evidence are qualified. No source shipped. This is the production interchange codec boundary, not the independently implemented reference verifier.

## Inputs, outputs and ownership

**Export surfaces:** ManifestView, MemberSpec, MemberVerification, CoverageReport, ArchiveVerdict.
**Allowed direct internal dependencies:** [encoding](encoding.md), [types](types.md), [resource](resource.md), [error](error.md).
**Feature work:** [F61](../features/F61.md), [F64](../features/F64.md), [F70](../features/F70.md). Supporting use for scoped transfer only; destination authorization and sharing policy remain with migration and governance.

The caller supplies authorized, read-only sources, exact member boundaries, expected profile/cut/scope, negotiated resource budget and optional verified signature or envelope evidence from a separately qualified authority. Do not search paths, fetch credentials, unpack automatically, issue trust from member-provided keys or accept externally asserted coverage with no matching archive evidence. Consume canonical AP1 CV1 byte records from the [existing AP1 design](../25-independent-archive-reader.md); no new format, defaults or wire IDs. Output phases separately: Structural, Provenance (including unknown offline freshness), and LogicalCoverage. ImportedWithVerifiedEquivalence can only come from migration after destination reconciliation, never from this crate. Unqualified or unsupported profile returns Unsupported before decoding/decrypting application records.

## Ordered workflow and exit criteria

1. Parse the manifest exactly once on a verified bounded byte source, rejecting duplicated/noncanonical descriptors, unknown critical requirements and scope mismatch. Stream member hashes and verify declared lengths, framing, types and stable ordering, with checked reservations.
2. Compute canonical logical evidence for only the explicitly captured authorized population and interval. Preserve exact types, omissions, receipt coverage and source coordinates. Unknown history or missing members cannot yield a strict logical equivalence verdict.
3. Keep digest and trust independent. A successful transport hash supplies no authority or freshness. Do not write source/destination, invoke callbacks, open stores, interpret credentials or create an import transaction. Return diagnostics without raw records. Consumer migration decides staging, mapping, reauthorization, publication and recovery.
4. Compare against the separately maintained leg of the [independent archive verifier](../25-independent-archive-reader.md) and the [portability fixtures](../27-portability-conformance-and-vectors.md). The independent reference decoder and production writer must not share this parser as their only implementation/oracle; run on a second host from published bytes. Compare expected exact verdicts for malformed lengths, required-feature mismatch, absent history and scope substitution. Explicitly exclude F1 physical files, D1C-B1, WAL and backup recovery. See the [file overlay](../81-workspace-expansion-overlay.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | L11: literal candidate | Review context |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L11: literal candidate | Review context |
| Requirements | L18: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L11: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | L13: Ordered workflow and exit criteria | Review section |
| Algorithms | L13: Ordered workflow and exit criteria | Review section |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L11: literal candidate | Review context |
| Concurrency | L18: literal candidate | Review context |
| Scalability | L11: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L11: literal candidate | Review context |
| Resource safety | L8: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L8: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L17: literal candidate | Review context |
| Persistence | L18: literal candidate | Review context |
| Serialization | L1: Implementation contract: samueldb-archive-format | Review section |
| Compatibility | L11: literal candidate | Review context |
| Extensibility | L11: literal candidate | Review context |
| Configuration | L9: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Interoperability | L11: literal candidate | Review context |
| Compliance | L9: literal candidate | Review context |
| Testing | L18: literal candidate | Review context |
| Implementation plan | L13: Ordered workflow and exit criteria | Review section |
| Acceptance criteria | L13: Ordered workflow and exit criteria | Review section |
| Traceability | L11: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L11: literal candidate | Review context |
| References | L8: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `encoding`, `types`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–13, Inputs, outputs and ownership; L8: **Export surfaces:** ManifestView, MemberSpec, MemberVerification, CoverageReport, ArchiveVerdict. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–13, Inputs, outputs and ownership; L8: **Export surfaces:** ManifestView, MemberSpec, MemberVerification, CoverageReport, ArchiveVerdict. | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bounded approved AP1 source -> logical-phase archive verification owned exports; external authorities independently decide trust and import.

Controlling and related design paths: [lib.contract.md](../../../crates/samueldb-archive-format/src/lib.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-archive-format/Cargo.toml.contract.md) · [25-independent-archive-reader.md](../25-independent-archive-reader.md).

### Normative behaviour and paired acceptance

**REQ-B5C8574BADFA9BC253C1-R153-01.** The crate MUST keep structural coverage, provenance and logical equivalence distinct through its exposed verdict.

**TEST-B5C8574BADFA9BC253C1-R153-01 (NotRun; verifies REQ-B5C8574BADFA9BC253C1-R153-01).** NotRun: Archive all required logical members with no qualified provenance; ensure structure may pass and trusted equivalence is not asserted.

**REQ-B5C8574BADFA9BC253C1-R153-02.** The crate MUST remain within encoding/types/resource/error ceiling and MUST NOT claim B1/H1 replay qualification.

**TEST-B5C8574BADFA9BC253C1-R153-02 (NotRun; verifies REQ-B5C8574BADFA9BC253C1-R153-02).** NotRun: Inspect proposed dependency and export graphs for backup adapter supporting H1 replay; reject active direct edge and unowned restore surface.

### Applicability and remaining decisions

AP1 is reusable first-party read-only format, not recovery, security or ingestion owner.

**Open before D4:** Concrete schema, independent decoder parity and qualification remain pending.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 173 — Portable archive structural verification

Read-only portable logical design only. Compare exact selected AP1 identity, never reclassify physical B1/H1/ID1/F1/WAL. No new registry assignments, algorithms, native paths, export/import authority, code, build graph or runtime qualification.

Controlling design references: [25-independent-archive-reader.md](../25-independent-archive-reader.md) · [manifest.contract.md](../../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) · [member.contract.md](../../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [mod.contract.md](../../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md) · [coverage.contract.md](../../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [mod.contract.md](../../../crates/samueldb-archive-format/src/ap1/mod.contract.md) · [lib.contract.md](../../../crates/samueldb-archive-format/src/lib.contract.md).

**REQ-B5C8574BADFA9BC253C1-R173-01.** Archive-format authority MUST state wire AP1 stays unqualified pending exact approved byte registry, profile/ABI/feature and independent cross-reader fixtures; parameterized occurrence verification may be designed using explicit immutable bounded read source and expected schema only. First-party parsers, exporters, native backups and independent reference evidence are distinct; no same parser as its only oracle, trust from archive metadata, logical-equivalence-to-live or writer/recovery authority. No new dependency or byte assignment.

**TEST-B5C8574BADFA9BC253C1-R173-01 (NotRun; verifies REQ-B5C8574BADFA9BC253C1-R173-01).** NotRun: Run planned design fixtures from independent authored manifest occurrences, measured extents and two separate readers; verify same structural outcomes and mismatches without access to destination. Withhold exact standalone registry or independent decoder and check portable wire readiness remains held.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
