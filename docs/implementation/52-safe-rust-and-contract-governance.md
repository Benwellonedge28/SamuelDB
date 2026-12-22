---
document_id: "SDB-DOC-33A985F8DC9859455246"
title: "P-SAFE: Safe Rust only and per-source contract gate"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 163
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/52-safe-rust-and-contract-governance"
contract_level: 3
design_path: "docs/implementation/52-safe-rust-and-contract-governance.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-33A985F8DC9859455246-R163-01"]
test_ids: ["TEST-33A985F8DC9859455246-R163-01"]
referenced_requirement_ids: []
prior_document_sha256: "c5dfce470f0f36f8369ecc23d5272e39938466b8363ebbc8db0762e01f7849d6"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6266ddd65ec3cb95d2e5d7f3bd05d2b47fc9ba5cac21c6913216b4d293377108"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-33A985F8DC9859455246-R163-01","test":"TEST-33A985F8DC9859455246-R163-01","status":"NotRun"}]
---

# P-SAFE: Safe Rust only and per-source contract gate

**Revision 088:** [Handoff completion criteria](419-r088-complete-file-implementation-handoff.md#implementation-completion-is-a-different-gate) distinguish specified file design from target/profile qualification.

**Revision 085:** [Handoff build gates](416-r085-first-implementation-handoff.md#build-sequence-and-exit-conditions) require evidence on each exact dependency and target closure.

**Revision 050:** [Scoped design refinement](343-r050-file-contract-readiness-gate.md); this takes precedence for its named first profiles only.
**Revision 009 normative design rule.** Supersedes every earlier allowance for an unsafe island, native shim, in-process foreign-function interface, unsafe adapter or provider exception. It applies to tests, fuzz targets, benchmarks, examples, binaries, tools, generated Rust and optional/target-specific modules. This design does not authorize implementation or repository changes.

## No unsafe code or exemption
- Require crate-root **forbid unsafe_code** on every SamuelDB crate target and workspace-level forbid as an inheritable lint. Cover tests, feature permutations, build scripts, proc macros and generated source in the actual resolved inventory. Forbid is the floor, not an overridable deny. See [Rust lint levels](https://doc.rust-lang.org/rustc/lints/levels.html) and [Cargo lints](https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section).
- No unsafe blocks/functions/traits/impls, unsafe attributes, inline assembly, unchecked memory operations, raw-pointer dereferences, manual thread-safety assertions, dynamic native loading or native C ABI shims. A safe-looking wrapper over a forbidden boundary is still forbidden. Use owned/borrowed safe buffers, checked arithmetic and indexing, safe platform I/O, bounded resources and typed handles. [Rust external blocks](https://doc.rust-lang.org/reference/items/external-blocks.html) describe the separate native boundary.
- Check resolved/locked versions and enabled target/feature graph for normal, dev, build and macro sources plus generated Rust/output inputs. A qualified profile cannot add unsafe Rust or third-party native FFI/objects in its project dependency closure. Safe-looking third-party public APIs alone are not enough. If unknown, unavailable or incompatible, block the profile or leave the capability disabled. No bespoke cryptography, fake entropy or fake durability as a workaround.
- The pinned Rust compiler/toolchain and standard library, OS and hardware used through safe standard APIs are the explicit trusted platform boundary. Their internals are outside SamuelDB authored/project-dependency attestation and are not claimed to contain no unsafe implementation. An explicitly approved external service via a documented safe wire interface runs out of process and receives only authorized scope; it is not an in-process native shim. Never claim zero unsafe machine code or that these policies prove security.

## Governing dispositions
| Older candidate | Safe Rust replacement |
|---|---|
| In-process C ABI, native FFI or linked unsafe OS/crypto shim | No in-process export/import or raw pointer bridge. C compatibility through W1/REST from a separate consumer; hold any unsupported profile disabled. |
| Writable mmap, persistent memory, GPU/accelerator, custom allocator | Safe qualified provider or separately approved out-of-process boundary only. Use checked standard I/O/reference CPU by default. Disable if a compliant provider cannot meet required semantics. |
| TLS/cryptography through unsafe or native candidates | Require compliant reviewed dependency closure; protected profiles fail unavailable without one. No plaintext or toy fallbacks for protected data. |
| Macro or build-time code that introduces native glue | Review expanded Rust, generated output and resolved graph. No “generated” exception. Build systems do not provide a bypass via native linker inputs. |
| C/Python/JS/TS/Java/Go bindings | Define compatibility as public protocol and separately scoped out-of-process clients. No foreign-language SDK generator silently puts native bridges inside the engine. |

## One Rust file, one sibling contract
For every planned or tracked source path ending in .rs, replace its suffix with .contract.md at the same path. Applies to lib, main, module entry points, public/private modules, build.rs, intentional generated/check-in Rust, examples, tests, fuzzers and crate tools. Future Rust files must have a companion in the same change; renames/removals update both and the inventory together. Temporary untracked compiler files are not planned repository paths, but generated Rust used in a build still passes Safe Rust checks. No folder-level placeholder substitutes for a source companion. Each contract states owned interfaces, responsibilities, behavior, invariants, errors and test obligations with controlling references.
 
## Future CI gate and coverage
1. Compare declared planned sources to companions for the design package. On implementation PRs additionally compare exact tracked/build source paths, including generated committed sources. Reject missing, orphan, duplicate/symlink/path-escape/historical case mismatches. No unknown source silently admitted.
2. Verify forbid coverage and compile every declared supported target/profile/feature combination and all target kinds. Review dependency source/provenance, macro expansions/generated source and linkage evidence. Compiler lints and source scans are complementary, not complete by themselves. Use [workspace lint definitions](https://doc.rust-lang.org/cargo/reference/workspaces.html#the-lints-table) with checked inheritance. Record toolchain, lock, enabled graph and exclusions; explicit skip/unreviewed is not pass.
3. Negative fixtures: prohibited source/expansion/attribute, unsanctioned native linker route, unreviewed transitive feature, orphan/missing contract and undeclared generated source. Record exact error/profile and block release. Actual runtime/type/crash/security qualification remains separate.
 
## Baseline and scope
Pinned main at 7f3fa81720bb4f64adade9c1f4fef7de55958b6e has no Rust sources. Revision 009 pairs 488 pinned blueprint Rust paths, 40 paths from Revision 005–007 overlays, and three explicit additions (archive verifier entry and two future verification modules). The 531 are planned paths, not implementation. All required helpers added in future need their own pair. This packet does not actually compile a Safe Rust engine or attest any production dependencies; it sets the enforceable design target.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L33: Baseline and scope | Review section |
| Ownership | L34: literal candidate | Review context |
| Does not own | L13: literal candidate | Review context |
| Requirements | L26: literal candidate | Review context |
| Invariants | L14: literal candidate | Review context |
| Dependencies | L13: literal candidate | Review context |
| Data model | L12: literal candidate | Review context |
| Interfaces | L13: literal candidate | Review context |
| Behaviour | L29: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L30: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L1: P-SAFE: Safe Rust only and per-source contract gate | Review section |
| Errors | L29: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L14: literal candidate | Review context |
| Compatibility | L13: literal candidate | Review context |
| Observability | L30: literal candidate | Review context |
| Testing | L26: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: P-SAFE: Safe Rust only and per-source contract gate | Review section |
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
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Static dependency screening for P1R1, 2026-12-21, not installation or execution. Public registry sparse-index checksums matched downloaded published archives, inspected as inert source. Candidate normal dependency paths:
- chacha20poly1305 0.10.1 SHA-256 10cd79432192d1c0f4e1a0fef9527696cc039165d729fb41b3f4f4f354c2dc35 → chacha20 ^0.9 with zeroize, poly1305 ^0.8. chacha20 0.9.1 SHA c3613f74bd2eac03dad61bd53dbe620703d4371614fe0bc3b9f04dd36fe4e818, src/lib.rs SHA 4112893bb7a5eb6cdb269200c816befaeadecf7e932ab2612c0941b7f7d7c6c3, lines 255–274 default x86 branches include unsafe; poly1305 0.8.0 SHA 8159bd90725d2df49889a078b54f4f79e87f1f8a8444194cdca81d38f5393abf, src/backend/autodetect.rs SHA 7c1f9bbe82f27f506f1995ba1e2c12f6eb766e075ea71ebc203e6a57a8b0df57, lines 48–63 use unsafe.
- chacha20poly1305 0.11.0 SHA 9b89e1c441e926b9c82a8d023f6e1b7ae0adcfaa7d621814e4d60789bac751cb → chacha20 ^0.10 (xchacha, default features false), poly1305 ^0.9 (defaults true). chacha20 0.10.2 SHA 65c35e4b699c7e15ccbe7ee35c005e4fc0a278d22238a2857e6ce2dadeda1b06, src/lib.rs SHA b539477230a58abfa2e2ab8dd62c017ffc84f3a7680971c5496973185c543c20 lines 244–291 x86 dispatch uses unsafe; 0.10.0 and 0.10.1 are marked yanked in the observed index. poly1305 0.9.0 SHA a00baa632505d05512f48a963e16051c54fda9a95cc9acea1a4e3c90991c4a2e, src/backend/autodetect.rs SHA 5aeddb468a53fcf509904c25ae82b93f003aa2acf4c72f607fdd31809e941c12 lines 48–60 use unsafe.
- Primary references: https://docs.rs/crate/chacha20poly1305/0.10.1/source/Cargo.toml and https://docs.rs/crate/chacha20poly1305/0.11.0/source/Cargo.toml ; exact sources from https://static.crates.io/crates/ and sparse index https://index.crates.io/ . RFC 8439 §2.8 and §4 (https://www.rfc-editor.org/rfc/rfc8439.html) remain algorithm/interoperability guidance, not dependency qualification. NIST SP 800-57 Pt 1 Rev5 (https://csrc.nist.gov/pubs/sp/800/57/pt1/r5/final) is custody lifecycle guidance, not a certification.
The ordinary x86_64 dispatch of these exact examined candidates is disallowed; forcing a software cfg alone does not prove closed selected normal/dev/build/macro/generated/target graph (including cpufeatures target dependencies, memory clearing and entropy). No conclusion about every possible version, every target or other provider; no candidate selected. The unrelated structural-only compute-sha256 pin cannot authenticate or encrypt. Avoid home-grown cipher/authentication/entropy or an unsafe wrapper. Candidate source hashes are documentary rejection evidence; neither build nor known-answer runtime tests executed.

Controlling design references: [09-security-and-crypto-profile.md](09-security-and-crypto-profile.md) · [168-p1r1-protected-object-format.md](168-p1r1-protected-object-format.md) · [54-safe-rust-policy-reconciliation.md](54-safe-rust-policy-reconciliation.md).

**REQ-33A985F8DC9859455246-R163-01.** Any proposed protected x86_64 cell MUST fail admission on the observed unsafe dependency paths of these exact candidates unless a different fully reviewed, locked and qualifying provider closure is independently approved; an API described as pure Rust is insufficient.

**TEST-33A985F8DC9859455246-R163-01 (NotRun; verifies REQ-33A985F8DC9859455246-R163-01).** NotRun: submit reviewed manifest request for chacha20poly1305 0.11.0 default-disabled with chacha20 0.10.2 and poly1305 0.9.0 default x86 dispatch; selected unsafe path blocks P-SAFE before protected enable; previously admitted structural-only profile remains unaffected.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
