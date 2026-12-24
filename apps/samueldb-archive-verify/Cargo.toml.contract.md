---
document_id: "SDB-DOC-8D79E65214DEFF3602D0"
title: "Independent AP1 verifier build contract"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 12
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "apps/samueldb-archive-verify/Cargo.toml"
contract_level: 4
design_path: "apps/samueldb-archive-verify/Cargo.toml.contract.md"
implementation_path: "apps/samueldb-archive-verify/Cargo.toml"
parent_contract: "Cargo.toml.contract.md"
parent_basis: "workspace activation"
dependencies: []
dependency_status: "No approved edge or build activation"
requirement_ids: ["REQ-8D79E65214DEFF3602D0-R174-01","REQ-8D79E65214DEFF3602D0-R174-02","REQ-8D79E65214DEFF3602D0-R174-03","REQ-8D79E65214DEFF3602D0-R174-04","REQ-8D79E65214DEFF3602D0-R175-01","REQ-8D79E65214DEFF3602D0-R176-01","REQ-8D79E65214DEFF3602D0-R177-01","REQ-8D79E65214DEFF3602D0-R178-01","REQ-8D79E65214DEFF3602D0-R179-01","REQ-8D79E65214DEFF3602D0-R180-01","REQ-8D79E65214DEFF3602D0-R181-01","REQ-8D79E65214DEFF3602D0-R182-01","REQ-8D79E65214DEFF3602D0-R185-01","REQ-8D79E65214DEFF3602D0-R194-01","REQ-8D79E65214DEFF3602D0-R196-01"]
test_ids: ["TEST-8D79E65214DEFF3602D0-R174-01","TEST-8D79E65214DEFF3602D0-R174-02","TEST-8D79E65214DEFF3602D0-R174-03","TEST-8D79E65214DEFF3602D0-R174-04","TEST-8D79E65214DEFF3602D0-R175-01","TEST-8D79E65214DEFF3602D0-R176-01","TEST-8D79E65214DEFF3602D0-R177-01","TEST-8D79E65214DEFF3602D0-R178-01","TEST-8D79E65214DEFF3602D0-R179-01","TEST-8D79E65214DEFF3602D0-R180-01","TEST-8D79E65214DEFF3602D0-R181-01","TEST-8D79E65214DEFF3602D0-R182-01","TEST-8D79E65214DEFF3602D0-R185-01","TEST-8D79E65214DEFF3602D0-R194-01","TEST-8D79E65214DEFF3602D0-R196-01"]
paired_requirement_tests: [{"requirement":"REQ-8D79E65214DEFF3602D0-R174-01","test":"TEST-8D79E65214DEFF3602D0-R174-01","status":"NotRun"},{"requirement":"REQ-8D79E65214DEFF3602D0-R174-02","test":"TEST-8D79E65214DEFF3602D0-R174-02","status":"NotRun"},{"requirement":"REQ-8D79E65214DEFF3602D0-R174-03","test":"TEST-8D79E65214DEFF3602D0-R174-03","status":"NotRun"},{"requirement":"REQ-8D79E65214DEFF3602D0-R174-04","test":"TEST-8D79E65214DEFF3602D0-R174-04","status":"NotRun"},{"requirement":"REQ-8D79E65214DEFF3602D0-R175-01","test":"TEST-8D79E65214DEFF3602D0-R175-01","status":"NotRun"},{"requirement":"REQ-8D79E65214DEFF3602D0-R176-01","test":"TEST-8D79E65214DEFF3602D0-R176-01","status":"NotRun"},{"requirement":"REQ-8D79E65214DEFF3602D0-R177-01","test":"TEST-8D79E65214DEFF3602D0-R177-01","status":"NotRun"},{"requirement":"REQ-8D79E65214DEFF3602D0-R178-01","test":"TEST-8D79E65214DEFF3602D0-R178-01","status":"NotRun"},{"requirement":"REQ-8D79E65214DEFF3602D0-R179-01","test":"TEST-8D79E65214DEFF3602D0-R179-01","status":"NotRun"},{"requirement":"REQ-8D79E65214DEFF3602D0-R180-01","test":"TEST-8D79E65214DEFF3602D0-R180-01","status":"NotRun"},{"requirement":"REQ-8D79E65214DEFF3602D0-R181-01","test":"TEST-8D79E65214DEFF3602D0-R181-01","status":"NotRun"},{"requirement":"REQ-8D79E65214DEFF3602D0-R182-01","test":"TEST-8D79E65214DEFF3602D0-R182-01","status":"NotRun"},{"requirement":"REQ-8D79E65214DEFF3602D0-R185-01","test":"TEST-8D79E65214DEFF3602D0-R185-01","status":"NotRun"},{"requirement":"REQ-8D79E65214DEFF3602D0-R194-01","test":"TEST-8D79E65214DEFF3602D0-R194-01","status":"NotRun"},{"requirement":"REQ-8D79E65214DEFF3602D0-R196-01","test":"TEST-8D79E65214DEFF3602D0-R196-01","status":"NotRun"}]
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "baed45cfa307757d525fd2797f3d3bcb447807591e2b3c6df73c04fa44b5bb1a"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
r194_review: {"disposition":"U1-F narrow design candidate — approval pending; no runtime qualification","remaining_gate":"Exact private U1-F design candidate; full owner scope approval pending (Rev179 approved only digest edge). Actual source/build/host/acceptance qualification separately NotRun."}
r196_review: {"disposition":"New verification-only unit composition proposal; separate approval pending","remaining_gate":"Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun."}
---

# Independent AP1 verifier build contract

## Ownership

This companion governs the proposed package declaration at `apps/samueldb-archive-verify/Cargo.toml`. It does not create that manifest or a workspace member. The eventual package identity is the already planned `samueldb-archive-verify`; the sole proposed product target is a binary at `src/main.rs`, with its existing private `src/reader.rs` module. See [main](src/main.contract.md), [reader](src/reader.contract.md) and the [activation authority](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

The selected design scope is offline, unsigned, no-extraction AP1 U1 structural inspection of a local archival input supplied explicitly by the caller. A successful result is structural integrity and declared-inventory evidence only, not authenticated provenance, logical equivalence, freshness, migration readiness, replay coverage, or writable activation. Historical references to signature, typed restoration, transport/extraction and trusted keys in the owning source contracts remain broader designs and are not selected in this target. Accept no B1/H1, native checkpoint, dependency-bootstrap, remote endpoint or signed/protected mode by fallback. No new source path is needed by this manifest companion.

## Does not own

The manifest does not define AP1 bytes, a digest primitive, external package approval, a credential/key policy, the activation record, or implementation evidence. AP1 shape belongs to the [portable reader design](../../docs/implementation/25-independent-archive-reader.md); generic value rules belong to [CV1](../../docs/design/22-canonical-value-profile-draft.md). It never grants filesystem writes, extraction, provider access, data import or recovery authority. It does not activate `samueldb-archive-format` nor make that first-party parser the verifier's reader.

## Invariants

- One explicit offline structural cell, default off, no extra target or feature union. The only selected Rust positions are the existing `src/main.rs` and `src/reader.rs`. No library target, example, helper binary, build script, generated parser, native linking, procedural macro or implicit dependency testkit. Exact Cargo feature spelling, lock, toolchain/MSRV and target tuple require owner activation review; this contract does not activate them or inherit an existing G1-V runtime cell.
- **Direct dependency ceiling in this draft:** existing first-party `samueldb-resource` and `samueldb-error` as normal-only candidate roles (scoped read/retained byte and work budget; typed/reportable errors respectively). No direct dev, build or external normal edges, nor default/transitive escape. An edge in the ceiling is a reviewed design candidate, not permission to resolve it. Standard Safe Rust facilities may be used for offline read-only I/O with independent qualified traversal/bounds; platform integration and P-SAFE review remain required.
- No active edge, direct or transitive, to the production `samueldb-archive-format` parser, executable CV1 decoder, Migration runtime, Core, Transaction, WAL, Backup, concrete storage, transports, server, cryptographic/credential services or runtime testkit. Reader independence means separately specified Safe Rust framing/parser and independently derived known-answer and refusal fixtures. Shared normative format text is allowed; calling a production decoder for both observations is not an independent verifier.
- v1 stored-member digest checking requires one independently qualified SHA-256 implementation using established primitives, not bespoke implementation or a substitute accepting CRC/checksum-only evidence. **No digest-provider dependency is approved by this draft.** The [encoding checksum candidate](../../crates/samueldb-encoding/src/checksum.contract.md) is not verifier package approval or an independent decoder solution. Before any live build, the build owner must supply a narrowly reviewed digest-only edge/capability, locked artifact and full resolved dependency/feature/source/P-SAFE evidence, proof it cannot reintroduce the production parser or forbidden reachability, and independently obtained known-answer and boundary evidence. Request a distinct documented ceiling revision if this is necessary; neither infer an edge nor build a placeholder that returns success without verification.

## Integration

```text
explicit offline input + scoped inspection budget + separately approved digest-only implementation
    ↓
independent verifier target: main → reader
    ↓
bounded structural verdict and redacted report only
```

Admission for the proposed target selects the [private U1 registry](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) and [fixture](../../docs/implementation/27-portability-conformance-and-vectors.md#u1-exact-byte-fixture-draft-only) explicitly. U1 admits an immutable logical directory of regular members only; it does not admit a physical transport container. Host source-admission proof, digest evidence and owner-approved build tuple are still needed. The command reads already permitted bytes; no expansion of scope, no archive extraction, no temporary plaintext output, and no live network edge. Reviewed independent corpus is test data, not copied production-parser code or a product dependency.

## Scalability

Check serialized, grant and host length/count representations before allocation or inspection; bounded exact checked offsets, streaming reads of only granted member extents, deterministic iteration and checked accounting. No arbitrary semantic archive/member limit; candidate profile and finite configured physical budgets can refuse oversized work without truncating, skipping, or presenting a part as the whole.

## Determinism

Freeze exact workspace/package/lock/source inputs, host/target, dependency kinds and allowed features per qualification record. Equivalent unchanged archive bytes, scope, grants and selected registry produce the same bounded verdict; filesystem enumeration order is not canonical manifest order. The [dependency guide](../../docs/implementation/327-r048-workspace-activation-and-authority.md) and [workspace manifest companion](../../Cargo.toml.contract.md) govern fail-closed build selection.

## Resource safety

Apply [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) to declared and actually selected normal/dev/build/host/transitive sources and features, including the eventual digest implementation. No unsafe source, native/FFI workaround, hidden generator or unchecked mandatory extent. Verify independently scoped original bytes only; release private handles and reservations exactly once on refusal, with no modification of original archive or caller environment.

## Errors

Distinguish unsupported selection, malformed bytes, digest/extent mismatch, budget refusal and unqualified scope. Missing exact registry, digest qualification, trusted activation record, or reviewed target/graph evidence **blocks the build**; it does not produce a synthetic success verdict. An unsigned structurally valid archive remains unauthenticated, not a failed signature check. Follow [F64 movement and recovery handoff](../../docs/implementation/374-r055-recovery-and-movement-handoff.md): no verification result can authorize import, mounting, promotion or writer status.

## Serialization

No new on-disk wire, digest algorithm, member identifiers, process exit codes or serialized state are assigned here. Reader consumes solely the verified selected AP1 structural grammar and exact stored-member bytes. Any report labels the structural grade and unknown coverage/authentication explicitly; report schema/exit mappings require owner review, with no sensitive archive contents in diagnostics.

## Testing

- **REQ-8D79E65214DEFF3602D0-R174-01.** The target MUST stay disabled and outside the active graph until the exact normal-only ceiling, target tuple and resolved source closure are approved independently.
  **TEST-8D79E65214DEFF3602D0-R174-01 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R174-01), activation graph:** compare default workspace and proposed explicit verifier cell. Default has no verifier activation; explicit selection has only planned source positions and reviewed edges/kinds. Inject archive-format decoding, a network client, Backup, testkit or an unreviewed test/build edge transitively; reject the affected cell before qualification.
- **REQ-8D79E65214DEFF3602D0-R174-02.** The target MUST remain blocked without an independently qualified Safe Rust SHA-256 digest capability and exact stored-byte evidence.
  **TEST-8D79E65214DEFF3602D0-R174-02 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R174-02), provider gate:** try exact valid-looking archive fixture without independently qualified SHA-256 digest role. Build remains Blocked; no claimed structural pass. After independent approval, require known-answer and exact stored-byte checksum comparisons under bounded extents, with truncated and resource-denied negatives.
- **REQ-8D79E65214DEFF3602D0-R174-03.** The verifier MUST derive framing and expected cases independently of any production decoder dependency and only inspect bounded read-only input.
  **TEST-8D79E65214DEFF3602D0-R174-03 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R174-03), independent oracle:** independent locally authored good/negative archives exercise canonical member names, full extent, duplicate/missing declarations and wrong native-format selection while offline. No calls to database, production decoder, provider network, extraction or writable activation. Mutate a declared extent or final byte in a local synthetic fixture; no qualified result, original fixture inputs untouched.
- **REQ-8D79E65214DEFF3602D0-R174-04.** The target MUST NOT promote unsigned structure into authentication, import, restore or writer authority.
  **TEST-8D79E65214DEFF3602D0-R174-04 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R174-04), grade and behavior:** qualified unsigned data yields only structurally valid unauthenticated evidence. Signed/protected/foreign format or option asking for restore/import refuses before member interpretation under this cell. Exercise abort and failed reads without leaked handles, partial output or changed originals.

**Evidence status:** design proposal only. The private U1 draft is not a public AP1 registry. Independently qualified digest, immutable host-source admission and activation graph evidence remain blockers; independent compilation, fixture execution, resource and offline boundary qualification remain NotRun.


## Revision 175 — Immutable source admission for U1-F

### Evidence boundary

U1-F is private synthetic verification design, not filesystem conformance. The real-host adapter remains blocked unless a separately admitted Safe Rust source proves one stable namespace, complete enumeration, original regular-member binding and byte/snapshot identity through exact EOF and terminal cleanup. Read-only handle mode, paths opened once, per-member snapshots, timestamps or hashes compared twice do not establish shared namespace/byte closure. Unknown proof is Indeterminate or refusal before accessing a path, not observed malformed data. The build is still disabled; no digest provider, host facility or dependency is selected. No provenance, trust, protected data, public wire assignment, server, import, export, restore, or native equivalence follows.

Controlling design references: [reader.contract.md](src/reader.contract.md) · [main.contract.md](src/main.contract.md) · [25-independent-archive-reader.md](../../docs/implementation/25-independent-archive-reader.md) · [budget.contract.md](../../crates/samueldb-resource/src/budget.contract.md).

**REQ-8D79E65214DEFF3602D0-R175-01.** A selected future build MUST keep U1-F fixture source admission distinct from any live host backend and from an approved digest or target tuple.

**TEST-8D79E65214DEFF3602D0-R175-01 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R175-01).** Given an otherwise candidate graph, select a host path adapter or allow verifier to link production parser transitively. Gate remains blocked. No graph or deployment changes.


## Revision 176 — Real-source qualification boundary for U1-H

Host enablement is a separate proposed cell, not an extension of U1-F success or an implicit edge in the current direct-dependency ceiling. Require exact reviewed host/build configuration, approved authority/traversal semantics and full selected P-SAFE closure; qualifying SHA-256 is independently necessary and does not qualify host source. No active manifest or backend dependency added. Unknown targets remain disabled, and fixture parity does not authorize workspace or release changes.

Controlling design references: [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md) · [reader.contract.md](src/reader.contract.md) · [main.contract.md](src/main.contract.md) · [25-independent-archive-reader.md](../../docs/implementation/25-independent-archive-reader.md).

**REQ-8D79E65214DEFF3602D0-R176-01.** The Cargo authority MUST refuse an active host cell whose exact provider, platform predicates, feature closure or independently approved digest capability is missing.

**TEST-8D79E65214DEFF3602D0-R176-01 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R176-01).** Supply a previously qualified synthetic-only fixture build record and a digest known-answer result without host capability qualification. Proposed live cell stays blocked.


## Revision 177 — Offline U1-F build qualification and digest evidence

### U1-F qualification stages (offline, proposed only)

U1-F is the sealed in-memory fixture class, not a command that accepts archive paths or general producer inputs. Future evidence for this class can be reviewed without a U1-H provider. It cannot be assembled by re-labeling a default, partially compiled, host-enabled, online, or production build. The current manifest companion describes a future default-off package; no Cargo manifest, lock entry, target selection, approved dependency edge, release or workspace activation is performed here.

| Stage | Minimal independent evidence | Positive scope |
|---|---|---|
| FQ0, documentary input | Exact contract/fixture revisions, immutable local artifact IDs, source-class choice supplied out of band, expected scope/roles and expected verdicts | Fixtures are sufficiently identified for a future qualification attempt; no runtime claim |
| FQ1, admissible build plan | Owner-approved named package/bin and exact host→target tuple, toolchain/compatibility policy, resolver, profile, lock, source identities and feature list, fully enumerated dependency-kind and build unit graph; default workspace baseline and isolated unit-test graph; approved digest-only capability | Readiness of that exact proposed build plan, not compilation or runtime evidence |
| FQ2, selected closure | Reproduce exact graph without network in a separately authorized run; pin resolved source bytes, cfg and features for target and actual build/test host, compare all executed build units and reserved closure to FQ1, independently inspect every selected unit under P-SAFE | Graph and inspected source closure for this exact tuple only |
| FQ3, observed verifier | Run actual private fixture entry against inert independent inputs in the qualified build, non-I/O and custody trace, exact frame and full stored-digest comparisons, cancellation/refusal/sink cases, recorded exit/delivery distinction without a public exit-code assignment | U1-F structural conformance for the executed tuple and corpus only; not U1-H, production AP1, signature or restore |

The test harness may be proposed as private existing-source test modules in the same main/reader positions using literal in-memory inputs and separately authored expected values. It is not a second binary, CLI flag, runtime feature, production dependency, or currently approved dev edge. Qualification record must explicitly inspect the private test configuration and toolchain-supplied test/runtime behavior; a successful library-unit mock or parser stub cannot supply FQ3. No examples, automatic fixture discovery, additional source path, installed harness, target-specific fallback or active runtime flag is proposed. Broad capabilities remain absent from default and fixture selected graphs. The selected standalone reader cannot call the first-party AP1 or CV1 parser as its decoder or as the expected-answer generator.

Use separate, stable evidence outcomes NotRun, Blocked, Fail and Pass. For blocked/no-execution record the phase and exact prerequisite; leave dependent execution observations NotRun, and do not use “pass” for a skipped run. Build and fixture evidence must be linked to the same source/lock/host→target/feature/provider tuple. A changed tuple, fixture bytes, target or relevant toolchain invalidates carry-forward for its affected evidence; no default green report or automatic requalification.

Controlling design references: [main.contract.md](src/main.contract.md) · [reader.contract.md](src/reader.contract.md) · [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.lock.contract.md](../../Cargo.lock.contract.md) · [checksum.contract.md](../../crates/samueldb-encoding/src/checksum.contract.md) · [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-8D79E65214DEFF3602D0-R177-01.** An offline U1-F qualification decision MUST require a private fixture-only selected build and must not enable any host input or change the unselected workspace.

**TEST-8D79E65214DEFF3602D0-R177-01 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R177-01).** Compare the default workspace plan and future isolated explicit U1-F unit graph, then add a host-only unit behind a unified feature. Block that altered U1-F plan and retain the unchanged default.


## Revision 178 — Published SHA-256 provider source screening

### Provider static screen for U1-F (not approved)

I recommend evaluating the already-pinned native-cell package compute-sha256 0.0.4 first, as a new and separately reviewed U1-F dependency proposal. This is a reuse of exact package bytes, not reuse of D1C-ID1 authorization or compiled evidence. Its published archive matched the registry checksum, declares no dependencies or build script, and contains one library source file with a crate-wide unsafe-code prohibition. The streaming byte API and 32-octet output match the U1 requirement. The package requires Rust 1.97; no U1-F compiler/host/target tuple is selected. License as declared is Unlicense. Verify that notice and provenance are acceptable for the actual artifact distribution before authorizing a release; this static screen is not licensing approval.

For U1-F only, the smallest proposed new ceiling exception is one exact direct normal dependency from the standalone verifier to that package, defaults disabled and no extra features. It is not active, approved or a recommendation to import the production encoding/AP1 decoder crate to obtain a hash. The same external dependency remains owned by Encoding in the already documented D1C-ID1 proposal; U1-F cannot borrow that activation or automatically widen its feature list. Keep Resource/Error candidate ceiling roles and test independence unchanged. No approved build/dev/proc-macro/native edge, no live-directory access, no final toolchain choice. Do not enable another provider as fallback. In particular do not treat a no-extra-feature build as proved merely from registry metadata: exact normalized manifest, serialized lock, selected target and host units, compiler flags, lint/source evidence, qualified offline fixture runs and actual dependency graph still need separate approval and evidence.

Observed upstream digest state keeps a wrapping length and exposes a reusable finish-by-reference call. Preserve the existing U1 no-prefix guarantee: allow one private logical context per admitted member, wrapper owns and consumes it for a single final result; never expose raw provider state or repeated snapshots. For every nonempty window first prove checked total accepted input and grant, by integer upper bound floor((2^64−1)/8) = 2^61−1 bytes for this established algorithm and by the smaller actual resource and host span bounds. Limit applies to exact U1 stored bytes, with no prefix or domain label added here. Denial before a new span must not call update or finalize; retain the correct distinction between Unsupported declared capability and Indeterminate unavailable resource. Compared digest remains exact 32 octets after immutable full closure; no parsing, signing, security hardening claim or authenticity comes from provider choice.

### Evaluated alternatives

- sha2-const 0.1.3: no normal or build dependencies in its published library configuration; published normal Rust sources showed no unsafe block or extern implementation in static inspection. MSRV 1.88.0 and an incremental consumes-and-returns-state API. Retain as an alternative if package/toolchain policy prevents the preferred candidate. Its upstream type is Copy, and upstream dev dependencies are not admitted in the consuming verifier graph. No evidence of full selected compiler closure or authority to select it automatically.
- plain-sha256 0.1.0: published package has no dependencies, declares MSRV 1.70, and forbids unsafe code. Default std exposes file hashing; that is outside U1-F and must be demonstrably absent from any future proposed build of this alternative. This is a recently published release and is not preferred over the existing pinned package. No fallback or automatic adoption.
- hmac-sha256 1.1.15 and 1.1.17: exact screened artifacts contain an unconditional unsafe operation in the library. Reject both under P-SAFE; disabling default/trait features or using only the Hash API does not make the selected library source free of unsafe. This is a source-policy disposition, not a vulnerability or algorithm assessment; do not infer it for unreviewed versions.

Package inspection treated the published source archives as inert bytes; no dependency was installed, compiled or run, no hash primitive was written, and no existing profile was changed.

### Reproducible static source pins

- [compute-sha256 0.0.4 published archive](https://static.crates.io/crates/compute-sha256/compute-sha256-0.0.4.crate) · [registry record](https://index.crates.io/co/mp/compute-sha256): archive SHA-256 b61a6ec7f387e73e3960874e627d5fdd75ad60427c3216a6d044bab717751775; normalized manifest 866dba1b93fbc252f3ebdfa60858855f642f7b9dd207ab4cb744b6f3d0457ad2; packaged VCS label baab4d82c432a5179ff78b427d65111e989d6d70 (not a separately verified commit); archive manifest declares build=false, license Unlicense, rust-version 1.97.
  - Exact src/lib.rs: 446995ba54951c1d9f12f22dc7cd675b8fb148fd97af74cd62abe57b43c1a02a
- [hmac-sha256 1.1.17 published archive](https://static.crates.io/crates/hmac-sha256/hmac-sha256-1.1.17.crate) · [registry record](https://index.crates.io/hm/ac/hmac-sha256): archive SHA-256 85cee263a262c89b17538eb1e14bda909041bd04697952806b2e5511afa42fc6; normalized manifest dc4125b0a2ed51096c5f0005413d9f080b847bc28da3c54c6fe8a16b52eb1c64; packaged VCS label aac22130a7423bddeb8ed24fc63b706bc2d65ce5 (not a separately verified commit); archive manifest declares build=false, license ISC, rust-version unspecified.
  - Exact src/lib.rs: ae1fc0bd94330a9f41df22252edc4bb5a312affc781cbeb2e83d6e9ebc95720b
- [plain-sha256 0.1.0 published archive](https://static.crates.io/crates/plain-sha256/plain-sha256-0.1.0.crate) · [registry record](https://index.crates.io/pl/ai/plain-sha256): archive SHA-256 5b5ecd857e1aa49f50c922a16ea1c0b5067bbc024f6cf2e08023afa9cdb9ba57; normalized manifest c153753cecefbd478dce3636394084586ce25fa040c3310bba6286052d847c8b; packaged VCS label 1af6ebbdff26c16c0fc27b345b31217d3c286dcc (not a separately verified commit); archive manifest declares build=false, license MIT OR Apache-2.0, rust-version 1.70.
  - Exact src/lib.rs: b1132d8bc731030b4a4a100a43bd93c1769da75ec9a0148a6f761f0f34726ce6
- [sha2-const 0.1.3 published archive](https://static.crates.io/crates/sha2-const/sha2-const-0.1.3.crate) · [registry record](https://index.crates.io/sh/a2/sha2-const): archive SHA-256 dbb83f144cbda94be5d2278400eee9e0a03eb68b5504349943655b7b1603c4af; normalized manifest 68f08641565489d398c2370c40cef69b13b586cc67e56cab8253a5c9ca645498; packaged VCS label b7ce02d7bf123acfeacafc235247f0079d931d0d (not a separately verified commit); archive manifest declares build=false, license MIT OR Apache-2.0, rust-version 1.88.0.
  - Exact src/constants.rs: 905aad71e4fc044c57c49b9069ef61d68faae5825a581347f370545952199874
  - Exact src/lib.rs: 1a2036fa5de6c5138a479622112c884c4eabbd2e6766ef2efd1b6022274d7503
  - Exact src/sha.rs: fc41bf9695b379193a102b5325a6349fbd2f9b120b3376599a605e5a219c930c
  - Exact src/util.rs: d9398add2b76d4a937b757c5c2bd5ed5f6d665d1609dab7155271c4230155c18

Controlling design references: [reader.contract.md](src/reader.contract.md) · [checksum.contract.md](../../crates/samueldb-encoding/src/checksum.contract.md) · [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md) · [Cargo.lock.contract.md](../../Cargo.lock.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-8D79E65214DEFF3602D0-R178-01.** The reviewed compute-sha256 package MUST remain a U1-F recommendation only until the exact new direct normal edge, disabled defaults, selected tuple and independent evidence are approved.

**TEST-8D79E65214DEFF3602D0-R178-01 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R178-01).** Present the exact registry archive and published static source but no independent approval for a verifier edge. No lock, selected units, Cargo manifest or successful build may be produced.


## Revision 179 — Approved design-only U1-F SHA-256 dependency

### Owner decision: U1-F SHA-256 dependency selected in design only

On 22 December 2026 (Harare), the owner approved recording this exact dependency in the unsigned offline fixture-verifier design. This resolves the design choice held in Rev178; it does not resolve build FQ1–FQ3, approve installing software, modify a Cargo graph or authorize a real-source adapter. Earlier “not selected” wording remains historical; in the following boundary only, the design now selects this one external edge.

| Field | Approved design value |
|---|---|
| Source package position | Standalone apps/samueldb-archive-verify, existing proposed binary and private reader |
| Scope | U1-F sealed synthetic in-memory fixtures only, default off |
| Destination package | crates.io compute-sha256 exactly 0.0.4 |
| Dependency kind and use | One direct normal edge, established SHA-256 digest only, private to verifier’s member observation |
| Feature selection | Defaults disabled; no extra features; no alternate providers, alias-based substitution, or dev/build/proc-macro exception |
| Published artifact and registry digest | [Exact archive](https://static.crates.io/crates/compute-sha256/compute-sha256-0.0.4.crate) · [Registry](https://index.crates.io/co/mp/compute-sha256): b61a6ec7f387e73e3960874e627d5fdd75ad60427c3216a6d044bab717751775 |
| Normalized package manifest and library source SHA-256 | Manifest 866dba1b93fbc252f3ebdfa60858855f642f7b9dd207ab4cb744b6f3d0457ad2; src/lib.rs 446995ba54951c1d9f12f22dc7cd675b8fb148fd97af74cd62abe57b43c1a02a |
| Toolchain | Rust 1.97 is the published package floor, not approval of a compiler distribution, host, target, linker, profile, resolver or feature tuple |
| Current state | Design selected; compilation, installed graph, test evidence, license disposition, release and U1-H not approved |

The table is the sole U1-F exception to the earlier **proposed** external dependency ceiling; no other new edge is approved. It does not approve the Resource/Error candidate graph, production Encoding/archive parser, runtime testkit, workspace membership, or package registration. It does not change the independently scoped D1C-ID1 encoding edge, B1/H1, any default build, the draft wire grammar, or host qualification. The narrower design decision cannot become a second authority for digests outside U1-F. Its publication in this package is not a code or lock-file change.

Qualification must separately authorize exact environment/graph work. Independent inspection of selected dependency source and build/test host unit reachability under P-SAFE, locked artifact provenance and applicable license record, plus observed same-source functional controls remain needed. No actual release or verifier test has run. If any planned prerequisite fails, leave the build disabled instead of switching or approximating the provider.

Controlling design references: [reader.contract.md](src/reader.contract.md) · [checksum.contract.md](../../crates/samueldb-encoding/src/checksum.contract.md) · [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md) · [Cargo.lock.contract.md](../../Cargo.lock.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-8D79E65214DEFF3602D0-R179-01.** U1-F design MUST select exclusively the exact external normal dependency recorded above, and MUST NOT treat this design-only decision as authorization to install, activate or build it.

**TEST-8D79E65214DEFF3602D0-R179-01 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R179-01).** Compare the approved design with a different registry version, an enabled default feature and a dev-edge request. All variations fall outside the decision; no active lock or verifier target should appear.


## Revision 180 — Proposed native offline fixture build tuple

### Proposed U1-F native review tuple

This is a concrete design candidate for the isolated offline synthetic fixture cell. It extends Rev179 only with a proposed build topology and evidence boundary. The approved compute-sha256 selection remains design-only; the new topology and toolchain are proposed, not authorized for execution. The default workspace, native D1C-ID1, other named cells and U1-H real-source support are unchanged.

| Setting | Proposed value |
|---|---|
| Source class | U1-F sealed, already admitted, in-memory fixtures only |
| Build host and target | x86_64-unknown-linux-gnu → x86_64-unknown-linux-gnu, baseline target CPU, no local CPU inference or extra target-feature override |
| Toolchain | Official Rust 1.97.1 stable release, exact x86_64-unknown-linux-gnu rustc, Cargo and rust-std component archives pinned below. Project edition 2021, resolver 2; dependency retains its published edition 2024. No toolchain installed by this design. |
| Package and targets | Existing proposed package and single binary samueldb-archive-verify rooted at src/main.rs with private src/reader.rs; one future selected private unit-test target of the same package, not a second product, library, example, standalone test binary source or enabled doctest target |
| Profile and feature plan | Proposed Cargo dev profile for graph-only/normal binary build evidence and test profile for private unit-test evidence; both explicit default-off u1-f branches for the three first-party packages. Keep overflow checks explicit and on, no optimization or LTO modes selected, unwind behavior per supported Rust test tuple; no production release profile. The plans are isolated from each other and compared, not joined. |
| Exact normal direct edges | Verifier → Resource, Error and compute-sha256 exactly 0.0.4; Resource → Error; Error and compute-sha256 → none. The external edge has defaults off and no extra feature. Resource and Error paths/roles are existing but this use and feature spelling are proposed; do not silently enable other cells. |
| Test/build exclusions | No package dev/build/proc-macro edge, no testkit runtime or dev dependency, no integration/example/doctest/autodiscovery additions, no copied production decoder, no native third-party linkage or generator. Toolchain-supplied test support is trusted-base evidence, not an extra package edge. |
| Out of scope | Path/directory acquisition, host source, all non-U1-F profiles, filesystem/network runtime, dynamic provider choice, signer, encryption, export/import/restore, public binary or runtime exposure |

The root without a private unit-test invocation can only refuse unsupported user input; it MUST NOT silently run fixtures through normal startup or expose a path or progress flag. Future actual tests run private existing-source test configuration and exercise the same composed U1-F reader; never use an integration test dependency to obtain private grants. Secure project-lint boundary remains in force independently on fixture and candidate normal targets. No source was written or compiler invoked.

**Steps before a separate execution decision.** Establish source revision and exact dirty-source disposition; agree licensed component/source provenance; identify inspected system linker/platform/libc inputs and toolchain std/test trusted base and certify their external boundaries. Review exact lockfile bytes and all expected normal and private-test compiler invocation units in isolation, including actual cfg and effective forbid coverage; forbid feature unification from other cells. Missing or different linker/sysroot, flags, compiler identities or source/lock inputs block promotion. Only future separately authorized FQ2/FQ3 can compare actual emitted units and fixture results to this plan. Later approved execution should use locked, offline inputs, refuse a resolution drift without retrying a broader build and produce no workspace rewrite or default activation. Approval and proof must be recorded before accepting a pass. A plan is neither execution permission nor observed conformance.

### Independently checked official release metadata

[Release announcement](https://blog.rust-lang.org/2026/07/16/Rust-1.97.1/) · [Versioned release manifest](https://static.rust-lang.org/dist/channel-rust-1.97.1.toml) · [Published checksum](https://static.rust-lang.org/dist/channel-rust-1.97.1.toml.sha256). Downloaded and verified only the release metadata, not any component binaries. Manifest SHA-256: 03569b1886ceb5c05276b50c8431ab111de944cd6140fe1fa7d821dd8e0f29cf. Component archives expected for this exact target:

| Component | Published version | XZ archive digest (expected, binary not fetched) |
|---|---|---|
| [rustc](https://static.rust-lang.org/dist/2026-07-16/rustc-1.97.1-x86_64-unknown-linux-gnu.tar.xz) | 1.97.1 (8bab26f4f 2026-07-14) | 9819d0a32d56bd339585319c80260e332779f5541fd66838ab7e016d6c814819 |
| [cargo](https://static.rust-lang.org/dist/2026-07-16/cargo-1.97.1-x86_64-unknown-linux-gnu.tar.xz) | 0.98.0 (c980f4866 2026-06-30) | e1be5f5ff7f7f80ca506fb65770b759edbdc6d303781ed71c5de8ec8a8394779 |
| [rust-std](https://static.rust-lang.org/dist/2026-07-16/rust-std-1.97.1-x86_64-unknown-linux-gnu.tar.xz) | 1.97.1 (8bab26f4f 2026-07-14) | 1c1e704ae80126b7de34f72ea2825f7fd01736dec20732faed47374b95282fba |

### Planned source paths

- `apps/samueldb-archive-verify/src/main.rs`
- `apps/samueldb-archive-verify/src/reader.rs`
- `crates/samueldb-resource/src/accounting.rs`
- `crates/samueldb-resource/src/admission.rs`
- `crates/samueldb-resource/src/backpressure.rs`
- `crates/samueldb-resource/src/budget.rs`
- `crates/samueldb-resource/src/estimate.rs`
- `crates/samueldb-resource/src/lib.rs`
- `crates/samueldb-resource/src/reservation.rs`
- `crates/samueldb-resource/src/usage.rs`
- `crates/samueldb-error/src/diagnostic.rs`
- `crates/samueldb-error/src/error.rs`
- `crates/samueldb-error/src/error_category.rs`
- `crates/samueldb-error/src/error_code.rs`
- `crates/samueldb-error/src/error_context.rs`
- `crates/samueldb-error/src/lib.rs`
- `crates/samueldb-error/src/result.rs`

Controlling design references: [main.contract.md](src/main.contract.md) · [reader.contract.md](src/reader.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-resource/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-resource/src/lib.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-error/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-error/src/lib.contract.md) · [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md) · [Cargo.lock.contract.md](../../Cargo.lock.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

**REQ-8D79E65214DEFF3602D0-R180-01.** The proposed U1-F graph MUST select exactly the pinned package identities, first-party source ceiling and separated normal/private test scope, and remains disabled until separately authorized.

**TEST-8D79E65214DEFF3602D0-R180-01 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R180-01).** Try resolving the proposed lock inputs with one undeclared normal edge or a supported-looking fixture binary path which is not a selected source. Reject the graph; no workspace activation.


## Revision 181 — Offline verifier qualification review checklist

### Qualification review record for the proposed U1-F configuration

Use the Rev180 design tuple as the review basis. Maintain one review record per exact execution attempt, with immutable evidence references and one separately identified design-review reference. The following are logical fields, not a new schema, evidence service, CI job, approval API or publicly serialized type. A record is not a source of authority. Use detached staging inputs; do not fill unknowns with inferred or default values. A future record can contain evidence from independent collectors only if the reviewed build, target and exact fixture lineage match and the attempt sequence explicitly links them.

| Key | Minimum reviewer-visible evidence | Gate |
|---|---|---|
| A: authorization | Actor/scope, allowed environment and effects, exact source revision and allowed staging inputs; separate permission for proposed source/manifest/lock creation, installation, actual compilation, fixture execution or publish; status of each | Continuing a design or approving a dependency never supplies operational authority. Owner decision scope must cover each activity. |
| B: source and provenance | Immutable source revision and clean/approved dirty disposition, manifests and lock bytes, vendored package identity and checksums, exact fixture metadata/byte identities and independent expected results; published toolchain and installed-archive identities kept distinct; license disposition or blocker | Exact equality with frozen inputs. If missing or uncertain, stop before any affected build; document reviews may continue. |
| C: trusted-base and isolation | Compiler, Cargo, std/test support, actual linker and libc/sysroot, host→target, path/config controls, offline/no external I/O assumptions, declared feature/overflow/P-SAFE settings, unchanged default baseline | Published metadata alone gives no observed isolation, installed component or actual lint evidence. |
| D: observed units | Separate planned and observed normal graph and private test graph, resolved kinds, effective features, build host/macro/generated/native inputs, selected source path hashes, actual compiler target/cfg/lint trace and exact output identity for future execution | Both gates must match; dev or transitive leakage fails even if top-level dependencies match. No tests count on a different binary. |
| E: executed fixture case | Case ID; immutable fixture and independent oracle identifiers; same qualified produced unit; start/completion and relevant observation order; exact phase verdict, effect counters and drain; digest comparison, retained-vs-consumed resources, report delivery kept distinct | Case passes only after all required observations and explicit end are known. No raw fixture payload, provider state, credentials, or native source paths in a default record. |
| F: independent review decision | Exact covered scope/tuple, checked evidence references and mismatches, classification, affected unexecuted gates, reviewer and decision time; whether the unchanged baseline and forbidden operations were independently inspected | Can't publish or enable an app from this record; any new release authority belongs outside U1-F. |

**State rules.** Use ReadyForReview for design completeness only, not runtime eligibility. NotRun is for a check not started. Blocked records why a stage cannot begin or complete with available proof, separately from any preceding attempt observation. Interrupted is an observation marker for a started check with no confirmed terminal evidence, not “failed assertions”; report qualification as Blocked and keep the execution marker Interrupted until reconciliation. Fail requires a decisive observed mismatch under the eligible stage; record only that failed ownership/check scope, not claims about downstream behavior. Pass requires eligible completed evidence, reviewed exact identities and explicit required final closure. Failure of collection/delivery after settlement must not overwrite accepted underlying evidence; if the reviewer cannot inspect complete scoped evidence independently, withhold the qualification result rather than trusting a summary. An exact static mismatch may block or fail the plan inspection but never creates evidence of a runtime failure. Skipped downstream cases stay NotRun. No automatic retry, local fallback, reuse across changed fingerprints or broader build if a prerequisite fails.

**Current record.** A has approval for the Rev179 digest edge as design only; the Rev180 build tuple is proposed. B has pinned published digest/source and toolchain metadata and documentary fixture byte checks only. No approved installed artifact, source/lock/target/linker input closure, eligible compiled invocation or runtime fixture record is attached. C–F execution evidence is NotRun; execution and any runtime pass remain blocked.

Controlling design references: [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [Cargo.lock.contract.md](../../Cargo.lock.contract.md) · [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md) · [main.contract.md](src/main.contract.md) · [reader.contract.md](src/reader.contract.md) · [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-8D79E65214DEFF3602D0-R181-01.** The U1-F build owner MUST keep design approval, eligible build evidence, and observed fixture results separate, requiring exact attempt identity for each linked record.

**TEST-8D79E65214DEFF3602D0-R181-01 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R181-01).** QA-01: present design approval of the digest and Rev181 proposed tuple with no execution authority. Design review remains eligible, build and fixtures stay unrun.


## Revision 182 — U1-F exact per-file implementation handoff

### Source-owner handoff gate for the 17-file U1-F scope

Review and implement (when separately authorized) in dependency order. The set is Rev180's 17 existing companions: seven Error, eight Resource, and two application files. It is an owner-local contract list, not proof of selected compiler units or a complete observed implementation. Each companion receives one scoped obligation and a fixture that remains NotRun. Keep normal and private-test activation conditions distinct. No new Rust source paths or active Cargo changes are included.

1. **Error first, in parallel with reviewing the pinned established digest source.** Complete inert typed reason, stage, context, redaction and Result dispatch. Freeze what can be claimed only from observed owner evidence. No import of Resource or verifier to decide authorization, no host formatter or retried effect.
2. **Resource after Error.** Confirm original, move-only custody and checked/increment-only work under existing admission, budget, reservation and accounting surfaces. Exercise release-time accounting and exact semantic guards in synthetic observations. Drain precedes data disposal/release; no release on cancellation alone. Complete-page refusal is only synchronous, no priority, queue or spill.
3. **Reader and composition last.** Establish one admitted immutable fixture owner before exact parsing, independently pin expectations, consume same-view bytes until finite closure, and telescope typed evidence through cancellation, settle, drain and sink boundaries. Benchmark/installation/live operations and public-format work are outside U1-F.
4. **Independent evidence after authorization.** Confirm exact compiled units and trace the QA case against that executable, measured Rust allocation/reached work, exact fixture/provider and delivery controls separately. Gate remains unqualified if Rust imports or APIs needed for closure are unknown. If an actual compile would require another path/feature/dependency or a bypass, stop for owner reconciliation rather than guess.

**Still open.** Implementation authorization, actual source and imports, exact supported compiler/linker/sysroot and closed measured allocator envelope, resolved lock and P-SAFE evidence, executed fixtures, and any U1-H class remain separate blockers. Earlier deck of scoped D4 companions is not enlarged by a file-path handoff.

Controlling design references: [main.contract.md](src/main.contract.md) · [reader.contract.md](src/reader.contract.md) · [lib.contract.md](../../crates/samueldb-resource/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-error/src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md) · [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md) · [diagnostic.contract.md](../../crates/samueldb-error/src/diagnostic.contract.md) · [error.contract.md](../../crates/samueldb-error/src/error.contract.md) · [error_category.contract.md](../../crates/samueldb-error/src/error_category.contract.md) · [error_code.contract.md](../../crates/samueldb-error/src/error_code.contract.md) · [error_context.contract.md](../../crates/samueldb-error/src/error_context.contract.md) · [lib.contract.md](../../crates/samueldb-error/src/lib.contract.md) · [result.contract.md](../../crates/samueldb-error/src/result.contract.md) · [accounting.contract.md](../../crates/samueldb-resource/src/accounting.contract.md) · [admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md) · [backpressure.contract.md](../../crates/samueldb-resource/src/backpressure.contract.md) · [budget.contract.md](../../crates/samueldb-resource/src/budget.contract.md) · [estimate.contract.md](../../crates/samueldb-resource/src/estimate.contract.md) · [lib.contract.md](../../crates/samueldb-resource/src/lib.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [usage.contract.md](../../crates/samueldb-resource/src/usage.contract.md).

**REQ-8D79E65214DEFF3602D0-R182-01.** The build handoff MUST preserve the exact 17-file source ceiling and owner order; it MUST leave unknown implementation reachability unqualified.

**TEST-8D79E65214DEFF3602D0-R182-01 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R182-01).** The proposed fixture is supplied with a helper outside the exact ceiling for an otherwise needed operation. Block implementation handoff for that unresolved import rather than adding a file to the approved set.


## Revision 185 — U1-F ordered handoff and qualification evidence join

### Ordered implementation handoff, pending execution approval

This index reconciles the proposed offline U1-F tuple, private verifier roles and qualification evidence. This section neither authorizes implementation nor approves use of the proposed build environment. If implementation is later authorized, start with a separately reviewed scope and trust record; no fallback to an unpinned toolchain or unrelated workspace build.

| Build order | Existing source companions (linked by stem) |
|---|---|
| 1: Error vocabulary and bounded facts | [lib](../../crates/samueldb-error/src/lib.contract.md), [error](../../crates/samueldb-error/src/error.contract.md), [error_category](../../crates/samueldb-error/src/error_category.contract.md), [error_code](../../crates/samueldb-error/src/error_code.contract.md), [error_context](../../crates/samueldb-error/src/error_context.contract.md), [diagnostic](../../crates/samueldb-error/src/diagnostic.contract.md), [result](../../crates/samueldb-error/src/result.contract.md) |
| 2: Resource admission and custody | [lib](../../crates/samueldb-resource/src/lib.contract.md), [estimate](../../crates/samueldb-resource/src/estimate.contract.md), [budget](../../crates/samueldb-resource/src/budget.contract.md), [admission](../../crates/samueldb-resource/src/admission.contract.md), [backpressure](../../crates/samueldb-resource/src/backpressure.contract.md), [reservation](../../crates/samueldb-resource/src/reservation.contract.md), [accounting](../../crates/samueldb-resource/src/accounting.contract.md), [usage](../../crates/samueldb-resource/src/usage.contract.md) |
| 3: Private reader and application composition | [reader](src/reader.contract.md), [main](src/main.contract.md) |

The future application manifest is a separate activation input, not an eighteenth Rust role. Archive-format AP1, Testkit, parity and design/CI documents in this handoff supply specifications and case references, not Cargo edges. External digest remains the one design-approved exact normal edge from the app. Error has no dependency on Resource; Resource does not import the application; the application is the only owner of private composition. Do not move test data or oracle mechanics into a shared live service.

1. Freeze planned first-party owners, exact admitted normal edges and independent fixture oracles. Prepare a candidate only under action-specific authority. Missing lock, actual installed component or linker/sysroot evidence keeps the relevant gate blocked. No inherited approval from the dependency design decision.
2. Establish the unchanged default workspace baseline; then qualify selected ordinary and private test units separately. Compare effective source, cfg and features, and reject unexpected units even when output matches. Planned paths are not proof of which code was compiled. Use the same reviewed source composition, not artifacts from a second tree.
3. Qualify private in-memory inputs and record exact invocation identity; observe golden, structural negatives, budget/custody schedules and delivery independently. Compare the ordinary binary's separately monitored negative surface without opening the supplied path. Close with independent review under the Rev181 A–F boundary. No live path, signed or typed AP1, import, restore or rollout earns credit.

Controlling design references: [25-independent-archive-reader.md](../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

**REQ-8D79E65214DEFF3602D0-R185-01.** The U1-F handoff MUST keep the 17 planned Rust source roles and the two prospective evidence configurations separate from documentary or out-of-scope dependencies.

**TEST-8D79E65214DEFF3602D0-R185-01 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R185-01).** EJ-01: a test-only dependency on an archive design owner or fixture helper cannot qualify even if the source count and fixture verdict match.


## Revision 194 — Scoped design closure

### Exact scope review handoff (no active graph)
Retain the Rev180/182/185 17 roles: app src/main.rs and src/reader.rs; Error src/{lib,error,error_category,error_code,error_context,diagnostic,result}.rs; Resource src/{lib,estimate,budget,admission,backpressure,reservation,accounting,usage}.rs. Unchanged default-off proposed u1-f boundaries. No extra sources or manifests, archive-format/Encoding/Testkit/Core dependency, dev/build/proc-macro/native package additions. Four normal edges app→Resource, Error, compute-sha256 =0.0.4 (defaults off/no features; exact Rev179 approval), Resource→Error; Error and digest have no package edges. Archive specification is documentary only. Normal binary refusal-only and private same-source unit tests exercise sealed in-memory fixture. Proposed Rev180 pinned host/target x86_64-unknown-linux-gnu, exact Rust/Cargo 1.97.1 archive pins/baseline CPU, first-party edition2021 resolver2, explicit overflow checks, no optimization/LTO/release selected, exact inherited isolation. No activation or installation.
R194 reader closes logical retained-capacity/scratch/result formula and constant-record, bounded re-scan algorithm. Actual source/lock/compile units/size_of and capacity observations/trusted host fixed stack/allocator evidence must be gathered only when separately authorized; no claim physical RSS or all OOM recoverability.
Owner approval candidate: approve exact private synthetic unsigned U1-F structural design Rev174–185 and Rev193–194 only, including existing proposed isolated target topology, no public AP1/U1-H live source, typed or signed semantics, code, Cargo changes, install, build, runtime. If approved and crosswalk shows no gaps, two app Rust paths newly scoped D4; fifteen Error/Resource roles already credited elsewhere, not counted twice. Rev181 A review record identifies full scope approval separately from Rev179 digest-only approval; actual FQ2/FQ3 QA/EJ controls NotRun. If implementation requires new path, dependency, scratch strategy or provider, hold affected qualification; return to owner. No runtime, license or physical environment qualification claim.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [reader.contract.md](src/reader.contract.md) · [main.contract.md](src/main.contract.md) · [25-independent-archive-reader.md](../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../docs/implementation/27-portability-conformance-and-vectors.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8D79E65214DEFF3602D0-R194-01.** The U1-F scope MUST preserve exact 17 planned source roles and four direct package edges, fixed measured logical envelope, ordinary/private separation and independent actual execution gates.

**TEST-8D79E65214DEFF3602D0-R194-01 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R194-01).** U-194-10: owner approves private design with no source/build authority; only scoped design credit after approval. Actual units/host/acceptance NotRun, and unexpected source/dependency/backing blocks execution without widening.

**Design handoff disposition:** U1-F narrow design candidate — approval pending; no runtime qualification.

**Remaining gate:** Exact private U1-F design candidate; full owner scope approval pending (Rev179 approved only digest edge). Actual source/build/host/acceptance qualification separately NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 196 — Candidate design closure

New independent private unit source inclusion records, no new Cargo target or dependency; exact owner graph for each previously approved selected semantic feature as in this manifest is preserved in ordinary builds. Each explicit selected unit profile adds only named existing private child test source and retains original inline test fixtures. u1-f: tests/integration/archive_format_parity.rs from apps/samueldb-archive-verify/src/reader.rs. Never select unrelated features, duplicate same path as separate integration target, or create public export. Actual source/compiler path/cfg role inventory remains separate.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [reader.contract.md](src/reader.contract.md) · [archive_format_parity.contract.md](../../tests/integration/archive_format_parity.contract.md).

**REQ-8D79E65214DEFF3602D0-R196-01.** apps/samueldb-archive-verify/Cargo.toml.contract.md MUST compare exact selected owner unit graph plus the named private child paths, with no normal reachability or new target/edge.

**TEST-8D79E65214DEFF3602D0-R196-01 (NotRun; verifies REQ-8D79E65214DEFF3602D0-R196-01).** NotRun: select apps/samueldb-archive-verify's original ordinary graph for each named selector in the above attachment register; unit-only source(s) tests/integration/archive_format_parity.rs appear only as child module(s) of apps/samueldb-archive-verify/src/reader.rs. Add tests/integration/archive_format_parity.rs as a separate external integration target in that same selector and reject duplicate inclusion before running the fixture.

**Design handoff disposition:** New verification-only unit composition proposal; separate approval pending.

**Remaining gate:** Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — Independent local U1-F implementation evidence

Actual default-off application manifest establishes one explicitly selected u1-f fixture profile. Exact direct edges Resource/g1-v, Error/g1-v and compute-sha256 =0.0.4 defaults off; Resource→Error. No ArchiveFormat, Encoding, dev/build or external I/O edge. Ordinary target is refusal-only; private selected unit compiles reader and registered parity child. Separate normal and selected test build/Clippy executed locally, hosted CI and actual full host qualification not claimed.
