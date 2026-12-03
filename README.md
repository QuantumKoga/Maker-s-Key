# Maker's Key

> A secure, local-first password manager built in Rust, with encrypted Git-based version history and cryptographic agility.

## 1. Project Overview

Maker's Key is a local-first password manager focused on security, data ownership, portability, and long-term maintainability.

Its primary goal is to provide a secure way to store and manage sensitive credentials while offering something that many password managers treat as secondary: **complete, transparent version history of the entire vault**.

Each vault is designed as an independent, encrypted container. Its contents, including the complete Git repository used for versioning, are encrypted as a single unit.

The project is being developed incrementally. Its current implementation includes a domain model, versioned serialization, a filesystem storage layer, a repository abstraction, and an initial authenticated encryption implementation. The complete encrypted vault lifecycle and Git integration are still under development.

Maker's Key is built around the following principles:

- **Security first:** Sensitive data must remain encrypted at rest.
- **Local-first:** Users own their data and do not depend on third-party infrastructure.
- **Cryptographic agility:** Encryption algorithms and unlocking mechanisms must be replaceable over time.
- **Versioned storage:** Meaningful changes can be tracked, inspected, and reverted.
- **Extensibility:** The architecture should support future synchronization, sharing, and additional credential types.
- **Portability:** The core application should be reusable across desktop and mobile platforms.

The initial implementation targets a standalone application with local vault storage. Self-hosted synchronization and collaboration are planned as future capabilities.

## 2. Core Features and Design

### 2.1. Independent Vaults

Maker's Key is designed to support multiple independent vaults.

Each vault will have its own:

- Encryption configuration.
- Data Encryption Key (DEK).
- Unlocking methods.
- Credential database.
- Git repository and complete version history.
- Metadata and format version information.

Vaults must be fully independent. Compromise or modification of one vault should not affect other vaults.

A vault is intended to be represented by a single portable container file.

The current implementation already includes UUID-based vault identifiers and filesystem storage that uses one `.vault` file per vault. The complete encrypted container format is not yet implemented.

### 2.2. Cryptographic Agility

Cryptographic agility is one of the central design requirements.

The encryption mechanism must not be permanently tied to a specific algorithm or unlocking method.

Maker's Key is designed to support:

- Multiple encryption algorithms.
- Versioned cryptographic configurations.
- Migration between encryption algorithms.
- Changes to key derivation parameters.
- Adding, removing, and replacing unlocking methods.
- Future cryptographic standards and algorithms.

Cryptographic configurations should use a controlled set of versioned cryptographic suites rather than allowing arbitrary algorithm combinations.

The initial data encryption implementation uses:

- XChaCha20-Poly1305.

Other candidates include:

- AES-256-GCM.

Password-based key derivation is planned to use Argon2id.

The architecture distinguishes between:

- Data encryption.
- Key derivation.
- Key wrapping.
- User authentication and authorization.

Changing an unlocking method should not require re-encrypting the entire vault.

Changing the data encryption algorithm will require re-encrypting the entire vault, including its Git repository and history.

The current crypto crate provides an initial authenticated encryption implementation. Cryptographic suite negotiation, password-based key derivation, DEK wrapping, and migration workflows are not yet implemented.

### 2.3. Key Management and Unlocking Methods

Each vault is intended to have a randomly generated Data Encryption Key (DEK).

The DEK is responsible for encrypting the complete vault container.

Unlocking methods will not directly encrypt vault contents. Instead, they will independently protect the DEK using envelope encryption.

This design allows a vault to support multiple unlocking methods simultaneously.

Planned unlocking methods:

#### Master Password

- Password-based key derivation using Argon2id.
- Derived key used to wrap and unwrap the DEK.
- Configurable and versioned KDF parameters.

#### OpenPGP / GPG

- Public-key-based protection of the DEK.
- Private-key-based unlocking.
- Support for externally managed GPG keys.

#### FIDO2 / YubiKey

- Hardware-backed unlocking.
- Investigation and implementation of FIDO2 PRF / hmac-secret capabilities.
- Resulting secret material can be used to derive a key for DEK unwrapping.

Ordinary WebAuthn authentication or signing alone must not be treated as a source of encryption key material.

#### Recovery and Additional Unlocking Methods

The architecture should support:

- Multiple YubiKeys per vault.
- Recovery keys.
- Additional hardware authenticators.
- Platform-specific secure key storage.
- Future passkey and biometric integrations.

Biometric authentication should generally authorize access to locally protected key material rather than act as a universal encryption key.

**Current implementation:** The crypto crate provides a `VaultKey` abstraction and XChaCha20-Poly1305 encryption and decryption. This is the initial data encryption layer, not a complete DEK management or unlocking system. Argon2id, key wrappers, and unlock providers remain planned work.

### 2.4. Git-Based Version History

Git is planned as the internal versioning engine.

Maker's Key will use `libgit2` through Rust bindings (`git2`) instead of implementing its own versioning system or depending on an external Git executable.

The application will expose only the functionality required by the password manager.

Initially supported operations:

- Commit.
- Log / history.
- Restore / checkout.
- Push and pull when remote synchronization is introduced.

Advanced Git functionality such as interactive rebasing, arbitrary branching, and manual merge workflows is outside the initial scope.

The Git repository is an implementation detail and must be hidden behind an application-level history abstraction.

The application must not depend directly on Git-specific concepts throughout its core domain logic.

#### Versioning Requirements

- Changes should be recorded as Git commits.
- Users should be able to inspect previous versions.
- Users should be able to restore previous vault states.
- The history must survive encryption migrations.
- The initial history model should be linear.
- Multiple changes may be grouped into a single transaction where appropriate.

The Git repository is part of the vault, not an external storage directory.

**Current implementation:** The `makers-key-history` crate is part of the workspace, but the history abstraction and Git backend have not yet been implemented.

### 2.5. Whole-Vault Encryption

The complete Git repository must be encrypted together with the rest of the vault.

This includes:

- Git objects.
- Trees.
- Blobs.
- Commits.
- References.
- Repository metadata.
- Credential data.
- Entry metadata.
- Historical versions.

The encryption boundary is the entire vault container.

Git must never receive plaintext credentials from the persistent storage layer.

The container may contain a minimal unencrypted header required to identify its format, cryptographic suite, and available key-wrapping mechanisms.

All sensitive repository contents must remain encrypted.

The current XChaCha20-Poly1305 implementation can encrypt and decrypt arbitrary byte payloads. It has not yet been integrated into the storage repository, and the complete encrypted container format remains future work.

### 2.6. Runtime Storage and Memory Handling

The persistent vault file must always remain encrypted.

When a vault is unlocked:

1. The application obtains the DEK.
2. The encrypted container is opened.
3. Its contents are made available in memory in decrypted form.
4. `libgit2` operates on the decrypted repository.
5. Changes are committed and persisted through the encrypted storage layer.

The initial implementation should prefer an in-memory repository rather than writing a plaintext repository to persistent storage. The feasibility and performance of this approach must be verified during implementation.

When the vault is locked:

- Sensitive keys should be zeroized where possible.
- Plaintext data should be released from application-controlled memory.
- The decrypted repository should no longer be accessible.
- The encrypted container remains the authoritative persistent state.

Memory protection should include:

- Careful handling of sensitive buffers.
- Minimizing unnecessary copies of secrets.
- Avoiding secret exposure through logs and debugging output.
- Memory locking where supported.
- Disabling or restricting core dumps where possible.
- Automatic vault locking after inactivity.

Memory zeroization and locking are best-effort protections and must not be presented as absolute guarantees.

The current crypto implementation uses `zeroize` for the vault key buffer. Complete plaintext lifecycle management, memory locking, and vault locking are not yet implemented.

### 2.7. Atomic Persistence

Vault persistence must be resilient to crashes, power loss, and interrupted operations.

The application must never overwrite the last known-good vault state before a new state has been successfully written and verified.

The storage layer should support transactional updates:

1. Prepare the updated repository state.
2. Encrypt the complete container.
3. Write the new container to temporary storage.
4. Verify its integrity.
5. Atomically replace the previous container where the platform supports it.
6. Preserve recovery options for interrupted writes.

The implementation must account for platform-specific filesystem and atomic rename behavior.

**Current implementation:** `FileSystemVaultStorage` already uses a temporary file in the destination directory, synchronizes the written file, and renames it into place. On Unix, it also applies restrictive file permissions and synchronizes the parent directory.

This provides a foundation for safer persistence, but the complete encrypted-container transaction and recovery workflow are not yet implemented. Atomic rename and filesystem synchronization guarantees are platform- and filesystem-dependent.

## 3. Credential Management

The credential model should be extensible and support multiple credential types.

### 3.1. Organization

Vaults contain collections and entries.

Collections are used to organize credentials in a hierarchy inspired by KeePassXC.

The current domain model uses UUID-based identifiers and references between collections and entries.

Collection hierarchy rules:

- A vault can contain multiple root collections.
- A root collection can contain child collections.
- Maximum collection depth is two levels.
- A child collection cannot have its own child collections.
- Every entry must belong to an existing collection.

The in-memory domain model stores collections and entries separately, using identifiers to maintain their relationships.

This representation keeps domain operations explicit and makes future serialization and synchronization easier to evolve.

The current implementation includes collection creation, renaming, removal, parent-child validation, and entry assignment and movement.

Removing a collection that still contains entries or child collections is rejected. Those objects must be handled explicitly before the parent collection can be removed.

### 3.2. Initial Credential Types

#### Password Entries

The current password entry model includes:

- Title / name.
- Username.
- Password.
- Website / URL.
- Notes.
- Tags.

Entry metadata is stored separately from credential-specific content.

The current implementation provides:

- Password entry creation.
- Metadata validation.
- URL validation.
- Tag validation and normalization.
- Entry renaming.
- Metadata updates.
- Password data updates.
- Entry movement between collections.
- Entry removal.

Sensitive password values are not exposed through debugging output.

Creation and modification timestamps are not yet part of the current domain model.

#### TOTP Entries

Planned fields:

- TOTP secret.
- Issuer.
- Account name.
- Algorithm.
- Number of digits.
- Time period.

TOTP secrets must be encrypted as part of the vault.

TOTP support has not yet been implemented.

### 3.3. Future Credential Types

- Passkeys.
- SSH keys.
- API tokens.
- Recovery codes.
- Certificates.
- Other authentication credentials.

The data model should allow new credential types without requiring a redesign of the entire vault format.

Passkeys require special consideration because some credentials are hardware-bound or managed by external ecosystems and may not be exportable.

Maker's Key should not assume that every passkey can be extracted and stored as a conventional private key.

## 4. Architecture

The project is organized as a modular Rust workspace.

The current workspace contains the following crates:

| Crate | Responsibility | Current status |
|---|---|---|
| `makers-key-core` | Vault domain model, validation, DTO serialization | Implemented foundation |
| `makers-key-crypto` | Authenticated encryption and key handling | Initial implementation |
| `makers-key-storage` | Filesystem storage, codecs, repository | Implemented foundation |
| `makers-key-history` | Version history abstraction and Git backend | Planned |
| `makers-key-cli` | Command-line interface | Initial skeleton |

The crates are separate architectural boundaries. Their implementation will evolve incrementally.

### 4.1. Domain Core

`makers-key-core` contains the domain model and business rules.

It should remain independent of:

- Git implementation details.
- Cryptographic algorithms.
- Persistent storage format.
- User interface.

The core is responsible for concepts such as:

- Vaults.
- Collections.
- Entries.
- Credential types.
- Domain validation.
- Domain-level operations.

The current implementation also contains a versioned DTO-based persistence representation.

The domain core provides:

- `Vault::to_dto()` for serialization.
- `Vault::from_dto()` for validated reconstruction.
- `VAULT_SCHEMA_VERSION` for schema versioning.
- Explicit persistence errors for malformed or inconsistent data.

The serialization layer uses separate borrowed and owned DTO representations. This allows serialization without requiring a second owned copy of all credential strings, while deserialization reconstructs and validates the domain model.

Reconstruction validates schema compatibility, identifier uniqueness, collection relationships, hierarchy depth, entry references, and credential fields.

### 4.2. History Abstraction

The history implementation must be independent of the application domain model.

A proposed interface should provide operations such as:

- `commit`
- `history`
- `restore`
- `diff`
- `sync`

The initial backend will use `libgit2`.

Alternative storage or versioning backends should remain possible without requiring changes to the vault's core business logic.

The intended Git repository model is a bare repository without a conventional working tree.

Git hooks, external filters, submodules, and unnecessary mechanisms that could execute external programs should be avoided or disabled.

### 4.3. Storage Abstraction

The storage layer separates the logical vault representation from its physical container format.

The current implementation provides three main abstractions:

#### `VaultStorage`

An interface for storing opaque byte payloads.

It does not interpret the contents of the payload.

#### `VaultCodec`

An interface responsible for converting a domain vault into bytes and reconstructing it from bytes.

The current development codec is `PlaintextJsonVaultCodec`.

It uses the core DTO representation and JSON serialization. This codec is intended for development and testing only because it does not encrypt sensitive data.

#### `VaultRepository`

A composition of a storage backend and a codec.

It provides operations for:

- Saving a vault.
- Loading a vault.
- Deleting a vault.
- Listing available vault identifiers.

The repository also checks that the identifier stored in the decoded vault matches the requested identifier.

#### `FileSystemVaultStorage`

The current filesystem backend:

- Stores one `.vault` file per vault.
- Uses UUID-based filenames.
- Supports listing, reading, writing, and deletion.
- Writes through a temporary file in the same directory.
- Synchronizes file contents before replacement.
- Applies restrictive permissions on Unix.
- Synchronizes the parent directory after relevant operations on Unix.

The current storage implementation is a foundation, not yet the final encrypted vault storage solution.

### 4.4. Cryptography and Key Management

Cryptographic operations should be isolated from the domain model and storage implementation.

The architecture should distinguish:

- Data encryption.
- Key derivation.
- Key wrapping.
- Unlock providers.
- Cryptographic suite definitions.
- DEK lifecycle management.

The current crypto crate provides:

- `VaultKey`, a 256-bit vault key abstraction.
- Cryptographically secure key generation.
- XChaCha20-Poly1305 encryption and decryption.
- Random 192-bit nonces.
- Authenticated format header data.
- Basic payload format and version validation.
- Zeroization of the owned key buffer.

The current implementation does not yet provide:

- Argon2id.
- Password-based unlocking.
- DEK wrapping.
- Multiple unlock providers.
- Cryptographic suite negotiation.
- Complete encrypted container integration.

### 4.5. CLI

The `makers-key-cli` crate uses `clap` for command-line argument parsing.

The current CLI is an initial skeleton. Vault management commands and integration with the domain, storage, and cryptographic layers remain future work.

## 5. Synchronization and Self-Hosting

Remote synchronization is not a requirement for the initial MVP, but the architecture must not prevent it.

The intended model is zero-trust storage.

A future self-hosted server should act as an encrypted storage and synchronization endpoint.

The server should not have access to:

- Vault plaintext.
- DEKs.
- Master passwords.
- Private OpenPGP keys.
- Other unlocking secrets.

Encryption and decryption must happen client-side.

Future synchronization capabilities may include:

- Push and pull.
- Offline changes.
- Conflict detection.
- Manual conflict resolution.
- Multiple devices.
- Multiple users.
- Shared vaults.
- Sharing individual entries.

The initial synchronization model should prioritize correctness and data integrity over automatic conflict resolution.

### 5.1. Future Collaboration

Sharing individual entries or vaults will require additional application-level mechanisms:

- Entry-level access control.
- Key distribution.
- Ownership and permissions.
- Change attribution.
- Conflict resolution.
- Potentially multiple independent change streams.

Git may provide the underlying version storage and transport, but it must not be responsible for application-level authorization or semantic merging.

## 6. Cryptographic Migration

Cryptographic migration is a first-class design requirement.

A migration between data encryption algorithms should:

1. Unlock the existing vault.
2. Verify the current container and its integrity.
3. Decrypt the entire vault, including its complete Git repository.
4. Re-encrypt the complete contents using the new cryptographic suite.
5. Preserve the existing Git history.
6. Verify the newly encrypted container.
7. Atomically replace the previous container.

Changing an unlocking method should only require updating the DEK wrappers.

Changing the data encryption algorithm must not alter Git commit history or the logical contents of the vault.

A separate history purge mechanism may be introduced in the future for permanently removing historical sensitive data.

Re-encryption cannot revoke access to previously obtained copies of ciphertext.

None of these migration workflows is implemented yet.

## 7. Security Principles

Security must be considered at every architectural boundary.

Maker's Key should follow these principles:

- Encryption at rest is mandatory.
- The entire vault, including its Git history, is protected by the same encryption boundary.
- The DEK is generated using a cryptographically secure random number generator.
- Authenticated encryption must be used.
- Nonces must never be reused with the same key where the algorithm requires uniqueness.
- Key derivation parameters must be versioned and stored with the vault.
- Unlocking methods must be independent from the data encryption algorithm.
- No sensitive plaintext should be written to persistent storage.
- No credentials or secrets should appear in logs.
- Untrusted repository data must not trigger external command execution.
- Git hooks, external filters, and unnecessary Git functionality must be disabled or avoided.
- Dependency updates and security advisories must be monitored.
- Vault corruption and interrupted writes must be handled safely.

The project should explicitly document its threat model and security limitations.

In particular, an attacker with control over the application process while a vault is unlocked may be able to access plaintext data. Maker's Key cannot guarantee protection against a fully compromised operating system or malicious software running with equivalent privileges.

The current implementation uses established Rust libraries for authenticated encryption and key zeroization rather than implementing cryptographic primitives from scratch.

The current development JSON codec stores data in plaintext and must not be used for real credentials.

The project does not yet provide a complete secure vault lifecycle. Until encrypted container integration is complete, the implemented storage and codec components should be treated as development infrastructure rather than a production-ready password storage solution.

## 8. Platform Support

The core application should be designed for cross-platform use.

Planned platforms:

- Linux.
- Windows.
- macOS.
- Android.
- iOS.

The current development environment targets Linux, specifically NixOS.

Mobile support will require platform-specific integration for:

- Secure key storage.
- FIDO2 and passkey capabilities.
- Biometric authentication.
- Memory management.
- Background execution.
- Filesystem access.
- Native application lifecycle.

The core vault format and cryptographic logic should remain platform-independent wherever possible.

## 9. Development Environment

The project uses Rust Edition 2024 and Cargo workspaces.

The development environment is managed through Nix Flakes.

The current development shell provides:

- `rustc`
- `cargo`
- `rustfmt`
- `clippy`
- `rust-analyzer`
- `pkg-config`
- `git`

The Rust toolchain is provided by Nixpkgs rather than managed separately through `rustup`.

The CLI is based on `clap`.

### 9.1. Workspace Structure

```text
Maker-s-Key/
├── Cargo.toml
├── Cargo.lock
├── flake.nix
├── flake.lock
└── crates/
    ├── makers-key-core/
    ├── makers-key-crypto/
    ├── makers-key-storage/
    ├── makers-key-history/
    └── makers-key-cli/
```

### 9.2. Development Commands

Enter the development environment:

```bash
nix develop
```

Format the workspace:

```bash
cargo fmt --all
```

Run tests for the domain core:

```bash
cargo test -p makers-key-core
```

Run tests for the storage layer:

```bash
cargo test -p makers-key-storage
```

Run all workspace tests:

```bash
cargo test --workspace
```

Run Clippy across the workspace:

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## 10. MVP Scope

The initial MVP should focus on a reliable local password manager rather than attempting to implement every planned feature.

### 10.1. MVP Goals

- Independent local vaults.
- Single-file encrypted vault container.
- Versioned container format.
- One versioned cryptographic suite.
- DEK-based envelope encryption.
- Master password unlocking with Argon2id.
- Git-based version history using `libgit2`.
- Complete encryption of the Git repository.
- Automatic commit creation for meaningful changes.
- History browsing.
- Restoring previous versions.
- Password entries.
- TOTP entries.
- Collection-based organization.
- Atomic container persistence.
- Explicit vault locking.
- Basic memory protection.
- CLI interface.

### 10.2. Planned After MVP

- OpenPGP unlocking.
- FIDO2 / YubiKey unlocking.
- Multiple simultaneous unlocking methods.
- Recovery keys.
- Cryptographic suite migration.
- Additional credential types.
- Desktop GUI.
- Self-hosted synchronization.
- Mobile applications.
- Shared vaults and individual entry sharing.

The architecture should anticipate these capabilities without requiring their implementation in the first release.

## 11. Development Philosophy

Maker's Key is also intended as a learning project focused on Rust and security engineering.

Development should prioritize:

- Small, well-defined components.
- Explicit security boundaries.
- Thorough testing.
- Clear error handling.
- Minimal unsafe Rust.
- Well-documented design decisions.
- Reproducible builds.
- Dependency auditing.
- Avoiding unnecessary complexity.

Security-critical functionality should favor established, maintained cryptographic libraries over custom cryptographic implementations.

The project should evolve incrementally, with each milestone producing a usable and testable result.

Implementation status should be documented honestly. Architectural intentions must not be presented as implemented security guarantees.

## 12. Non-Goals

The following are explicitly outside the initial project scope:

- Reimplementing Git.
- Supporting the entire Git command set.
- Building a general-purpose file synchronization tool.
- Providing a third-party hosted cloud service.
- Requiring a central account or identity provider.
- Implementing custom cryptographic algorithms.
- Guaranteeing protection against a compromised operating system.
- Automatically resolving every possible synchronization conflict.
- Assuming that all passkeys are exportable.

## 13. Current Implementation Status

Maker's Key is in the early implementation stage.

The project has moved beyond the initial workspace and domain model foundation. It now includes a validated domain model, versioned DTO serialization, a filesystem storage layer, a repository abstraction, and an initial authenticated encryption implementation.

The complete vault lifecycle is not yet implemented.

### 13.1. Implemented

#### Development Environment

- Rust Edition 2024.
- Cargo workspace with resolver version 3.
- Nix Flake development environment.
- CLI crate using `clap`.
- Formatting and linting configuration.

#### Domain Core (`makers-key-core`)

- `VaultId`, `CollectionId`, and `EntryId` based on UUID.
- Basic `Vault` model.
- Collection model with parent-child relationships.
- Maximum collection depth validation.
- Entry metadata model.
- Password entry model.
- Entry content abstraction.
- Required collection assignment for entries.
- Adding and removing password entries.
- Entry renaming and metadata updates.
- Password data updates.
- Moving entries between collections.
- Domain validation and error handling.
- Password redaction in `Debug` output.
- Collection deletion protection when a collection is not empty.

#### Serialization (`makers-key-core`)

- Versioned vault schema.
- `VAULT_SCHEMA_VERSION`.
- Borrowed DTO representation for serialization.
- Owned DTO representation for deserialization.
- `Vault::to_dto()`.
- `Vault::from_dto()`.
- Deterministic ordering during serialization.
- Validation of deserialized data.
- Handling of duplicate identifiers.
- Validation of collection references and hierarchy.
- Validation of entry references and credential fields.
- Serialization and deserialization tests.

#### Storage (`makers-key-storage`)

- `VaultStorage` abstraction.
- `FileSystemVaultStorage`.
- One `.vault` file per vault.
- UUID-based filenames.
- Listing, reading, writing, and deletion.
- Temporary-file-based writes.
- File synchronization before replacement.
- Restrictive Unix file permissions.
- Parent directory synchronization on Unix.
- `VaultCodec` abstraction.
- `PlaintextJsonVaultCodec` for development and testing.
- `VaultRepository` composition of storage and codec.
- Vault identifier consistency check during loading.
- Storage and repository tests.

**Security note:** `PlaintextJsonVaultCodec` does not encrypt vault contents. It is a development codec and must not be used to persist real credentials.

#### Cryptography (`makers-key-crypto`)

- `VaultKey` abstraction.
- 256-bit vault key generation using a cryptographically secure random source.
- XChaCha20-Poly1305 authenticated encryption.
- Random 24-byte nonces.
- Authenticated format header data.
- Basic payload format and version validation.
- Key buffer zeroization through `zeroize`.
- Redacted key debugging output.
- Initial encryption and decryption tests.

This is the initial data encryption layer. It is not yet a complete DEK lifecycle, envelope encryption, or password-based unlocking implementation.

### 13.2. Current Quality Checks

At the last confirmed baseline, the domain core and storage layer passed their tests:

- 39 domain core tests.
- 11 storage tests.
- 50 tests in total.

Formatting and Clippy also passed for that baseline with warnings treated as errors.

A subsequent crypto integration introduced a missing `serde` feature in the workspace `uuid` dependency. The required dependency configuration is:

```toml
uuid = { version = "1", features = ["v4", "serde"] }
```

The complete workspace checks must be rerun after applying this correction.

Recommended verification commands:

```bash
cargo fmt --all
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

These checks validate the implemented Rust components. They do not yet validate the complete vault lifecycle, encrypted persistence, or Git integration.

### 13.3. Not Yet Implemented

The following components are still architectural plans or incomplete integration work:

#### Container and Persistence

- Complete encrypted vault container format.
- Integration of encryption with `VaultRepository`.
- Encrypted persistent payloads.
- Complete container integrity verification.
- Container migration.
- Full recovery workflow for interrupted writes.

#### Key Management

- Argon2id key derivation.
- Master-password-based unlocking.
- DEK wrapping and unwrapping.
- Multiple simultaneous unlocking methods.
- OpenPGP unlocking.
- FIDO2 / YubiKey unlocking.
- Recovery keys.

#### History

- `HistoryStore` abstraction.
- Bare Git repository integration.
- `git2` backend.
- Commit creation.
- History browsing.
- Restore operations.
- Diff support.

#### Vault Lifecycle

- Complete create, unlock, save, and lock workflow.
- In-memory repository integration.
- Plaintext lifecycle management.
- Automatic locking.
- Memory locking and core dump restrictions.

#### Credential Features

- TOTP entries.
- Additional credential types.
- Creation and modification timestamps.

#### Application Features

- Functional vault management CLI.
- Desktop interface.
- Synchronization.
- Sharing and collaboration.

## 14. Development Roadmap

The project will evolve incrementally.

### Phase 1 — Domain Model and Serialization

- Complete vault domain operations.
- Collection lifecycle and validation.
- Entry lifecycle and validation.
- Entry updates and collection moves.
- Versioned DTO serialization.
- Domain unit tests.

**Status:** Initial implementation completed.

### Phase 2 — Storage Foundation

- Define `VaultStorage`.
- Implement filesystem storage.
- Define `VaultCodec`.
- Implement development JSON codec.
- Implement `VaultRepository`.
- Add safe temporary-file-based persistence.
- Add storage tests.

**Status:** Initial implementation completed. Encrypted container integration remains outstanding.

### Phase 3 — Cryptographic Foundation

- Implement vault key abstraction.
- Implement authenticated encryption.
- Implement secure key generation.
- Introduce key zeroization.
- Define encrypted payload format.
- Add cryptographic tests.

**Status:** Initial implementation present. Full workspace verification and integration remain outstanding.

### Phase 4 — Encrypted Container and Key Management

- Define the complete vault container format.
- Integrate crypto with storage.
- Implement DEK lifecycle.
- Implement Argon2id.
- Implement master-password-based DEK wrapping.
- Add cryptographic suite versioning.
- Implement vault unlock and lock lifecycle.
- Verify encrypted persistence.

### Phase 5 — History Layer

- Define `HistoryStore`.
- Integrate `git2`.
- Implement bare repository handling.
- Commit creation.
- History browsing.
- Restore previous states.
- Integrate repository history with encrypted container persistence.

### Phase 6 — CLI Integration

- Vault creation.
- Vault unlocking.
- Collection management.
- Password entry management.
- History browsing and restore.
- Vault locking.

### Phase 7 — Extended Features

- TOTP support.
- Additional unlocking methods.
- Recovery keys.
- Cryptographic migration.
- Desktop interface.
- Synchronization.

## 15. Design Philosophy

Maker's Key should be a password manager where users retain control over both their credentials and their data.

The encrypted vault is the primary security boundary. Git provides a reliable mechanism for versioning and restoring the complete vault, while the cryptographic layer protects the entire repository.

The long-term goal is a portable, extensible, local-first credential manager that can evolve alongside cryptographic standards without sacrificing user ownership or historical data.

The project is being developed from the foundations upward: explicit domain rules, validated serialization, isolated storage, established cryptographic primitives, and eventually a complete encrypted vault lifecycle.

---

**Project status:** Early implementation.

**Current milestone:** Domain model, versioned serialization, storage foundation, and initial authenticated encryption.

**Implementation language:** Rust (Edition 2024).

**Development environment:** NixOS / Nix Flakes.