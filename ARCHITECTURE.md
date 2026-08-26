# Rolla-Node Architecture

## Document Status

This document defines the current system architecture for `rolla-node`.

It is the source of truth for component boundaries, state ownership, trust boundaries, key roles, lifecycle shape, and architectural decisions. It is not a full wire-protocol specification, threat model, or implementation roadmap.

Detailed protocol and security documents:

* [`BRAIDED_LOG.md`](BRAIDED_LOG.md) - message-log semantics and invariants;
* [`THREAT_MODEL.md`](THREAT_MODEL.md) - adversaries, assumptions, mitigations, and residual risks;
* [`ROADMAP.md`](ROADMAP.md) - implementation order and acceptance criteria;
* [`NOT_NOW.md`](NOT_NOW.md) - intentionally deferred features.

## Decision Labels

Architecture decisions use these labels:

* **Fixed** - accepted for the current architecture and not changed without review;
* **Provisional** - current preferred direction, still open to revision before or during implementation;
* **Open** - intentionally unresolved and must be decided before dependent implementation begins.

## System Scope

`rolla-node` is a two-party ephemeral P2P messenger implemented as a local Rust node.

The initial architecture supports:

* exactly two participants per chat;
* one active chat per node process;
* per-chat cryptographic identities;
* terminal-first operation;
* transport-independent bounded protocol frames;
* authenticated peer binding;
* encrypted and signed application-layer message records;
* the Braided Message Log;
* offline local writing;
* reconnect and restart synchronization;
* encrypted local persistence;
* passphrase-protected key storage;
* fixed chat expiration.

The initial architecture excludes:

* group chats;
* multiple simultaneous chats in one process;
* central accounts or central message servers;
* browser-based cryptography;
* attachments;
* voice or video;
* blockchain components;
* universal NAT traversal;
* Tor;
* network-level anonymity;
* traffic-analysis resistance;
* post-compromise security.

**Decision: Fixed**

## Current Implementation Boundary

The active milestone is Phase 1: Transport Abstraction and Two Local Nodes.

The current implementation contains:

* `rolla-protocol` frame versioning, kind validation, bounded payload checks, encoding, and decoding;
* `rolla-node` CLI parsing for development commands;
* early TCP transport scaffolding.

Phase 1 does not provide message confidentiality, transport confidentiality, peer-relationship privacy, or usable chat behavior. Those are later milestones.

## System Context

The first usable versions are terminal-based:

```text
Terminal
    |
    | local commands / display events
    v
Local Rolla Node
    |
    | bounded protocol frames over transport abstraction
    v
Remote Rolla Node
```

A later browser interface uses the browser only as a local UI:

```text
Browser UI
    |
    | loopback-only HTTP/WebSocket API
    v
Local Rolla Node
    |
    | peer transport
    v
Remote Rolla Node
```

The browser must not own keys, perform protocol validation, or bypass the Rust node.

**Decision: Fixed**

## Architectural Principles

### Rust Node Security Boundary

Security-critical behavior belongs inside the Rust node:

* key derivation;
* vault decryption;
* identity management;
* peer authentication;
* message encryption and signatures;
* record validation;
* replay and rollback checks;
* Braided Message Log validation;
* local storage;
* synchronization;
* expiration;
* export filtering.

The UI submits commands and displays results. It does not independently implement protocol rules.

**Decision: Fixed**

### Single Active Chat

The initial node process manages one active chat:

```text
node process
    -> active chat
        -> local participant
        -> remote participant
```

This avoids early multi-chat routing, shared identity management, cross-chat scheduling, and complicated lifecycle coordination.

**Decision: Fixed for the initial release**

### Explicit State Ownership

Mutable runtime and protocol state should have one explicit owner.

The preferred model is actor-like:

```text
NodeRuntime
    owns chat lifecycle state
    owns peer connection state
    owns sequence and Lamport state
    owns accepted checkpoints
    coordinates protocol, storage, and transport
```

Other components communicate with the runtime through bounded commands and events.

Global shared mutable state such as `Arc<Mutex<NodeState>>` should not become the default design.

**Decision: Provisional**

### Bounded External Influence

Externally influenced work must be bounded:

* network frames;
* queues;
* tasks;
* retries;
* pending requests;
* synchronization batches;
* connected peers;
* memory allocations.

Invalid input must return typed errors or close the offending connection. It must not mutate accepted state.

**Decision: Fixed**

## Component Architecture

### `rolla-protocol`

Responsibilities:

* protocol versioning;
* bounded frame types;
* frame encoding and decoding;
* invitation objects;
* identity-binding objects;
* message-record objects;
* synchronization objects;
* canonical validation rules;
* typed protocol errors.

It must not depend on:

* terminal rendering;
* browser behavior;
* concrete transport implementations;
* database engines;
* operating-system-specific UI features.

Current implemented scope is limited to versioned bounded frames.

**Decision: Fixed**

### `rolla-node`

Responsibilities:

* executable entry point;
* CLI and terminal interaction;
* node runtime;
* transport implementations;
* identity and key management;
* cryptographic operations;
* Braided Message Log state;
* persistence;
* synchronization;
* expiration;
* export.

Internal modules may remain inside this crate until stable boundaries appear in working code.

**Decision: Fixed**

### Terminal Interface

Responsibilities:

* collect passphrases without echo;
* display local and peer fingerprints;
* request explicit peer approval;
* accept outgoing text;
* display incoming plaintext;
* show connection, synchronization, and expiration status;
* request graceful shutdown;
* request export of locally authored messages.

The terminal interface must not:

* perform encryption independently;
* validate peer records independently;
* write plaintext history to disk;
* log passphrases or plaintext messages;
* accept passphrases as command-line arguments.

**Decision: Fixed**

### Node Runtime

The runtime coordinates:

* user commands;
* transport events;
* protocol validation;
* message creation;
* Braided Message Log updates;
* storage operations;
* synchronization;
* lifecycle transitions;
* expiration;
* graceful shutdown.

The exact Rust implementation remains open.

**Decision: Provisional**

### Cryptography Layer

Responsibilities:

* generate random key material;
* derive vault-unlock keys;
* encrypt and authenticate the local vault;
* derive purpose-specific chat keys;
* encrypt and authenticate message payloads;
* create and verify signatures;
* calculate message and checkpoint hashes;
* apply best-effort zeroization where appropriate.

`rolla-node` must use established cryptographic libraries and must not implement custom cryptographic primitives.

Exact algorithms and crate selections remain open.

**Decision: Fixed / Open algorithms**

### Storage Layer

Responsibilities:

* persist the encrypted key vault;
* persist local encrypted author records;
* persist local sequence, Lamport, and head state;
* persist remote checkpoints;
* persist expiration state;
* recover state after restart;
* reject corrupted encrypted state;
* delete expired chat data.

The storage engine is not selected.

**Decision: Open**

## Transport Architecture

The application and protocol layers must not depend directly on TCP, QUIC, libp2p, WebSocket, or a relay implementation.

```text
Application / NodeRuntime
    |
    v
Peer Session / Protocol
    |
    v
bounded application frames
    |
    v
Transport abstraction
    |-- initial direct TCP transport
    |-- future TLS/WebSocket transport
    `-- future relay-compatible transport
```

The transport boundary carries bounded application frames and reports connection lifecycle events.

The protocol layer remains responsible for:

* protocol version validation;
* frame validation;
* identity binding;
* message encryption and signatures;
* synchronization semantics;
* application-level peer authorization.

Transport authentication, when available, does not make protocol input trusted.

**Decision: Fixed**

### Initial Direct TCP Transport

Phase 1 uses TCP on localhost and local networks.

TCP is selected to establish:

* transport boundary shape;
* bounded frame read/write behavior;
* connection lifecycle reporting;
* error propagation;
* two-process local testing.

TCP does not provide confidentiality, peer-relationship privacy, traffic-analysis resistance, or protocol-fingerprint resistance.

**Decision: Fixed for Phase 1**

### Future Web-Like Transport

A future TLS/WebSocket transport may carry the same bounded frames.

Its goal is protocol-fingerprint reduction, not anonymity or indistinguishability from normal browser traffic.

The TLS, certificate, and WebSocket authentication model remains open.

**Decision: Provisional**

### Future Relay Transport

A future static relay may forward encrypted traffic between peers that cannot connect directly.

A relay must not possess chat keys or plaintext. It may still observe metadata and deny service.

Relay support is not part of Phase 1.

**Decision: Provisional**

## Trust Boundaries

### UI Boundary

The terminal and future browser UI may see plaintext shown to the user. They must not receive private keys, storage keys, vault contents, or authority to bypass protocol validation.

### Network Boundary

All network input is untrusted, including input received after a transport connection has been authenticated.

### Peer Boundary

A legitimate peer may behave maliciously while signing data with valid peer keys. The protocol must distinguish third-party forgery from malicious-author behavior.

### Filesystem Boundary

The filesystem is not trusted for confidentiality or integrity. Local records and keys must be protected with authenticated encryption.

### Relay Boundary

Future relays are not trusted with plaintext or keys. They may observe timing, volume, endpoint addresses, and connection metadata.

## Identity Model

Each chat uses fresh identities.

```text
new chat       -> new identity
restart chat   -> restore same active identity
expired chat   -> delete identity
```

Identity roles:

* **transport identity** - authenticates a transport session when supported by that transport;
* **message-signing identity** - signs durable application-layer records;
* **identity bundle** - binds transport identity, signing key, chat ID, and protocol version;
* **fingerprint** - user-verifiable representation of the complete identity context.

Aliases are display hints only and must not be used as protocol identities.

**Decision: Fixed**

The exact transport key type and fingerprint encoding remain open.

## Key Hierarchy

Key roles are separated:

```text
User passphrase
    -> memory-hard KDF
    -> Vault Unlock Key
    -> Encrypted Key Vault
        -> local storage key
        -> per-chat transport private key
        -> per-chat signing private key
        -> chat master secret
        -> invitation secrets
```

The chat master secret derives purpose-specific subkeys:

```text
Chat Master Secret
    -> Alice-to-Bob message key
    -> Bob-to-Alice message key
    -> key-confirmation material
    -> future protocol-specific subkeys
```

Required properties:

* the user passphrase is not used directly as a chat key;
* transport, signing, message, storage, and vault keys are separated;
* key derivation uses explicit domain separation;
* per-chat secrets are deleted after chat destruction.

The initial architecture does not provide a ratchet or post-compromise security.

**Decision: Fixed separation / Open establishment details**

## Main Protocol Objects

The exact Rust definitions and canonical encodings are fixed during their implementation milestones.

Conceptual objects:

* `Frame` - bounded versioned transport-independent application frame;
* `Invite` - signed limited-lifetime join information;
* `IdentityBundle` - binding between transport identity, signing identity, chat ID, and protocol version;
* `ChatAgreement` - participant identities and agreed expiration;
* `MessageRecord` - encrypted signed application message in the Braided Message Log;
* `StoredEnvelope` - locally encrypted storage wrapper;
* `RemoteCheckpoint` - compact persisted proof of accepted remote state;
* `SyncSummary` - compact reconnect synchronization summary.

Signed and hashed objects require deterministic canonical encoding, explicit versioning, domain separation, and unambiguous field boundaries.

**Decision: Fixed**

## Chat Lifecycle

The initial lifecycle is:

```text
Created
    -> AwaitingPeer
    -> AwaitingVerification
    -> Establishing
    -> Active
    -> Disconnected
    -> Expired
    -> Destroyed
```

Joiner flow enters through:

```text
InviteLoaded -> Connecting -> AwaitingVerification
```

Invalid transitions must return typed errors. Examples:

* sending before peer verification;
* synchronizing before establishment;
* accepting a third peer after binding;
* changing TTL after activation;
* accepting messages after expiration;
* reopening a destroyed chat.

One-session mutual close is deferred.

**Decision: Fixed**

## Message Flow

### Outgoing

```text
terminal input
    -> node command
    -> plaintext size check
    -> local author state
    -> message header
    -> encryption
    -> signature
    -> local log validation
    -> encrypted storage
    -> transport send when connected
    -> display accepted local message
```

A locally authored message is not committed until cryptographic operations, local log validation, and required storage work succeed.

Whether display may occur before durable storage completes remains open.

### Incoming

```text
network frame
    -> frame size check
    -> bounded decode
    -> version check
    -> chat and peer validation
    -> signature check
    -> sequence and chain validation
    -> replay / duplicate / conflict checks
    -> ciphertext authentication
    -> accepted state mutation
    -> display plaintext
```

Cheap structural checks should happen before expensive cryptographic checks where practical.

Invalid input must not mutate accepted state.

**Decision: Fixed**

## Storage And Recovery

Local storage uses two conceptual encryption layers:

```text
plaintext message
    -> application-layer message encryption
    -> portable MessageRecord
    -> local storage encryption
    -> StoredEnvelope
```

The local node persists:

* encrypted vault;
* local encrypted author records;
* local sequence and Lamport state;
* local author head;
* chat agreement;
* expiration state;
* latest accepted remote checkpoint;
* consumed invitation state;
* synchronization metadata.

The local node does not intentionally persist:

* plaintext messages;
* peer plaintext;
* complete peer message history;
* vault passphrase;
* derived vault-unlock key after shutdown.

On restart, the node restores local state and waits for the peer to resynchronize peer-authored history when required.

Chats that expired while offline must not be restored as active.

**Decision: Fixed behavior / Open storage engine**

## Reconnect Synchronization

Each participant is authoritative only for their own author log.

On reconnect, nodes exchange compact summaries and transfer missing author-log records. After restart, a peer may need to resend its complete unexpired author log so the receiver can verify that it contains the persisted checkpoint.

Synchronization must validate:

* expected author identity;
* protocol version;
* record and batch limits;
* sequence continuity;
* author-chain continuity;
* checkpoint consistency;
* signatures;
* Lamport constraints;
* expiration;
* duplicate status;
* same-author conflicts;
* cross-links.

Synchronization failure must not overwrite previously accepted state.

Detailed rules belong in [`BRAIDED_LOG.md`](BRAIDED_LOG.md).

## Expiration And Destruction

The chat agreement contains one expiration value accepted by both participants.

After expiration, the official node rejects:

* outgoing messages;
* incoming records;
* synchronization;
* invitation use.

It then deletes local records, chat secrets, per-chat identities, and unnecessary metadata.

The objective is cryptographic deletion by removing required keys. `rolla-node` does not claim physical erasure from SSD wear leveling, swap, crash dumps, caches, backups, or peer devices.

Clock rollback handling remains open.

**Decision: Fixed expiration effects / Open clock policy**

## Input Limits And Resource Controls

Exact numeric limits are fixed during the relevant milestones.

Required limits include:

* encoded frame size;
* plaintext message size;
* ciphertext size;
* invitation size;
* synchronization batch size;
* records per batch;
* pending requests;
* command queue capacity;
* storage queue capacity;
* connected peers;
* retry count;
* handshake and request timeouts.

Untrusted length prefixes must be checked before allocation.

**Decision: Fixed requirement**

## Error Handling

Errors should remain typed when behavior differs.

Major categories:

* user errors;
* protocol errors;
* storage errors;
* transport errors;
* internal invariant violations.

Malformed network, invitation, filesystem, terminal, or peer-controlled input must not cause panic-based control flow.

`unwrap` and `expect` are not allowed on externally influenced runtime paths. Limited use is acceptable in tests and compile-time-known invariants.

**Decision: Fixed**

## Logging And Diagnostics

Diagnostics may include lifecycle state, connection state, protocol error category, synchronization counts, storage status, and expiration events.

Logs must not include:

* message plaintext;
* vault passphrase;
* vault-unlock key;
* private keys;
* chat master secret;
* derived message keys;
* local storage key;
* complete invitation token;
* decrypted vault contents.

Peer identifiers and network addresses should be minimized or redacted in normal logs.

**Decision: Fixed**

## Export

The official client may export only locally authored messages through explicit user action.

Export excludes peer messages, keys, network metadata, and protocol identifiers not required by the documented export format.

Exported plaintext is outside `rolla-node` storage protection.

**Decision: Fixed**

## Repository Structure

```text
rolla-node/
├── Cargo.toml
├── README.md
├── ARCHITECTURE.md
├── BRAIDED_LOG.md
├── THREAT_MODEL.md
├── ROADMAP.md
├── NOT_NOW.md
└── crates/
    ├── rolla-protocol/
    └── rolla-node/
```

Do not create additional crates until a stable boundary exists in working code.

**Decision: Fixed**

## Architecture Invariants

1. Each chat has exactly two participants.
2. One node process manages one active chat in the initial release.
3. Every chat uses fresh per-chat identities.
4. A bound chat accepts only the approved peer identity.
5. Aliases are not protocol identities.
6. Transport and message-signing identities are cryptographically bound.
7. Keys for unrelated purposes are separated.
8. The user passphrase is never used directly as a chat key.
9. The local storage key is never shared with the peer.
10. Private keys are not exposed to the browser UI.
11. Every accepted record belongs to the active chat.
12. Every accepted record is authored by one of the two bound participants.
13. Every accepted record passes required signature and ciphertext validation.
14. Same-author conflicting records are not silently accepted.
15. Invalid records do not mutate accepted log state.
16. Plaintext message history is not intentionally stored on disk.
17. Peer-authored history is not permanently stored by default.
18. Corrupted storage is not silently treated as valid.
19. Network-controlled queues and allocations are bounded.
20. Malformed external input must not cause panic-based protocol handling.
21. Expired chats cannot send, receive, or synchronize records.
22. Destroyed chats cannot be restored through normal protocol operation.

## Decision Register

### Fixed

* two-party chats;
* one active chat per process;
* per-chat identities;
* transport abstraction between protocol and concrete networking;
* application-layer encrypted and signed records;
* Braided Message Log;
* cross-links plus Lamport clocks;
* offline local message creation;
* permanent storage of only the local author log;
* persisted remote checkpoint;
* passphrase-protected vault;
* separate local storage encryption;
* fixed chat TTL;
* terminal-first interface;
* browser cryptography prohibited;
* bounded processing;
* explicit lifecycle states;
* no custom cryptographic primitives;
* no panic on untrusted runtime input.

### Provisional

* actor-like `NodeRuntime`;
* dedicated storage worker;
* initial direct TCP transport implementation;
* future TLS/WebSocket transport;
* future static relay for broader internet connectivity;
* per-direction message keys;
* creator-generated chat master secret;
* identity-bundle format;
* signed chat agreement;
* operating-system-assigned ports.

### Open

* exact transport trait/API shape;
* TLS/WebSocket authentication and certificate model;
* exact signature algorithm;
* exact AEAD algorithm;
* exact KDF parameters;
* subkey derivation;
* canonical binary encoding for signed and hashed objects;
* chat-establishment transcript;
* key-confirmation mechanism;
* storage engine;
* storage schema;
* crash-recovery policy;
* exact protocol limits;
* clock-rollback handling;
* browser API authentication;
* relay deployment;
* durable-storage-before-display behavior.

## Architecture Review Rule

Changes to fixed decisions or architecture invariants require:

1. written motivation;
2. identified security and compatibility consequences;
3. updates to affected documentation;
4. updates to relevant tests;
5. explicit approval before implementation.
