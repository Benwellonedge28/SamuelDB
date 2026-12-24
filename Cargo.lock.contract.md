---
document_id: "SDB-DOC-1A30D7D2A672A1AEDF65"
title: "Build contract: Cargo.lock"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 17
package_revision: 241
status: "draft"
implementation_status: "local-scoped-candidate"
component: "Cargo.lock"
contract_level: 4
design_path: "Cargo.lock.contract.md"
implementation_path: "Cargo.lock"
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "workspace authority"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1A30D7D2A672A1AEDF65-074848E0F6","REQ-1A30D7D2A672A1AEDF65-DEB313FDFD","REQ-1A30D7D2A672A1AEDF65-5D5D127903","REQ-1A30D7D2A672A1AEDF65-115803FCBB","REQ-1A30D7D2A672A1AEDF65-BF4BC8F06B","REQ-1A30D7D2A672A1AEDF65-8105E7E390","REQ-1A30D7D2A672A1AEDF65-6B83857F5C","REQ-1A30D7D2A672A1AEDF65-R153-01","REQ-1A30D7D2A672A1AEDF65-R153-02","REQ-1A30D7D2A672A1AEDF65-R161-01","REQ-1A30D7D2A672A1AEDF65-R162-01","REQ-1A30D7D2A672A1AEDF65-R177-01","REQ-1A30D7D2A672A1AEDF65-R178-01","REQ-1A30D7D2A672A1AEDF65-R179-01","REQ-1A30D7D2A672A1AEDF65-R180-01","REQ-1A30D7D2A672A1AEDF65-R181-01","REQ-1A30D7D2A672A1AEDF65-R216-01","REQ-1A30D7D2A672A1AEDF65-R219-01","REQ-1A30D7D2A672A1AEDF65-R222-01","REQ-1A30D7D2A672A1AEDF65-R223-01","REQ-1A30D7D2A672A1AEDF65-R224-01","REQ-1A30D7D2A672A1AEDF65-R241-01"]
test_ids: ["TEST-1A30D7D2A672A1AEDF65-DFAA566E25","TEST-1A30D7D2A672A1AEDF65-R153-01","TEST-1A30D7D2A672A1AEDF65-R153-02","TEST-1A30D7D2A672A1AEDF65-R161-01","TEST-1A30D7D2A672A1AEDF65-R162-01","TEST-1A30D7D2A672A1AEDF65-R177-01","TEST-1A30D7D2A672A1AEDF65-R178-01","TEST-1A30D7D2A672A1AEDF65-R179-01","TEST-1A30D7D2A672A1AEDF65-R180-01","TEST-1A30D7D2A672A1AEDF65-R181-01","TEST-1A30D7D2A672A1AEDF65-R216-01","TEST-1A30D7D2A672A1AEDF65-R219-01","TEST-1A30D7D2A672A1AEDF65-R222-01","TEST-1A30D7D2A672A1AEDF65-R223-01","TEST-1A30D7D2A672A1AEDF65-R224-01","TEST-1A30D7D2A672A1AEDF65-R241-01"]
referenced_requirement_ids: ["BLD-007"]
prior_document_sha256: "e91320b782925b68103bb01584cd6b48e9ba4bc7cde3485e44c4d8d1b123c86f"
source_revision: "Rev145"
coverage_status: "U1-F qualification review record only; no activation"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0b9bfada5be45bd349a401f9a1c746bdb4b5311cd36f4252fe72c251079007bf"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-1A30D7D2A672A1AEDF65-074848E0F6","REQ-1A30D7D2A672A1AEDF65-DEB313FDFD"],"requirements":["REQ-1A30D7D2A672A1AEDF65-5D5D127903","REQ-1A30D7D2A672A1AEDF65-115803FCBB"],"dependency":["REQ-1A30D7D2A672A1AEDF65-074848E0F6","REQ-1A30D7D2A672A1AEDF65-DEB313FDFD"],"failure":["REQ-1A30D7D2A672A1AEDF65-8105E7E390","REQ-1A30D7D2A672A1AEDF65-6B83857F5C"],"verification":["TEST-1A30D7D2A672A1AEDF65-DFAA566E25"]}}
paired_requirement_tests: [{"requirement":"REQ-1A30D7D2A672A1AEDF65-R153-01","test":"TEST-1A30D7D2A672A1AEDF65-R153-01","status":"NotRun"},{"requirement":"REQ-1A30D7D2A672A1AEDF65-R153-02","test":"TEST-1A30D7D2A672A1AEDF65-R153-02","status":"NotRun"},{"requirement":"REQ-1A30D7D2A672A1AEDF65-R161-01","test":"TEST-1A30D7D2A672A1AEDF65-R161-01","status":"NotRun"},{"requirement":"REQ-1A30D7D2A672A1AEDF65-R162-01","test":"TEST-1A30D7D2A672A1AEDF65-R162-01","status":"NotRun"},{"requirement":"REQ-1A30D7D2A672A1AEDF65-R177-01","test":"TEST-1A30D7D2A672A1AEDF65-R177-01","status":"NotRun"},{"requirement":"REQ-1A30D7D2A672A1AEDF65-R178-01","test":"TEST-1A30D7D2A672A1AEDF65-R178-01","status":"NotRun"},{"requirement":"REQ-1A30D7D2A672A1AEDF65-R179-01","test":"TEST-1A30D7D2A672A1AEDF65-R179-01","status":"NotRun"},{"requirement":"REQ-1A30D7D2A672A1AEDF65-R180-01","test":"TEST-1A30D7D2A672A1AEDF65-R180-01","status":"NotRun"},{"requirement":"REQ-1A30D7D2A672A1AEDF65-R181-01","test":"TEST-1A30D7D2A672A1AEDF65-R181-01","status":"NotRun"},{"requirement":"REQ-1A30D7D2A672A1AEDF65-R216-01","test":"TEST-1A30D7D2A672A1AEDF65-R216-01","status":"NotRun"},{"requirement":"REQ-1A30D7D2A672A1AEDF65-R219-01","test":"TEST-1A30D7D2A672A1AEDF65-R219-01","status":"NotRun"},{"requirement":"REQ-1A30D7D2A672A1AEDF65-R222-01","test":"TEST-1A30D7D2A672A1AEDF65-R222-01","status":"NotRun"},{"requirement":"REQ-1A30D7D2A672A1AEDF65-R223-01","test":"TEST-1A30D7D2A672A1AEDF65-R223-01","status":"NotRun"},{"requirement":"REQ-1A30D7D2A672A1AEDF65-R224-01","test":"TEST-1A30D7D2A672A1AEDF65-R224-01","status":"NotRun"},{"requirement":"REQ-1A30D7D2A672A1AEDF65-R241-01","test":"TEST-1A30D7D2A672A1AEDF65-R241-01","status":"NotRun"}]
---

# Ownership

This file owns the future root Cargo.lock evidence contract, for exact resolved source identities, checksums, versions and dependency associations produced by the qualified resolver from admitted manifests.

# Does not own

This file does not own manifest dependencies, external registry trust, toolchain selection, semver compatibility, release approval or canonical database encoding.

# Invariants

- Commit an independently reviewed lock for every selected workspace build basis; no auto-updating lock during verification.
- A changed source identity with unchanged display name/version is a different dependency.
- Record lock digest separately from resolved host/target units, including selected features. Lock membership is not proof of compiled closure.

# Integration

```text
reviewed manifests and pinned resolver
   ↓
Cargo.lock
   ↓
locked build and independent provenance verification
```

[Build closure BLD-007/008](docs/ci-cd/BUILD.md) is controlling.

# Scalability

No semantic limit is imposed on resolved dependency count; resource budget limits actual resolution and provenance review. Incomplete lock evidence cannot qualify a truncated graph.

# Determinism

Do not regenerate under ambient configuration in verification. For a frozen resolver/source/manifest tuple, compare exact lock bytes and source/checksum identity; distinguish independent resolution from prior cached results.

# Resource safety

Review provenance and effective Safe Rust closure per actual selected unit. Never insert credentials or nonreproducible local paths into a public lock. Quarantine failed or unreviewed package sources.

# Errors

Missing checksum where required, changed source, unapproved patch, unlocked mutation, or unreachable required provenance blocks the affected build; a successful previous run is not transferable.

# Serialization

Use Cargo-generated lock syntax for the pinned toolchain; no manual edits pretending to be resolver evidence. Record exact byte SHA-256 and independently normalized unit graph; never treat lock bytes as a runtime data format.

# Testing

**Proposed, NotRun:** LOCK-01: compare unchanged lock bytes before and after locked verification. LOCK-02: change dependency source while preserving version; refuse reuse of old evidence. LOCK-03: selected optional package has valid lock entry but unreviewed host macro; block qualification. LOCK-04: absent lock blocks reproducible release.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L1: Ownership | Review section |
| Does not own | L5: Does not own | Review section |
| Requirements | L9: Invariants | Review section |
| Invariants | L9: Invariants | Review section |
| Dependencies | L3: literal candidate | Review context |
| Data model | L13: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L15: Integration | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L27: Scalability | Review section |
| Determinism | L31: Determinism | Review section |
| Resource safety | L35: Resource safety | Review section |
| Security | L37: literal candidate | Review context |
| Errors | L39: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L43: Serialization | Review section |
| Compatibility | L7: literal candidate | Review context |
| Observability | L3: literal candidate | Review context |
| Testing | L47: Testing | Review section |
| Acceptance criteria | L29: literal candidate | Review context |
| Traceability | L35: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1A30D7D2A672A1AEDF65-074848E0F6 | 1 | requirement_group |
| REQ-1A30D7D2A672A1AEDF65-DEB313FDFD | 5 | requirement_group |
| REQ-1A30D7D2A672A1AEDF65-5D5D127903 | 9 | requirement_group |
| REQ-1A30D7D2A672A1AEDF65-115803FCBB | 15 | requirement_group |
| REQ-1A30D7D2A672A1AEDF65-BF4BC8F06B | 35 | requirement_group |
| REQ-1A30D7D2A672A1AEDF65-8105E7E390 | 39 | requirement_group |
| REQ-1A30D7D2A672A1AEDF65-6B83857F5C | 43 | requirement_group |
| TEST-1A30D7D2A672A1AEDF65-DFAA566E25 | 47 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–5, Ownership; L4: This file owns the future root Cargo.lock evidence contract, for exact resolved source identities, checksums, versions and dependency associations produced by the qualified resolver from admitted manifests.; existing IDs REQ-1A30D7D2A672A1AEDF65-074848E0F6, REQ-1A30D7D2A672A1AEDF65-DEB313FDFD | Review applicability and completeness |
| Required behaviour | L10–15, Invariants; L12: - Commit an independently reviewed lock for every selected workspace build basis; no auto-updating lock during verification.; existing IDs REQ-1A30D7D2A672A1AEDF65-5D5D127903, REQ-1A30D7D2A672A1AEDF65-115803FCBB | Review applicability and completeness |
| Ownership/dependency | L2–5, Ownership; L4: This file owns the future root Cargo.lock evidence contract, for exact resolved source identities, checksums, versions and dependency associations produced by the qualified resolver from admitted manifests.; existing IDs REQ-1A30D7D2A672A1AEDF65-074848E0F6, REQ-1A30D7D2A672A1AEDF65-DEB313FDFD | Review applicability and completeness |
| Failure/recovery | L40–43, Errors; L42: Missing checksum where required, changed source, unapproved patch, unlocked mutation, or unreachable required provenance blocks the affected build; a successful previous run is not transferable.; existing IDs REQ-1A30D7D2A672A1AEDF65-8105E7E390, REQ-1A30D7D2A672A1AEDF65-6B83857F5C | Review applicability and completeness |
| Acceptance evidence | L48–52, Testing; L50: **Proposed, NotRun:** LOCK-01: compare unchanged lock bytes before and after locked verification. LOCK-02: change dependency source while preserving version; refuse reuse of old evidence. LOCK-03: selected optional package has valid lock entry but unreviewed host macro; block qualification. LOCK-04: absent lock blocks reproducible release.; existing IDs TEST-1A30D7D2A672A1AEDF65-DFAA566E25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1A30D7D2A672A1AEDF65-5D5D127903, REQ-1A30D7D2A672A1AEDF65-115803FCBB and existing verification identifiers TEST-1A30D7D2A672A1AEDF65-DFAA566E25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Future root lock-file qualification consumes reviewed manifests and exact selected resolver inputs; produces pinned version/source/checksum identity and recorded evidence, not source approval or runtime capability.

Controlling and related design paths: [Cargo.toml.contract.md](Cargo.toml.contract.md) · [BUILD.md](docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](docs/implementation/327-r048-workspace-activation-and-authority.md).

### Normative behaviour and paired acceptance

**REQ-1A30D7D2A672A1AEDF65-R153-01.** MUST verify exact locked bytes and resolved package source identity for each selected target/feature graph; package name/version alone does not define identity. A changed source or registry checksum must trigger affected requalification, not acceptance of cached evidence.

**TEST-1A30D7D2A672A1AEDF65-R153-01 (NotRun; verifies REQ-1A30D7D2A672A1AEDF65-R153-01).** Freeze build basis B with package X version V source S1. Replace source with S2 at same V, or change checksum without version. Locked verification detects drift and blocks affected closure; preserve original B evidence, no automatic lock mutation in verification.

**REQ-1A30D7D2A672A1AEDF65-R153-02.** MUST include actual selected host/build/dev/generated and linked units in provenance and P-SAFE review. Lock membership alone does not show use or dependency safety. Independently retained graph evidence distinguishes optional package not selected from actual unsafe closure.

**TEST-1A30D7D2A672A1AEDF65-R153-02 (NotRun; verifies REQ-1A30D7D2A672A1AEDF65-R153-02).** Lock includes optional host macro M but minimal build does not use M. Optional profile selects M; missing provenance or unsafe linkage blocks it, not unselected minimal build if other inputs unchanged. Verify no unexpected lock byte changes and no release or runtime readiness from lock integrity.

### Applicability and remaining decisions

No package source fetching, network secret serialization, manifest authority or runtime outcome in lock design.

**Open before D4:** Reviewed resolver/toolchain and actual lock generation, independent provenance and build proof NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

### Exact reviewed structural SHA-256 source candidate
For d1c-id1 only, select the published package compute-sha256 version =0.0.4, default features disabled, no extra activated feature, exactly one external normal edge from encoding, not from host, composition, WAL or storage-native. No external edge for G1-V. Source is pinned by the [registry sparse index](https://index.crates.io/co/mp/compute-sha256) and [exact crate archive](https://static.crates.io/crates/compute-sha256/compute-sha256-0.0.4.crate): SHA-256 b61a6ec7f387e73e3960874e627d5fdd75ad60427c3216a6d044bab717751775; matches registry record, unyanked when checked. Registry metadata lists no dependencies, rust-version 1.97. Full downloaded archive inspected as inert data: seven regular files only, single 344-line Rust library source, no build.rs or generated/macro/native link inputs, Cargo normalized manifest disables autodiscovery/build and has no dependency sections, source root forbids unsafe code; no unsafe blocks, external C functions or native links located. Exact source hash 446995ba54951c1d9f12f22dc7cd675b8fb148fd97af74cd62abe57b43c1a02a; normalized package manifest hash 866dba1b93fbc252f3ebdfa60858855f642f7b9dd207ab4cb744b6f3d0457ad2; VCS provenance label baab4d82c432a5179ff78b427d65111e989d6d70 (package metadata, not independently verified upstream commit). Declared license Unlicense/public-domain notice in manifest and source; separate LICENSE file is not present in this package. Keep notices and exact provenance with any future approved vendored copy; no actual license/compliance certification. This is selected static design input only, not an installed dependency or resolved compiler graph. Actual independent P-SAFE and locked build/target proof remain NotRun.

The prospective Cargo lock entry must name version 0.0.4, crates.io source identity and exact registry archive checksum above. The package-published Cargo.lock is not the workspace lock and cannot prove actual selected graph. Expected selected external closure has one package and no dependency edges; verify real Cargo lock and resolved normal/dev/build units separately.

Verified published release manifest SHA-256 03569b1886ceb5c05276b50c8431ab111de944cd6140fe1fa7d821dd8e0f29cf (matched its published checksum, no binary downloaded). x86_64 target component expected XZ archive hashes for independent future verification:

- rustc: 1.97.1 (8bab26f4f 2026-07-14); 9819d0a32d56bd339585319c80260e332779f5541fd66838ab7e016d6c814819
- cargo: 0.98.0 (c980f4866 2026-06-30); e1be5f5ff7f7f80ca506fb65770b759edbdc6d303781ed71c5de8ec8a8394779
- rust-std: 1.97.1 (8bab26f4f 2026-07-14); 1c1e704ae80126b7de34f72ea2825f7fd01736dec20732faed47374b95282fba
- rust: 1.97.1 (8bab26f4f 2026-07-14); 88f28fa9af20594179f85d6df67078dfd6fa93e2f6da5e1e9b0ac4997988ca4f

Controlling design references: [Cargo.toml.contract.md](Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-encoding/Cargo.toml.contract.md).

**REQ-1A30D7D2A672A1AEDF65-R161-01.** The actual ID1 lock MUST preserve exact reviewed package checksum and source identity rather than merely matching version, and any changed target or external graph forces requalification.

**TEST-1A30D7D2A672A1AEDF65-R161-01 (NotRun; verifies REQ-1A30D7D2A672A1AEDF65-R161-01).** NotRun: generate a future selected workspace lock with pinned root and compare to recorded expectations. Same package name/version from a changed source or checksum or unexpected dependency fails before build; no silent refresh.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

For archive-id1 independently record the exact resolved lock digest and selected host/target units with the previously chosen encoding-only compute-sha256 artifact version/checksum (same source as R161). No new dependency is authorized. A lock containing the same package does not prove selected feature roles or isolated archive host/test set. Preserve G1-V zero external and earlier D1C-ID1 cell. Actual lock and Cargo/build NotRun.

Controlling design references: [Cargo.toml.contract.md](Cargo.toml.contract.md) · [Cargo.toml.contract.md](examples/backup_restore/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-encoding/Cargo.toml.contract.md).

**REQ-1A30D7D2A672A1AEDF65-R162-01.** MUST compare the exact archive selected units and external source identity independently of lock membership.

**TEST-1A30D7D2A672A1AEDF65-R162-01 (NotRun; verifies REQ-1A30D7D2A672A1AEDF65-R162-01).** Proposed NotRun: present identical lock digest with extra AP1 unit or changed SHA source checksum; reject the altered archive qualification.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 177 — Offline U1-F build qualification and digest evidence

Future qualification may pin a reviewed lock and resolved host/target units in an isolated candidate. Do not modify the active lock or assume the previous candidate lock authorizes a new toolchain, build profile, feature union, dependency kind or provider. Record exact source identities and verify offline closure separately from content function and actual selected unit trace.

Controlling design references: [Cargo.toml.contract.md](apps/samueldb-archive-verify/Cargo.toml.contract.md) · [327-r048-workspace-activation-and-authority.md](docs/implementation/327-r048-workspace-activation-and-authority.md) · [safe_rust_gate.contract.md](crates/samueldb-testkit/src/safe_rust_gate.contract.md).

**REQ-1A30D7D2A672A1AEDF65-R177-01.** The U1-F lock/graph review MUST invalidate a prior qualifying evidence link when the actual resolved digest or other selected dependency closure changes.

**TEST-1A30D7D2A672A1AEDF65-R177-01 (NotRun; verifies REQ-1A30D7D2A672A1AEDF65-R177-01).** Keep the declared dependency list unchanged but change the source identity of a transitive selected unit. Require new graph evidence and preserve prior historical result only.


## Revision 178 — Published SHA-256 provider source screening

Rev178 rechecked registry archives as inert sources only. A verified package checksum does not prove lock resolution, approved dependency kind, target unit or absence of enabled defaults. The prior compute-sha256 record for the native cell is independent. Carry artifact SHA-256, normalized manifest and source IDs plus authorizing U1-F tuple into a future lock review; no active lock or vendoring action.

Controlling design references: [Cargo.toml.contract.md](apps/samueldb-archive-verify/Cargo.toml.contract.md) · [327-r048-workspace-activation-and-authority.md](docs/implementation/327-r048-workspace-activation-and-authority.md) · [safe_rust_gate.contract.md](crates/samueldb-testkit/src/safe_rust_gate.contract.md).

**REQ-1A30D7D2A672A1AEDF65-R178-01.** The U1-F lock owner MUST NOT reuse the native-cell lock entry as an authorization or add a package as part of static provider screening.

**TEST-1A30D7D2A672A1AEDF65-R178-01 (NotRun; verifies REQ-1A30D7D2A672A1AEDF65-R178-01).** Supply the exact native source lock pin but request a verifier root and feature union. Refuse until a separate approved U1-F plan and selected graph evidence exist.


## Revision 179 — Approved design-only U1-F SHA-256 dependency

Register the existing published source checksum as a U1-F design input, not a lock edit or installed dependency. Same exact bytes in an earlier cell’s design have no bearing on activation of this distinct root, feature set or toolchain. Future lock evidence must separately reflect the approved normal kind, default-off scope, source identity and actual selected build graph; keep current lock pins byte-exact.

Controlling design references: [Cargo.toml.contract.md](apps/samueldb-archive-verify/Cargo.toml.contract.md) · [327-r048-workspace-activation-and-authority.md](docs/implementation/327-r048-workspace-activation-and-authority.md) · [safe_rust_gate.contract.md](crates/samueldb-testkit/src/safe_rust_gate.contract.md).

**REQ-1A30D7D2A672A1AEDF65-R179-01.** The lock owner MUST keep active and historical lock artifacts unchanged by a design-only U1-F edge decision.

**TEST-1A30D7D2A672A1AEDF65-R179-01 (NotRun; verifies REQ-1A30D7D2A672A1AEDF65-R179-01).** An owner-approved design record exists alone, with no signed-off build tuple or lock action. The active lock graph remains unchanged and execution evidence stays NotRun.


## Revision 180 — Proposed native offline fixture build tuple

The proposed U1-F graph supports a future independently resolved isolated lock review. Do not author a lock as if resolved or use a cached lock from a different feature tuple. Capture source replacement, exact package IDs/registry checksum and byte identity, separate actual unit graphs and ensure isolated no-write baseline comparison. Pin digest package from Rev180, native lock remains separate.

Controlling design references: [Cargo.toml.contract.md](apps/samueldb-archive-verify/Cargo.toml.contract.md) · [Cargo.toml.contract.md](Cargo.toml.contract.md) · [327-r048-workspace-activation-and-authority.md](docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](docs/ci-cd/BUILD.md).

**REQ-1A30D7D2A672A1AEDF65-R180-01.** U1-F lock review MUST reject version/source drift and require separately observed graph and exact lock bytes before offline build evidence.

**TEST-1A30D7D2A672A1AEDF65-R180-01 (NotRun; verifies REQ-1A30D7D2A672A1AEDF65-R180-01).** Present unchanged dependency names but a different registry archive hash or a lock from D1C-ID1. Neither qualifies the proposed U1-F tuple.


## Revision 181 — Offline verifier qualification review checklist

Qualification record B records expected versus actual lock and registry source identity independently. A stale lock modified by another target attempt is not proof of the proposed graph even if version names agree. Evidence inspection is read-only; unavailable or unmatched lock identity cannot be repaired by regenerating the active lock under this design.

Controlling design references: [Cargo.toml.contract.md](apps/samueldb-archive-verify/Cargo.toml.contract.md) · [327-r048-workspace-activation-and-authority.md](docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](docs/ci-cd/BUILD.md).

**REQ-1A30D7D2A672A1AEDF65-R181-01.** Lock evidence MUST bind exact actual bytes and locked source identity to the reviewed tuple, and must not overwrite an earlier approved baseline on a mismatch.

**TEST-1A30D7D2A672A1AEDF65-R181-01 (NotRun; verifies REQ-1A30D7D2A672A1AEDF65-R181-01).** QA-02: package name and release agree but registry source hash differs. Preserve baseline and block subsequent test interpretation.

## Revision 216 — approved static Q0 binding and exact graph

Regenerate offline using pinned Cargo 1.97.1. The lock adds only the first-party Query package and the host optional Query edge; Query lists exactly Catalog, Error, Model, Numeric, Resource, Security, Transaction and Types. All packages remain workspace-local and no external source, checksum, build or proc-macro dependency is allowed. Lock membership is not runtime activation or a CI admission.

**REQ-1A30D7D2A672A1AEDF65-R216-01.** The exact approved Q0 cell MUST preserve the earlier baseline and default-off closure; only the named new library and existing host opt-in edge become eligible.

**TEST-1A30D7D2A672A1AEDF65-R216-01 (NotRun; verifies REQ-1A30D7D2A672A1AEDF65-R216-01).** Compare locked metadata and actual builds for default-off, ordinary G1-V and explicit Q0; prove exact direct edges, features, source roles and host test paths. Reject an unapproved edge or normal Testkit dependency. Local selected evidence is independently recorded, not a hosted qualification.


## Revision 219 — Owner-approved SDL0 integration

**REQ-1A30D7D2A672A1AEDF65-R219-01.** The exact locked native graph adds only the previously approved neutral API and SDL package identities, Query optional neutral edge and host optional SDL edge, all workspace-local. No external source/checksum or code admission to protected D0.

**TEST-1A30D7D2A672A1AEDF65-R219-01 (NotRun; verifies REQ-1A30D7D2A672A1AEDF65-R219-01).** Recreate lock offline with exact pinned Cargo and compare bytes; inspect the resolved profile graphs and reject unexpected edges.

Existing broad maturity and historical evidence remain unchanged.


## Rev222 — independently selected durable prerequisites

**REQ-1A30D7D2A672A1AEDF65-R222-01.** Regenerate the lock using the pinned native Cargo 1.97.1 offline. The only new package identities are the exact three existing planned default-off workspace members; no external registry/git dependency or dependency version change. Preserve all former package/dependency tuples. No hosted admission change.

**TEST-1A30D7D2A672A1AEDF65-R222-01 (NotRun in the design; verifies REQ-1A30D7D2A672A1AEDF65-R222-01).** Compare parsed old and new lock package records; verify exactly the three internal entries and no altered prior records, source or checksum. Run locked offline selected tests. Actual local evidence is in the separate verification register. No hosted/operational profile is qualified.


## Rev223 — pinned dependency approved for local D1C testing only

**REQ-1A30D7D2A672A1AEDF65-R223-01.** Exact sole added external package compute-sha256 =0.0.4, default features disabled, no extra features, normal optional edge exclusively from Encoding d1c-id1. Verified registry archive SHA-256 b61a6ec7f387e73e3960874e627d5fdd75ad60427c3216a6d044bab717751775. No other package/dependency record changes apart from Encoding direct lock entry. No activation in G1-V, CV1-map, protected mode, AP1, production, hosted CI, or deployment. Owner approved exact local D1C testing on 2026-12-23.

**TEST-1A30D7D2A672A1AEDF65-R223-01 (NotRun in documentary design; verifies REQ-1A30D7D2A672A1AEDF65-R223-01).** Independently compare lock package records, registry archive/source and actual selected compiler features; check 16 golden raw hashes, request digest and known SHA-256 vectors, strict Safe Rust closure; reject any external package, feature, or selected graph drift. Actual local evidence separate.


## Rev224 — D1C WAL and native recovery prerequisites

**REQ-1A30D7D2A672A1AEDF65-R224-01.** Offline lock regeneration adds only planned internal Checkpoint record and new R160 internal optional edges in WAL, Recovery, Transaction and StorageNative. Existing approved compute-sha256 0.0.4 exact checksum and all other lock records unchanged. No hosted CI admission change.

**TEST-1A30D7D2A672A1AEDF65-R224-01 (NotRun in design; verifies REQ-1A30D7D2A672A1AEDF65-R224-01).** Compare parsed lock before/after, exact package/dependency differences only; no changed version/source/external package. Selected locked offline tests. Actual local verification separate; full production durability remains unqualified.


## Revision 235 — Consolidated local workspace integration

Offline regenerate the single consolidated root lock from exact local candidate manifests. Every prior package remains; the external package records are exactly unchanged (compute-sha256=0.0.4 and original checksum). Only selected internal package membership/dependency records are reconciled. No hidden dependency resolution or hosted approval. Internal additions: samueldb-adaptive, samueldb-admin, samueldb-archive-format, samueldb-backup, samueldb-cdc, samueldb-cli, samueldb-client, samueldb-cluster, samueldb-composition, samueldb-config, samueldb-distributed, samueldb-example-arbitrary-precision, samueldb-extension-api, samueldb-governance, samueldb-index-api, samueldb-index-btree, samueldb-index-hash, samueldb-index-inverted, samueldb-index-spatial, samueldb-index-vector, samueldb-ingestion, samueldb-migration, samueldb-observability, samueldb-protocol, samueldb-replication, samueldb-server, samueldb-storage-btree, samueldb-storage-columnar, samueldb-storage-lsm, samueldb-stream, samueldb-sync.

This is explicit default-off local implementation candidate admission only; no hosted CI qualification, release, deployment, public provider or encryption activation. Actual execution and graph evidence are separately recorded.


## Revision 236 — Integrated local selected workspace

Local offline lock reconciliation adds internal package entries only for the actual new workspace members; no new external package or pin. Existing compute-sha256 0.0.4 artifact identity remains unchanged; narrow structural digest use in the separate P1R1 fixture is not encryption or authority. This candidate lock remains unadmitted by the trusted D0 policy; local evidence does not satisfy hosted CI admission.


## Revision 237 — Integrated local workspace and approved fixture graphs

Offline lock reconciliation preserves the single exact approved external compute-sha256 0.0.4 version and SHA checksum; changes are internal workspace memberships and owner-approved optional fixture/host direct edges. No new external package, encryption or hosted D0/CI-1 admission. Trusted D0 intentionally remains blocked on unadmitted Cargo.lock.


## Revision 238 — Proposed isolated durable reference and verification candidate

Proposed isolated fixture-only candidate pending owner scope decision; offline lock internal owner graphs and one new local verification-only example package only. Sole pinned compute-sha256 0.0.4 source/checksum unchanged, no new external dependency. D0 candidate remains blocked on unadmitted implementation/control file Cargo.lock; no remote change.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.


## Revision 241 — Private historical typed point projection candidate

**REQ-1A30D7D2A672A1AEDF65-R241-01.** Approved existing optional Query→StorageApi internal direct edge for exact mode3 test-only projection feature; regenerate pinned lock offline so only existing samueldb-query package gains samueldb-storage-api; no external additions/version changes or Core direct edge. Separate old graph and selected graph verification. This lock amendment does not activate a deployed profile.

**TEST-1A30D7D2A672A1AEDF65-R241-01 (NotRun; verifies REQ-1A30D7D2A672A1AEDF65-R241-01).** Exact selected native isolated graph, independent typed value oracles, refusal and measured original lineage/candidate settlement. Local actual evidence separately registered; ordinary G1V BASE and default-off regressions. No historical execution/publication/production qualification.

### Rev241 owner decision and restored local candidate

On 23 December 2026 the owner approved isolated historical query candidate and internal edges. Only the necessary optional Query-to-StorageAPI internal edge is introduced; no direct Core dependency or external package. The lock has exactly a single existing StorageAPI name added to Query. No production authorization, public result release, writable recovery, deployment, hosted CI or encryption activated. Earlier proposed-edge statements remain historical and are superseded only for the test-private local projection scope. Restored from the exact Rev240 baseline after interrupted working-disk reset, independently reverified before handoff.
