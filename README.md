# rolla-node
[![Rust](https://img.shields.io/badge/Rust-2024-black?logo=rust)](https://www.rust-lang.org/)
![Status](https://img.shields.io/badge/status-active%20development-yellow)

**Rolla-Node is a security-oriented, two-party ephemeral P2P messenger written in Rust.**

It is designed around private direct communication, short-lived cryptographic identities, minimal data retention, verifiable message history, and explicit security boundaries.

**Rolla-Node** is not intended to be a simplified clone of popular privacy messanger or a general-purpose messaging platform. It is an evolving independent project focused on building a small, understandable, and defensible communication protocol without a central message server.

> `rolla-node` aims to provide private and pseudonymous communication with minimal data retention. It does not currently provide network-level anonymity or traffic-analysis resistance.

## Project Status

**Rolla-Node** is currently in the architecture and early implementation stage.

The protocol is experimental, has not undergone an independent security audit, and must not yet be relied upon for high-risk or life-critical communication.

The initial releases will deliberately support a narrow set of capabilities. Security-sensitive functionality will be added incrementally, together with explicit invariants, negative tests, and documentation.

## Core Goals

`rolla-node` is being developed to explore and implement:

* systems programming in `Rust`;
* asynchronous and concurrent execution;
* peer-to-peer networking;
* applied cryptography;
* secure protocol design;
* encrypted local storage;
* distributed state synchronization;
* processing of untrusted network input;
* threat modeling and adversarial testing.


## Overview

A `rolla-node` user runs a local Rust node:

```bash
rolla-node start
```

The *node* is responsible for:

* creating or loading cryptographic identities;
* protecting local keys with a user passphrase;
* establishing authenticated encrypted peer connections through a transport boundary;
* encrypting, signing, validating, and synchronizing messages;
* temporarily storing the user's own message history;
* enforcing chat expiration;
* rejecting malformed or malicious protocol input;
* exposing a local interface for the user.

The planned user-facing architecture is:

```text
Browser UI
    ↕ localhost HTTP/WebSocket
Rust rolla-node node
    ↕ authenticated encrypted peer transport
Rust rolla-node node
    ↕ localhost HTTP/WebSocket
Browser UI
```

The browser is only a local interface. Security-critical operations remain inside the Rust node:

```text
key management
encryption
signatures
peer authentication
message validation
replay protection
local storage
transport-independent peer networking
synchronization
expiration
export
```

The first implementation milestones may use an interactive terminal client before the browser interface is introduced.

## Two-Party Chats

The initial protocol supports exactly two participants:

```text
Alice node ←→ Bob node
```

There are no group chats, central message servers, third-party offline mailboxes, attachments, tokens, or blockchain components.

Both participants must be online at the same time at least once to establish the chat and exchange the required cryptographic state.

After the chat has been established, either participant may temporarily disconnect and continue writing locally. Missing messages can be synchronized when the peer reconnects before the chat expires.

## Per-Chat Identities

`rolla-node` does not require a permanent public profile or globally reused username.

Each chat uses a separate cryptographic identity:

```text
Chat A → Identity A
Chat B → Identity B
Chat C → Identity C
```

This reduces straightforward linkage between separate conversations.

A short alias may be derived for user interface purposes:

```text
0xVd31A7
0x91Bc22
```

Aliases are not security identifiers. Peer authentication relies on the complete cryptographic identity and its fingerprint.

Example fingerprint:

```text
7A91 C213 37DE 6B10
```

Users should be able to verify fingerprints through an independent trusted channel. A secure transport cannot prove the real-world identity of a peer when the initial invitation itself has been replaced by an attacker.

## Invitations

A chat creator generates a signed, limited-lifetime invitation containing the information required to locate and authenticate the node.

Conceptually, an invitation includes:

```text
protocol version
chat identifier
inviter identity
network addresses
one-time join capability
proposed chat lifetime
invitation expiration
signature
```

The invitation may be transferred as an encoded string or link:

```text
rolla-node://join/<encoded-invite>
```

The first approved peer becomes cryptographically bound to the chat. After that binding, the node must reject attempts to join using another peer identity.

The invitation is expected to be delivered through an external channel. `rolla-node` does not initially attempt to secure or anonymize that external channel.

## Braided Message Log

The central architectural concept in rolla-node is the **Braided Message Log**.

Each participant permanently stores only the message records authored by that participant:

```text
Alice log:
A1 → A2 → A3

Bob log:
B1 → B2 → B3
```

Each message record refers to:

1. the previous message written by the same author;
2. the latest accepted message from the peer that the author had observed.

Conceptually:

```text
previous_author_hash
observed_peer_hash
```

This creates two independently owned message chains that become cryptographically interlinked as the conversation progresses.

```text
Alice: A1 ─────→ A2 ─────→ A3
         ↘        ↗          ↘
Bob:      B1 ─────→ B2 ─────→ B3
```

The complete conversation is reconstructed by temporarily combining the two author logs.

The Braided Message Log is intended to support:

* per-author message ordering;
* causal links between peer messages;
* detection of modified accepted records;
* detection of missing or reordered records;
* rollback detection relative to stored checkpoints;
* detection of conflicting records from the same author;
* reconnect synchronization;
* deterministic reconstruction of the chat view.

Detailed semantics and invariants are documented in [`BRAIDED_LOG.md`](BRAIDED_LOG.md).

## Ordering and Offline Messages

Each author maintains an independent monotonically increasing sequence number:

```text
Alice: 1, 2, 3, 4
Bob:   1, 2, 3
```

`rolla-node` also uses a Lamport logical clock to represent causal progress and produce deterministic ordering.

When both peers write while disconnected, their messages may be concurrent. In that situation, there is no objective cryptographic proof that one message was physically created before the other.

`rolla-node` therefore distinguishes:

* **causal order** — proven through observed-message links;
* **display order** — determined consistently using protocol-defined tie-breaking rules.

Concurrent messages from different authors are valid.

Two different records from the same author with the same sequence number are invalid and indicate equivocation, corruption, or a protocol violation.

## Reconnect Synchronization

When two nodes reconnect, they exchange compact summaries of their known state.

Conceptually:

```text
latest local sequence
latest local head hash
last accepted peer sequence
last accepted peer head hash
```

Each node then transfers only the missing suffix of its own author log.

Received records are validated before being accepted:

```text
protocol version
chat identifier
author membership
record size
signature
sequence continuity
Lamport clock
previous-author link
observed-peer link
expiration
duplicate status
rollback status
```

Synchronization transfers the original encrypted and signed message records. The sender does not need to reconstruct or re-encrypt the original plaintext.

If both nodes have deleted or lost the required records, the missing portion of the conversation cannot be recovered.

## Message Protection

`rolla-node` uses two complementary protection layers.

### Transport Protection

The transport layer provides an authenticated encrypted connection between peers.

It is expected to protect against:

* passive network interception;
* unnoticed modification of the transport stream;
* connection to an unexpected transport identity;
* plaintext exposure to intermediate network nodes.

The application protocol must not be coupled directly to one concrete transport implementation. Bounded application frames are carried through a transport abstraction so that the initial direct transport can later coexist with web-like transports such as TLS/WebSocket. Later message-protection milestones add end-to-end encryption for message records.

Transport choices are separate from message confidentiality. End-to-end message protection remains required even when the transport is encrypted.

### Application-Layer Protection

Message records are additionally encrypted and signed at the application layer.

This is required because records:

* may be persisted locally;
* survive a transport reconnect;
* are synchronized independently of the original connection;
* participate in the Braided Message Log;
* require durable author authentication.

`rolla-node` does not implement custom cryptographic primitives. It uses established cryptographic libraries and separates keys by purpose.

Examples of separate key roles include:

```text
transport identity
chat signing identity
chat encryption secret
direction-specific message keys
local storage encryption key
vault protection key
```

One key must not be reused for unrelated cryptographic purposes.

## Local Storage

Plaintext message history must not be stored on disk.

`rolla-node` uses two conceptual encryption layers:

```text
message plaintext
    ↓ chat message encryption
encrypted signed message record
    ↓ local storage encryption
encrypted stored envelope
```

The inner layer protects the portable protocol record shared between the two participants.

The outer layer protects the local database and sensitive protocol metadata from an attacker who obtains a copy of the storage files.

A participant permanently stores:

* their own encrypted message records;
* chat metadata;
* local sequence and logical-clock state;
* cryptographic key material inside an encrypted vault;
* expiration state;
* the last accepted checkpoint of the peer's log;
* synchronization and replay-protection metadata.

Messages authored by the peer are not intended to be permanently stored by default.

While the node is running, peer messages may be retained in memory for display. After a restart, the complete conversation becomes available again only when the peer reconnects and synchronizes their author log.

This is a deliberate retention property:

> The complete conversation exists as a temporary reconstruction of two independently stored logs.

## Passphrase-Protected Vault

The first key-protection mechanism will use a local user passphrase.

Conceptually:

```text
user passphrase
    ↓ memory-hard key derivation
vault unlock key
    ↓
encrypted local key vault
```

The passphrase:

* is entered in the terminal;
* is not provided through command-line arguments;
* is not sent to the browser interface;
* is not used directly as a message encryption key;
* is not shared with a peer.

The vault contains randomly generated key material required to restore active chats after a node restart.

Native operating-system keychain integration may be introduced in a later release.

## Ephemeral Chat Lifetime

A chat is created with a limited lifetime.

Initial supported values are expected to be:

```text
6 hours
12 hours
24 hours
```

After the chat expires, the official client must:

* reject new outgoing messages;
* reject further synchronization;
* delete local message records;
* delete chat encryption secrets;
* delete per-chat private identities;
* remove unnecessary metadata;
* remove the chat from the active interface.

`rolla-node` aims to perform cryptographic deletion by destroying the keys required to recover encrypted records.

It does not claim to prove that every physical byte has been erased from SSD storage, operating-system caches, swap, backups, or crash dumps.

`rolla-node` also cannot force a peer or modified client to delete plaintext that has already been displayed.

## Connectivity

Development begins with controlled environments:

```text
two processes on one machine
host and virtual machine
two devices on one local network
```

The first networking milestone establishes a transport abstraction and a direct TCP local/LAN transport for bounded application frames. TCP is selected first for implementation simplicity and learning value. It does not provide confidentiality or protocol-fingerprint resistance by itself.

A later small milestone may add a web-like TLS/WebSocket transport to reduce reliance on a stable custom protocol fingerprint.

This does not make traffic anonymous or indistinguishable from normal browser traffic. A passive observer may still see IP addresses, ports, connection timing, connection duration, packet sizes, traffic volume, and the transport protocol.

Later milestones will support communication between separate networks.

A direct connection may require one participant to have a reachable address. An optional relay may later be used to connect peers behind restrictive `NAT` or `CGNAT`.

A relay must not possess message encryption keys or plaintext, but it can observe network metadata such as:

* participant IP addresses;
* connection timing;
* connection duration;
* traffic volume.

`rolla-node` is private and pseudonymous at the application level, but direct peer connections and relays do not provide network anonymity.

## Initial Command-Line Experience

Early versions will provide an interactive terminal chat.

Creating a chat may look like:

```bash
rolla-node create --ttl 12h
```

Joining a chat may look like:

```bash
rolla-node join <invite>
```

The same terminal process will:

* run the local node;
* display connection events;
* show the peer fingerprint;
* accept user confirmation;
* display incoming messages;
* accept outgoing messages;
* enforce expiration;
* handle graceful shutdown.

A later release will introduce:

```bash
rolla-node start
```

This command will unlock the vault, run the Rust node, start a loopback-only API, and open a local browser interface.

## Security Goals

`rolla-node` is intended to protect against:

* passive network interception;
* plaintext exposure to intermediate network nodes;
* unnoticed ciphertext modification;
* message forgery without the author's private key;
* replayed message records;
* duplicate message delivery;
* rollback relative to a previously accepted checkpoint;
* conflicting same-author records;
* offline reading of local storage without the passphrase;
* oversized network frames;
* malformed protocol messages;
* uncontrolled resource allocation;
* simple message flooding;
* panics caused by untrusted network input.

These goals are subject to the assumptions and limitations documented in [`THREAT_MODEL.md`](THREAT_MODEL.md).

## Current Non-Goals

`rolla-node` does not currently promise protection against:

* a compromised endpoint;
* malware with access to the process or display;
* screenshots, photographs, or manual copying;
* a malicious or modified client retaining plaintext;
* IP-address disclosure between direct peers;
* traffic timing and volume analysis;
* a global passive adversary;
* complete resistance to denial of service;
* private-key extraction from process memory;
* coercion or duress;
* post-compromise security;
* Signal Double Ratchet guarantees;
* universal NAT traversal;
* physical destruction of every stored byte;
* absolute anonymity;
* an attacker who replaces an invitation before fingerprint verification.

Screenshot and screen-capture mitigations may be investigated for future native clients, but rolla-node cannot guarantee that a participant who controls their device is unable to retain displayed content.

## Design Principles

`rolla-node` follows several core principles.

### Narrow, Explicit Scope

Each release should implement a small, coherent set of capabilities rather than accumulating unrelated features.

### Minimal Retention

The protocol should persist only the data required for the declared behavior of the chat.

### Per-Chat Unlinkability

Separate cryptographic identities should be used for separate conversations wherever practical.

### Established Cryptography

`rolla-node` must use reviewed cryptographic primitives and libraries rather than custom encryption algorithms.

### Key Separation

Transport, signatures, message encryption, storage encryption, and vault protection must use distinct keys or formally derived subkeys.

### Bounded Processing

Network input, allocations, queues, tasks, message sizes, synchronization batches, and retries must have explicit limits.

### Explicit State Machines

Chat, connection, synchronization, and expiration transitions should be represented and validated explicitly.

### Detectable Inconsistency

Rollback, duplicate records, malformed chains, and same-author equivocation should produce typed protocol errors rather than silent recovery.

### Honest Guarantees

Documentation must clearly distinguish implemented security properties, assumptions, residual risks, and future goals.

### Security Tests as Requirements

Important protocol invariants must be connected to negative tests.

## Documentation

The project documentation is divided by responsibility:

* [`README.md`](README.md) — project vision and public overview;
* [`ARCHITECTURE.md`](ARCHITECTURE.md) — system components, data flow, key hierarchy, lifecycle, and state ownership;
* [`BRAIDED_LOG.md`](BRAIDED_LOG.md) — the message-log model, ordering, synchronization, and invariants;
* [`THREAT_MODEL.md`](THREAT_MODEL.md) — assets, adversaries, trust boundaries, assumptions, guarantees, threats, and residual risks;
* [`ROADMAP.md`](ROADMAP.md) — implementation milestones and acceptance criteria;
* [`NOT_NOW.md`](NOT_NOW.md) — deliberately deferred capabilities;

## Planned Initial Capabilities

The first complete protocol release is expected to support:

* one active two-party chat per node process;
* per-chat identities;
* signed limited-lifetime invitations;
* authenticated encrypted peer transport behind a transport abstraction;
* manual peer fingerprint verification;
* encrypted and signed message records;
* independent per-author sequence numbers;
* cross-linked author chains;
* Lamport logical ordering;
* offline local message creation;
* reconnect synchronization;
* rollback and equivocation detection;
* encrypted local persistence;
* passphrase-protected key storage;
* fixed chat expiration;
* export of the local user's own messages;
* bounded protocol input;
* integration and adversarial tests;
* an interactive terminal interface.

The browser interface, general `NAT` traversal, web-like TLS/WebSocket transport, multi-chat management, and stronger anonymity features will be developed separately after the protocol core is stable.

## Example End-to-End Scenario

```text
Alice starts a `rolla-node` node.
Alice creates a chat with a 12-hour lifetime.
Alice sends Bob a signed invitation.
Bob starts his node and accepts the invitation.
Both nodes authenticate their cryptographic identities.
Alice and Bob compare fingerprints.
They establish the encrypted chat.
Both participants exchange signed encrypted messages.
Bob temporarily disconnects.
Alice continues writing to her local author log.
Bob reconnects before expiration.
The nodes exchange checkpoints and synchronize missing records.
Both nodes reconstruct the same Braided Message Log view.
The chat expires after 12 hours.
Both official clients delete local records and chat keys.
```

## Development Philosophy

Security-oriented development does not mean implementing every possible protection in the first release.

For `rolla-node`, it means:

* limiting the threat model;
* minimizing protocol states;
* choosing established cryptographic tools;
* documenting assumptions and non-goals;
* separating stable decisions from open questions;
* adding functionality through independently testable milestones;
* refusing to hide uncertainty behind broad security claims.

## License

The project license has not yet been selected.
