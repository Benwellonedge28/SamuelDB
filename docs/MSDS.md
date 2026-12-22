---
document_id: "SDB-DOC-DD563E736D2DDA48DEC1"
title: "Mukandara Software Design Standard (MSDS) 1.0.0"
document_type: "engineering-standard"
schema_version: "1.0.0"
revision: 2
package_revision: 151
status: "adopted-design-standard"
implementation_status: "not-applicable"
component: "Software design governance"
contract_level: 0
design_path: "docs/MSDS.md"
implementation_path: null
parent_contract: "docs/DESIGN_PRINCIPLES.md"
dependencies: []
dependency_status: "documentary standard; no code dependencies"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["MSDS-GOV-001","MSDS-GOV-002","MSDS-GOV-003","MSDS-GOV-004","MSDS-GOV-005","MSDS-GOV-006","MSDS-GOV-007","MSDS-GOV-008"]
referenced_test_ids: ["MSDS-TEST-001","MSDS-TEST-002","MSDS-TEST-003","MSDS-TEST-004"]
coverage_status: "owner-approved flexible structure; semantic review per contract"
maturity: "not-applicable"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "212bdb71a628c25d5b8d0812ec190e2409950370830ec4e794695aa6797abebd"
---

# Mukandara Software Design Standard (MSDS) 1.0.0

This is the consolidated document standard for SamuelDB and the wider Mukandara software ecosystem: Vimbai, Tariro, Zamani, Sankofa, Zipporah Studio and future repositories. The SamuelDB-specific governing commitments and stable identifiers MSDS-GOV-001–008 / MSDS-TEST-001–004 are retained in [Design Principles](DESIGN_PRINCIPLES.md#mukandara-software-design-standard-msds-100). This document elaborates those identifiers and the owner's approved flexible structure; it does not introduce independent architectural authority or alter any project-specific feature.

**Normative structural choice:** the coverage catalogue and example headings below are not a fixed section count, sequence or compulsory literal label. Every design document MUST be organized to suit its actual scope, responsibility, complexity and risk. Applicable obligations MUST be substantively covered directly, inherited by exact controlling reference, or marked inapplicable with an explicit component-specific reason. Sections may be combined, split, reordered or extended. Empty headings, generic filler, unsupported N/A, heading/keyword matches and automatic metadata alone do not qualify as complete documentation. Existing paths and previous requirements must remain intact.

## Identity, format and revision

Use Markdown with machine-readable YAML metadata. Stable document and requirement identities persist through edits and path moves. The example front matter below is illustrative; a design with no single implementation target may use null with a reason, and fields may be extended for its actual role and evidence. No configuration or executable implementation is created by a design document.

```yaml
---
document_id: "<stable-unique-id>"
title: "<component-name>"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 1
status: "draft"
implementation_status: "not-started"
component: "<component>"
design_path: "<path/to/file.md>"
implementation_path: "<path/to/file.rs>"
parent_contract: "<parent-design>"
dependencies: []
requirement_ids: []
test_ids: []
maturity: "unassessed"
runtime_evidence: "NotRun"
---
```

Use canonical paths and reference independent evidence; empty dependency and requirement lists must never disguise missing review. A parent may be an explicit set if several controlling clauses apply. Separate local requirement IDs from referenced upstream IDs. Record confirmed dependencies versus candidate dependencies, exact source/profile revision, and draft/review/approved state independently from runtime evidence. Preserve existing IDs; allocate new IDs only for genuinely new clauses and test obligations.

## Extensible coverage catalogue (illustrative areas; flexible organization)

| Area | Purpose |
|---|---|
| Document metadata | Identity, version, status and traceability |
| Purpose | Why the component exists |
| Scope | Applicable features, profiles and exclusions |
| Ownership | Responsibilities exclusively owned by this component |
| Does not own | Explicit ownership boundaries and other controlling authorities |
| Requirements | Functional and nonfunctional requirements, prohibited behaviour |
| Definitions | Terminology, semantic distinctions, and units |
| Design principles | Mandatory architecture rules |
| Invariants | Conditions that remain true at defined observation boundaries |
| Architecture | Internal component organization and authority interfaces |
| File structure | Directories, files, planned implementation paths and roles |
| Dependencies | Approved, candidate and prohibited dependency directions |
| Data model | Types, structures, relationships and exact semantics |
| Interfaces | Named inputs, outputs, public/internal contracts |
| Behaviour | Expected operational behaviour, preconditions and effects |
| Algorithms | Processing logic, numerical rules, complexity and fallibility |
| State management | States, transitions, ownership and lifecycle |
| Integration | Authoritative producers, validation, outputs and authorized consumers |
| Concurrency | Parallelism, synchronization, ownership and isolation |
| Scalability | Growth, checked physical bounds and no arbitrary semantic ceilings |
| Performance | Efficiency and measurable scoped targets |
| Determinism | Reproducibility, ordering and explicit nondeterministic inputs |
| Resource safety | Memory, CPU, storage/network allocation, budgets and cleanup |
| Security | Threats, controls, authorization and trust boundaries |
| Privacy | Data minimization, disclosure and protection |
| Errors | Typed taxonomy, precedence, safe detail and retry discipline |
| Reliability | Failure tolerance and resilience under stated assumptions |
| Recovery | Interruptions, state restoration, retries and uncertain outcomes |
| Persistence | Storage, durability, retention and evidence guarantees |
| Serialization | Canonical encoding/decoding, version and validation ownership |
| Compatibility | Forward/backward and directional compatibility |
| Extensibility | Expansion through qualified interfaces without duplicating authority |
| Configuration | Policy-driven settings, defaults, scopes and restrictions |
| Observability | Sanitized logs, metrics, traces and diagnostic evidence |
| Interoperability | External systems, adapters and applicable standards |
| Compliance | Applicable regulatory, licensing and technical obligations |
| Testing | Independent positive, negative, boundary and failure fixtures |
| Implementation plan | Ordering, prerequisites, dependencies and stop conditions |
| Acceptance criteria | Observable measurable completion conditions |
| Traceability | Requirements → exact implementation paths → tests → evidence |
| Design decisions | Decisions, rationale, alternatives and controlling approvals |
| Risks | Known risks, mitigations and residual uncertainty |
| Open issues | Unresolved decisions and blockers; do not invent answers |
| References | Exact authoritative related specifications and revisions |
| Revision history | Evolution and retained/change/requalification evidence |

The catalogue is an applicability review, not a rigid outline. A large subsystem design will often address most areas. A leaf module may inherit a clause or explicitly justify why persistence, interoperability, configuration, a distributed algorithm or another area does not apply. A historical trace, evidence record or navigation document is not an independent implementation contract and must not be padded to impersonate one.

## Applicability for every contract

The full extensible coverage catalogue applies according to the responsibility, risk, complexity and context of every design contract, including individual source files. There is no required fixed subset, minimum number, maximum number or order of sections or topics. A leaf may require additional specialized guarantees; a complex file may address every relevant area and more. The owner MUST state where each relevant obligation is specified, inherited from an exact controlling clause, or genuinely inapplicable with a component-specific reason. An omitted relevant requirement is a gap, not a formatting choice. Automated coverage must not truncate review to a preselected list or enforce a heading count. Historical coverage indexes are review inputs, not policy.

## Hierarchy and directory placement

- Level 0: master architecture, software ecosystem, global invariants.
- Level 1: subsystem design, major architecture boundaries.
- Level 2: crate/package contract, ownership, public guarantees.
- Level 3: module design, internal responsibilities and interfaces.
- Level 4: per-file implementation contract, exact requirements and corresponding source.
- Level 5: verification contract, independent tests, evidence and acceptance.

A lower-level contract inherits higher guarantees and MUST NOT silently weaken, contradict, or duplicate them. Higher-level summaries do not constitute a second implementation authority. Identify authoritative parent and handoff scope explicitly.

Keep design documents alongside their corresponding implementation paths wherever practical. This migration must not restructure the existing repository or duplicate central historical authority documents. The following layout is an illustrative example, **not a command to rename existing SamuelDB paths or create Rust files in this ZIP**:

```text
SamuelDB/
  ARCHITECTURE.md
  REQUIREMENTS.md
  ROADMAP.md
  crates/storage/
    Cargo.toml
    DESIGN.md
    CONTRACT.md
    src/
      lib.md
      lib.rs
      page/
        DESIGN.md
        mod.md
        mod.rs
        allocator.md
        allocator.rs
        checksum.md
        checksum.rs
      recovery/
        DESIGN.md
        mod.md
        mod.rs
        replay.md
        replay.rs
```

SamuelDB currently uses its established `.contract.md` companion convention. Preserve these exact paths; the illustrative `.md` suffix does not authorize a rename.

## Integration and normative requirement language

Describe the actual producer (upstream ownership and authoritative evidence), component input validation and transfer, owned processing/invariants, output/guarantees and authorized compatible consumers:

```text
Producer
  authoritative input and upstream guarantees
      ↓ validation and input contract
Component
  owned processing, invariants and controlled effects
      ↓ output contract and guarantees
Consumer
  any authorized, compatible consumer
```

Reusable components remain consumer-independent: do not hardcode a particular product or duplicate another subsystem's responsibilities.

| Keyword | Definition |
|---|---|
| MUST | Mandatory requirement |
| MUST NOT | Strict prohibition |
| SHOULD | Expected unless a justified exception exists |
| SHOULD NOT | Discouraged unless an exception is justified |
| MAY | Permitted optional behaviour |

Assign stable identifiers to mandatory requirements and acceptance cases. Example labels: REQ-STORAGE-001, INV-STORAGE-001, SEC-STORAGE-001, ERR-STORAGE-001, TEST-STORAGE-001. Preserve the existing project-specific ID namespace; these examples are not newly allocated SamuelDB IDs. Requirements and tests are paired by actual coverage, not by ID adjacency. One requirement may require multiple cases, and a test can cover multiple explicitly identified obligations.

## Maturity and acceptance

| Level | Definition |
|---|---|
| D0 | Conceptual: purpose and initial ideas established |
| D1 | Structured: architecture and ownership defined |
| D2 | Specified: interfaces, behaviour and invariants documented |
| D3 | Reconciled: dependencies and cross-component contracts verified |
| D4 | Implementation-ready: all applicable requirements, design decisions, tests and measurable acceptance criteria specified |
| D5 | Implementation-verified: implemented source demonstrably conforms |
| D6 | Production-validated: operational guarantees supported by representative or production evidence |

D4 is the minimum design target before full implementation. It does not certify implementation, execution, release or production readiness. No promotion from metadata, heading checks or merely proposed fixtures. Use the applicable scoped gate and evidence. A failure or unresolved blocking issue stops only the affected scope; other profile evidence cannot substitute.

### D4 implementation-readiness review checklist

Start unverified, and record each result as verified, failed, blocked, inapplicable with reason, or not yet reviewed. Do not give credit merely for existing text.

1. All responsibilities explicitly defined.
2. No duplicated ownership.
3. No contradictory requirements.
4. No unresolved blocking design decisions.
5. No arbitrary hardcoded semantic limits.
6. All applicable interfaces specified.
7. All applicable data types defined.
8. All relevant invariants documented.
9. Concurrency and isolation specified or explicitly inapplicable.
10. Deterministic behaviour defined where required.
11. Resource safety guaranteed by design for admitted assumptions.
12. Security and trust boundaries defined.
13. Relevant failure modes addressed.
14. Recovery behaviour specified.
15. Serialization contracts defined or controlling owner referenced.
16. Dependencies reconciled.
17. Requirements mapped to concrete test obligations.
18. Acceptance criteria measurable.
19. Implementation paths established.
20. Parent contracts satisfied.

## Automated validation and evidence

| Validator | Responsibility |
|---|---|
| Schema | Check parseable metadata, stable identities and applicable coverage declarations; not heading counts |
| Ownership | Flag duplicated authoritative responsibilities |
| Dependency | Detect prohibited and cyclic dependency paths, including selected target/feature/build/dev kinds |
| Reference | Detect invalid document/anchor/implementation references, preserve precise historical source |
| Traceability | Check requirement→test mappings and original source citations |
| Coverage | Detect missing owner-local implementation contracts and scope gaps; distinguish inherited/N/A |
| Consistency | Identify machine-detectable contradictory clauses and conflicting authorities; flag human review |
| Readiness | Validate actual D4 checklist evidence and blocker dispositions individually |
| Compatibility | Check breaking version/format/interface changes and affected consumers |
| Placeholder | Flag empty/generic content or unjustified N/A |
| Implementation | Check measurable source/runtime conformance; not run on design evidence alone |

Automated work MUST supplement human/architectural review. Report exact scope, source/ZIP hash, changed path and evidence identity. Distinguish NotRun, Blocked, Failed and Pass. Structural verification cannot certify semantic correctness. Changes to approved inputs trigger requalification of affected evidence. Never force a generic heading or fixed count to satisfy a validator.

## Standard use and implementation handoff

When revising existing design archives, verify exact paths and preserve original requirements/decisions/test cases, reconcile owner-local contracts against controlling parent and actual dependency direction, add specific executable acceptance obligations, and record unresolved points. Keep a separate verification register with source and result hashes, status and actual evidence. Use one canonical standard document; do not make per-crate copies of MSDS.

The ultimate objective is that a competent developer or AI coding agent can implement the component without inventing missing architecture, violating boundaries or losing features. Where design is incomplete, stop and resolve the blocking issue instead of claiming D4.

## Revision history

MSDS 1.0.0 consolidated in SamuelDB package Revision 150. Revision 151 removes the separate fixed per-file topic subset on the owner's explicit instruction: all relevant obligations and any additional specialized topics apply without a fixed minimum or maximum. Existing project governance and requirement identities are preserved. No implementation or runtime evidence is claimed.
